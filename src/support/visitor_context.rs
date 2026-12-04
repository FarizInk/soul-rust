//! soul's `App\Support\ShortLink\VisitorContext`: what is kept about one visit to a
//! short link. The visitor's IP only ever feeds a one-way hash.

use laravel::prelude::*;
use sha2::{Digest, Sha256};

const BOT_MARKERS: [&str; 22] = [
    "bot",
    "crawl",
    "spider",
    "slurp",
    "facebookexternalhit",
    "whatsapp",
    "telegrambot",
    "discordbot",
    "slackbot",
    "twitterbot",
    "linkedinbot",
    "embedly",
    "headlesschrome",
    "curl",
    "wget",
    "python-requests",
    "go-http-client",
    "okhttp",
    "preview",
    "httpclient",
    "axios",
    "node-fetch",
];

const REFERRER_URL_LIMIT: usize = 2048;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisitorContext {
    pub is_bot: bool,
    pub device_type: &'static str,
    pub browser: Option<&'static str>,
    pub os: Option<&'static str>,
    pub country: Option<String>,
    pub referrer_host: Option<String>,
    pub referrer_url: Option<String>,
    pub query_string: Option<String>,
    pub visitor_hash: String,
}

/// The raw request values a [`VisitorContext`] is parsed from.
#[derive(Debug, Clone, Copy, Default)]
pub struct Visit<'a> {
    pub user_agent: Option<&'a str>,
    /// `CF-Connecting-IP`, falling back to the request IP.
    pub ip: &'a str,
    pub country: Option<&'a str>,
    pub referrer: Option<&'a str>,
    pub query_string: Option<&'a str>,
}

impl VisitorContext {
    pub fn from_request(request: &Request) -> Self {
        let ip = match request.header("cf-connecting-ip").filter(|ip| is_truthy(ip)) {
            Some(ip) => ip.to_owned(),
            None => request.ip().to_string(),
        };

        Self::from_visit(&Visit {
            user_agent: request.header("user-agent"),
            ip: &ip,
            country: request.header("cf-ipcountry"),
            referrer: request.header("referer"),
            query_string: request.uri().query(),
        })
    }

    pub fn from_visit(visit: &Visit<'_>) -> Self {
        let user_agent = php_trim(visit.user_agent.unwrap_or_default());
        let is_bot = is_bot(user_agent);
        let referrer = visit.referrer.filter(|referrer| is_truthy(referrer));

        Self {
            is_bot,
            device_type: if is_bot { "bot" } else { device_type(user_agent) },
            browser: (!is_bot).then(|| browser(user_agent)),
            os: (!is_bot).then(|| os(user_agent)),
            country: country(visit.country),
            referrer_host: referrer.and_then(referrer_host),
            referrer_url: referrer.map(limit_referrer_url),
            query_string: visit.query_string.filter(|query| is_truthy(query)).map(str::to_owned),
            visitor_hash: visitor_hash(visit.ip, user_agent),
        }
    }
}

/// The regex in soul is case-insensitive ASCII alternation, so a substring check of the
/// lowercased agent is the same test. An empty agent is a bot too.
fn is_bot(user_agent: &str) -> bool {
    let agent = user_agent.to_ascii_lowercase();

    agent.is_empty() || BOT_MARKERS.iter().any(|marker| agent.contains(marker))
}

fn device_type(user_agent: &str) -> &'static str {
    let agent = user_agent.to_ascii_lowercase();
    // `/Android(?!.*Mobile)/i`: some "android" has no "mobile" after it, which holds
    // exactly when the last one doesn't...
    let android_tablet = agent
        .rfind("android")
        .is_some_and(|at| !agent[at + "android".len()..].contains("mobile"));

    if agent.contains("ipad") || agent.contains("tablet") || android_tablet {
        "tablet"
    } else if ["mobile", "iphone", "ipod"].iter().any(|marker| agent.contains(marker)) {
        "mobile"
    } else if ["windows", "macintosh", "x11", "linux", "cros"]
        .iter()
        .any(|marker| agent.contains(marker))
    {
        "desktop"
    } else {
        "unknown"
    }
}

fn browser(user_agent: &str) -> &'static str {
    let has = |markers: &[&str]| markers.iter().any(|marker| user_agent.contains(marker));

    if has(&["Edg/", "EdgA/", "EdgiOS/"]) {
        "Edge"
    } else if has(&["OPR/", "Opera"]) {
        "Opera"
    } else if has(&["SamsungBrowser/"]) {
        "Samsung Internet"
    } else if has(&["Firefox/", "FxiOS/"]) {
        "Firefox"
    } else if has(&["Chrome/", "CriOS/"]) {
        "Chrome"
    } else if has(&["Safari/"]) {
        "Safari"
    } else {
        "Other"
    }
}

fn os(user_agent: &str) -> &'static str {
    let has = |markers: &[&str]| markers.iter().any(|marker| user_agent.contains(marker));

    if has(&["iPhone", "iPad", "iPod"]) {
        "iOS"
    } else if has(&["Android"]) {
        "Android"
    } else if has(&["CrOS"]) {
        "ChromeOS"
    } else if has(&["Windows"]) {
        "Windows"
    } else if has(&["Macintosh", "Mac OS X"]) {
        "macOS"
    } else if has(&["Linux", "X11"]) {
        "Linux"
    } else {
        "Other"
    }
}

/// `CF-IPCountry`, without Cloudflare's "unknown" (`XX`) and Tor (`T1`) codes.
fn country(header: Option<&str>) -> Option<String> {
    let code = php_trim(header.unwrap_or_default()).to_ascii_uppercase();
    let is_code = code.len() == 2 && code.bytes().all(|byte| byte.is_ascii_uppercase());

    (is_code && code != "XX" && code != "T1").then_some(code)
}

fn referrer_host(referrer: &str) -> Option<String> {
    let host = url_host(referrer)?.to_lowercase();

    Some(host.strip_prefix("www.").map(str::to_owned).unwrap_or(host))
}

/// The host as PHP's `parse_url` finds it: after `scheme://` (or a leading `//`), without
/// user info or port.
fn url_host(url: &str) -> Option<&str> {
    let rest = match url.split_once("://") {
        Some((scheme, rest))
            if !scheme.is_empty()
                && scheme
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.')) =>
        {
            rest
        }
        _ => url.strip_prefix("//")?,
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host_and_port = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    let host = match host_and_port.find(']') {
        Some(end) if host_and_port.starts_with('[') => &host_and_port[..=end],
        _ => host_and_port.split(':').next().unwrap_or_default(),
    };

    (!host.is_empty()).then_some(host)
}

/// `Str::limit($referrer, 2048, '')`.
fn limit_referrer_url(referrer: &str) -> String {
    if referrer.chars().count() <= REFERRER_URL_LIMIT {
        return referrer.to_owned();
    }

    referrer
        .chars()
        .take(REFERRER_URL_LIMIT)
        .collect::<String>()
        .trim_end()
        .to_owned()
}

/// `substr(hash('sha256', ip.'|'.ua.'|'.config('app.key')), 0, 32)`. `APP_KEY` is used as
/// written, `base64:` prefix included, so hashes from soul keep matching.
fn visitor_hash(ip: &str, user_agent: &str) -> String {
    let key = laravel::config().app.key.clone().unwrap_or_default();
    let digest = Sha256::digest(format!("{ip}|{user_agent}|{key}"));

    hex::encode(digest)[..32].to_owned()
}

fn php_trim(value: &str) -> &str {
    value.trim_matches([' ', '\t', '\n', '\r', '\0', '\x0B'])
}

/// PHP truthiness of a string: `''` and `'0'` are false.
fn is_truthy(value: &str) -> bool {
    !value.is_empty() && value != "0"
}
