use laravel::config::Section;

/// The proxies in front of the app (Cloudflare's ranges, a local reverse proxy),
/// as IPs/CIDRs or `*`. Without them `request.ip()` is the proxy for every client,
/// which turns the `email|ip` login throttle into a lockout anyone can trigger, and
/// generated URLs use `http://` behind TLS. Empty trusts nothing (local dev).
#[derive(Debug, Clone, Section)]
pub struct Proxies {
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub trusted: Vec<String>,
}
