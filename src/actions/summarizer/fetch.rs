use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use laravel::http::client::{self, reqwest::redirect::Policy};
use laravel::prelude::*;
use serde_json::{Value, json};

use super::{Summarizer, html};

impl Summarizer {
    /// The first source that yields non-blank text wins.
    pub(super) async fn fetch_content(&self, url: &str) -> Option<String> {
        if let Some(text) = filled(self.fetch_via_9router(url).await) {
            return Some(text);
        }
        if let Some(text) = filled(self.fetch_via_jina(url).await) {
            return Some(text);
        }
        filled(fetch_direct(url).await)
    }

    async fn fetch_via_9router(&self, url: &str) -> Option<String> {
        let model = self.fetch_model.as_deref()?;
        let response = client::post(format!("{}/v1/web/fetch", self.base_url))
            .timeout(120.seconds())
            .token(&self.api_key)
            .json(json!({ "model": model, "url": url }))
            .await
            .inspect_err(|error| tracing::warn!(%url, %error, "Summarizer fetch via 9router threw"))
            .ok()?;

        if !response.successful() {
            tracing::warn!(status = %response.status(), body = %limit(&response.text()), "9router web fetch error");
            return None;
        }

        let data: Value = response.json().ok()?;
        data["content"]["text"].as_str().map(str::to_owned)
    }

    async fn fetch_via_jina(&self, url: &str) -> Option<String> {
        let mut request = client::get(format!("{}/{url}", self.jina_reader_url))
            .timeout(90.seconds())
            .accept_json();
        if let Some(key) = &self.jina_api_key {
            request = request.token(key);
        }
        let response = request
            .await
            .inspect_err(|error| tracing::warn!(%url, %error, "Summarizer fetch via jina threw"))
            .ok()?;

        if !response.successful() {
            tracing::warn!(status = %response.status(), body = %limit(&response.text()), "Jina Reader fetch error");
            return None;
        }

        let data: Value = response.json().ok()?;
        let content = data["data"]["content"]
            .as_str()
            .filter(|content| !content.trim().is_empty())?;

        Some(match data["data"]["title"].as_str() {
            Some(title) if !title.is_empty() && title != "0" => format!("# {title}\n\n{content}"),
            _ => content.to_owned(),
        })
    }
}

/// Last resort: download the page ourselves. Hosts that resolve to private or reserved addresses
/// are refused so a note's link can't reach into the server's own network, and redirects aren't
/// followed for the same reason.
async fn fetch_direct(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url).ok()?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return None;
    }
    if !is_public_host(parsed.host()?, parsed.port_or_known_default().unwrap_or(80)).await {
        return None;
    }

    let response = client::get(url)
        .timeout(30.seconds())
        .configure_transport(|transport| transport.redirect(Policy::none()))
        .header("User-Agent", "Mozilla/5.0 (compatible; SoulSummarizer/1.0)")
        .header("Accept", "text/html,application/xhtml+xml,text/plain;q=0.9")
        .await
        .inspect_err(|error| tracing::warn!(%url, %error, "Summarizer fetch via direct threw"))
        .ok()?;

    if !response.successful() {
        tracing::warn!(%url, status = %response.status(), "Direct fetch error");
        return None;
    }

    let content_type = response.header("Content-Type").unwrap_or_default().to_lowercase();
    if content_type.contains("text/plain") {
        return Some(response.text().into_owned());
    }
    if !content_type.contains("html") {
        return None;
    }

    html::html_to_text(&response.text())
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
        || first == 0x2001 && ip.segments()[1] == 0x0db8)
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
