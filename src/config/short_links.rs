use laravel::config::Section;

/// soul's `config/shortlinks.php`.
#[derive(Debug, Clone, Section)]
pub struct ShortLinks {
    /// Links are shared as `{base_url}/{slug}`. Production is `https://fariz.dev/s`, which a
    /// Cloudflare redirect rule forwards to this app's `/s/*`. Unset means `APP_URL/s`.
    #[env("SHORTLINK_BASE_URL")]
    pub base_url: Option<String>,
    /// The timezone that groups clicks into days in the stats.
    #[env("SHORTLINK_TIMEZONE", default = "Asia/Jakarta")]
    pub timezone: String,
}

impl ShortLinks {
    pub fn base(&self) -> String {
        let base = match self.base_url.as_deref().filter(|url| !url.is_empty()) {
            Some(url) => url.to_owned(),
            None => format!("{}/s", laravel::config().app.url.trim_end_matches('/')),
        };

        base.trim_end_matches('/').to_owned()
    }
}
