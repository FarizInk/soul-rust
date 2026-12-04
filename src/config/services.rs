use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// The chat model that writes link summaries: any OpenAI-compatible `/chat/completions` endpoint
/// (Ollama Cloud by default; 9router, OpenRouter, Z.ai and the like only need a different env).
#[derive(Debug, Clone, Section)]
pub struct Ai {
    #[env("AI_BASE_URL", default = "https://ollama.com/v1")]
    pub base_url: String,
    #[env("AI_API_KEY")]
    pub api_key: Option<String>,
    #[env("AI_MODEL", default = "glm-5.3-flash")]
    pub model: String,
}

/// Ollama's hosted web fetch (`POST {OLLAMA_API_URL}/api/web_fetch`), which turns a link into page
/// text. Its own key so a non-Ollama `AI_API_KEY` is never sent to ollama.com; unset skips it.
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
