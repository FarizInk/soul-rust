use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// The 9router AI gateway that summarizes links (soul's `services.ninerouter`).
#[derive(Debug, Clone, Section)]
pub struct NineRouter {
    #[env("NINEROUTER_URL")]
    pub base_url: Option<String>,
    #[env("NINEROUTER_KEY")]
    pub api_key: Option<String>,
    #[env("NINEROUTER_LLM_MODEL", default = "ollama/glm-5.3-flash")]
    pub llm_model: String,
    /// A 9router web fetch provider such as `fetch-combo`. Unset skips 9router for fetching:
    /// its Ollama fetch 502s and puts the whole provider into cooldown (soul `57529aa`).
    #[env("NINEROUTER_FETCH_MODEL")]
    pub fetch_model: Option<String>,
}

/// Jina Reader, called directly to turn a URL into text. Works without a key (rate-limited).
#[derive(Debug, Clone, Section)]
pub struct Jina {
    #[env("JINA_READER_URL", default = "https://r.jina.ai")]
    pub reader_url: String,
    #[env("JINA_API_KEY")]
    pub api_key: Option<String>,
}

/// Ollama's hosted web fetch (`POST {OLLAMA_API_URL}/api/web_fetch`), called directly with an
/// ollama.com API key. Unset key skips it.
#[derive(Debug, Clone, Section)]
pub struct Ollama {
    #[env("OLLAMA_API_URL", default = "https://ollama.com")]
    pub api_url: String,
    #[env("OLLAMA_API_KEY")]
    pub api_key: Option<String>,
}

/// The Spotify app behind `/spotify` and `GET /api/spotify/token` (soul's `services.spotify`).
#[derive(Debug, Clone, Section)]
pub struct Spotify {
    #[env("SPOTIFY_CLIENT_ID")]
    pub client_id: Option<String>,
    #[env("SPOTIFY_CLIENT_SECRET")]
    pub client_secret: Option<String>,
    #[env("SPOTIFY_REDIRECT_URI")]
    pub redirect_uri: Option<String>,
    #[env(
        "SPOTIFY_SCOPES",
        default = "user-read-private,user-read-currently-playing,user-top-read,user-read-playback-state"
    )]
    pub scopes: String,
}
