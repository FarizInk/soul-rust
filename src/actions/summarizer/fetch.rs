use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::time::Duration;

use laravel::http::client::{self, StreamedResponse, reqwest::redirect::Policy};
use laravel::stream::TryStreamExt;
use serde_json::{Value, json};

use super::{Summarizer, html};

/// The most of a response body the summarizer reads from any source (a page, Jina, Ollama or 9router):
/// the 1 GB VPS must not buffer an arbitrary download.
pub const MAX_FETCH_BYTES: usize = 5 * 1024 * 1024;

impl Summarizer {
    /// The first source that yields non-blank text wins.
    pub(super) async fn fetch_content(&self, url: &str) -> Option<String> {
        if let Some(text) = filled(self.fetch_via_9router(url).await) {
            return Some(text);
        }
        if let Some(text) = filled(self.fetch_via_ollama(url).await) {
            return Some(text);
        }
        if let Some(text) = filled(self.fetch_via_jina(url).await) {
            return Some(text);
        }
        filled(fetch_direct(url).await)
    }

    async fn fetch_via_9router(&self, url: &str) -> Option<String> {
        let model = self.fetch_model.as_deref()?;
        let timeout = Duration::from_secs(120);
        let response = client::post(format!("{}/v1/web/fetch", self.base_url))
            .timeout(timeout)
            .token(&self.api_key)
            .json(json!({ "model": model, "url": url }))
            .stream()
            .await
            .inspect_err(|error| tracing::warn!(%url, %error, "Summarizer fetch via 9router threw"))
            .ok()?;

        let status = response.status();
        let body = read_body(response, timeout).await?;
        if !status.is_success() {
            tracing::warn!(%status, body = %limit(&body.text()), "9router web fetch error");
            return None;
        }

        let data = body.json()?;
        data["content"]["text"].as_str().map(str::to_owned)
    }

    /// Straight to ollama.com rather than 9router's `ollama` fetch provider, so a failed fetch can't
    /// put 9router's Ollama connection (which also serves the chat model) into cooldown.
    async fn fetch_via_ollama(&self, url: &str) -> Option<String> {
        let key = self.ollama_api_key.as_deref()?;
        let timeout = Duration::from_secs(90);
        let response = client::post(format!("{}/api/web_fetch", self.ollama_url))
            .timeout(timeout)
            .token(key)
            .json(json!({ "url": url }))
            .stream()
            .await
            .inspect_err(|error| tracing::warn!(%url, %error, "Summarizer fetch via ollama threw"))
            .ok()?;

        let status = response.status();
        let body = read_body(response, timeout).await?;
        if !status.is_success() {
            tracing::warn!(%status, body = %limit(&body.text()), "Ollama web fetch error");
            return None;
        }

        let data = body.json()?;
        with_title(data["title"].as_str(), data["content"].as_str()?)
    }

    async fn fetch_via_jina(&self, url: &str) -> Option<String> {
        let timeout = Duration::from_secs(90);
        let mut request = client::get(format!("{}/{url}", self.jina_reader_url))
            .timeout(timeout)
            .accept_json();
        if let Some(key) = &self.jina_api_key {
            request = request.token(key);
        }
        let response = request
            .stream()
            .await
            .inspect_err(|error| tracing::warn!(%url, %error, "Summarizer fetch via jina threw"))
            .ok()?;

        let status = response.status();
        let body = read_body(response, timeout).await?;
        if !status.is_success() {
            tracing::warn!(%status, body = %limit(&body.text()), "Jina Reader fetch error");
            return None;
        }

        let data = body.json()?;
        with_title(data["data"]["title"].as_str(), data["data"]["content"].as_str()?)
    }
}

/// `# {title}` above the page text, the way soul fed Jina's reply to the LLM.
fn with_title(title: Option<&str>, content: &str) -> Option<String> {
    if content.trim().is_empty() {
        return None;
    }

    Some(match title {
        Some(title) if !title.is_empty() && title != "0" => format!("# {title}\n\n{content}"),
        _ => content.to_owned(),
    })
}

/// Last resort: download the page ourselves. Hosts that resolve to private or reserved addresses
/// are refused so a note's link can't reach into the server's own network, and redirects aren't
/// followed for the same reason. A page longer than `MAX_FETCH_BYTES` is summarized from its
/// first `MAX_FETCH_BYTES`.
async fn fetch_direct(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url).ok()?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return None;
    }
    if !is_public_host(parsed.host()?, parsed.port_or_known_default().unwrap_or(80)).await {
        return None;
    }

    let timeout = Duration::from_secs(30);
    let response = client::get(url)
        .timeout(timeout)
        .configure_transport(|transport| transport.redirect(Policy::none()))
        .header("User-Agent", "Mozilla/5.0 (compatible; SoulSummarizer/1.0)")
        .header("Accept", "text/html,application/xhtml+xml,text/plain;q=0.9")
        .stream()
        .await
        .inspect_err(|error| tracing::warn!(%url, %error, "Summarizer fetch via direct threw"))
        .ok()?;

    if !response.successful() {
        tracing::warn!(%url, status = %response.status(), "Direct fetch error");
        return None;
    }

    let content_type = response.header("Content-Type").unwrap_or_default().to_lowercase();
    let is_plain_text = content_type.contains("text/plain");
    if !is_plain_text && !content_type.contains("html") {
        return None;
    }

    let body = read_body(response, timeout).await?;
    if is_plain_text {
        return Some(body.text());
    }
    html::html_to_text(&body.text())
}

struct Body {
    bytes: Vec<u8>,
    truncated: bool,
}

impl Body {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.bytes).into_owned()
    }

    /// A cut-off JSON document can't be parsed, so an oversized reply counts as a failed source.
    fn json(&self) -> Option<Value> {
        if self.truncated {
            tracing::warn!(max_bytes = MAX_FETCH_BYTES, "Summarizer source reply over the size cap");
            return None;
        }
        serde_json::from_slice(&self.bytes).ok()
    }
}

/// Reads at most `MAX_FETCH_BYTES` of the body, refusing one that declares itself longer. Once a
/// body streams the client's timeout only bounds each wait for the next chunk, so `timeout` also
/// caps the whole read here.
async fn read_body(response: StreamedResponse, timeout: Duration) -> Option<Body> {
    let url = response.url().to_owned();
    let declared = response
        .header("Content-Length")
        .and_then(|length| length.trim().parse::<usize>().ok());
    if declared.is_some_and(|length| length > MAX_FETCH_BYTES) {
        tracing::warn!(%url, ?declared, max_bytes = MAX_FETCH_BYTES, "Summarizer fetch body over the size cap");
        return None;
    }

    match tokio::time::timeout(timeout, read_capped(response)).await {
        Ok(Ok(body)) => Some(body),
        Ok(Err(error)) => {
            tracing::warn!(%url, %error, "Summarizer fetch body failed");
            None
        }
        Err(_) => {
            tracing::warn!(%url, "Summarizer fetch body timed out");
            None
        }
    }
}

async fn read_capped(response: StreamedResponse) -> Result<Body, client::Error> {
    let mut chunks = response.chunks();
    let mut bytes = Vec::new();
    while let Some(chunk) = chunks.try_next().await? {
        let room = MAX_FETCH_BYTES - bytes.len();
        if chunk.len() > room {
            bytes.extend_from_slice(&chunk[..room]);
            return Ok(Body { bytes, truncated: true });
        }
        bytes.extend_from_slice(&chunk);
    }

    Ok(Body {
        bytes,
        truncated: false,
    })
}

async fn is_public_host(host: url::Host<&str>, port: u16) -> bool {
    let addresses: Vec<IpAddr> = match host {
        url::Host::Ipv4(ip) => vec![ip.into()],
        url::Host::Ipv6(ip) => vec![ip.into()],
        url::Host::Domain(domain) => match tokio::net::lookup_host((domain, port)).await {
            Ok(resolved) => resolved.map(|address| address.ip()).collect(),
            Err(_) => Vec::new(),
        },
    };

    !addresses.is_empty() && addresses.iter().all(is_public_ip)
}

/// PHP's `FILTER_FLAG_NO_PRIV_RANGE | FILTER_FLAG_NO_RES_RANGE`, plus the IPv6 and CGNAT ranges
/// it misses.
fn is_public_ip(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_v4(ip),
        IpAddr::V6(ip) => match ip.to_ipv4_mapped() {
            Some(mapped) => is_public_v4(&mapped),
            None => is_public_v6(ip),
        },
    }
}

fn is_public_v4(ip: &Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_unspecified()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_multicast()
        || a == 0
        || a >= 240
        || (a == 100 && (64..128).contains(&b)))
}

fn is_public_v6(ip: &Ipv6Addr) -> bool {
    let first = ip.segments()[0];
    !(ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        || (first & 0xfe00) == 0xfc00
        || (first & 0xffc0) == 0xfe80
        || first == 0x2001 && ip.segments()[1] == 0x0db8
        // NAT64 and 6to4 embed an IPv4 address that may well be private.
        || ip.segments()[..6] == [0x64, 0xff9b, 0, 0, 0, 0]
        || first == 0x2002)
}

fn filled(text: Option<String>) -> Option<String> {
    text.map(|text| text.trim().to_owned()).filter(|text| !text.is_empty())
}

fn limit(body: &str) -> String {
    match body.char_indices().nth(500) {
        Some((at, _)) => format!("{}...", &body[..at]),
        None => body.to_owned(),
    }
}
