use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    base().refresh_database()
}

/// Like [`configure`], but on the database at `url` with no test transaction around each test,
/// for code that needs a plain connection: `VACUUM INTO` and `ATTACH` (backups) refuse to run
/// inside a transaction. Give every test its own file.
pub fn configure_on_database(url: &str) -> ApplicationBuilder {
    base().with_env("DATABASE_URL", url)
}

fn base() -> ApplicationBuilder {
    crate::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_envs([
        ("APP_ENV", "testing"),
        ("APP_DEBUG", "true"),
        ("BACKUP_DISK", "local"),
        ("BACKUP_NAME", ""),
        ("BACKUP_TIMEZONE", "Asia/Jakarta"),
        ("BCRYPT_ROUNDS", "4"),
        ("BROADCAST_CONNECTION", "discard"),
        ("CACHE_STORE", "memory"),
        ("FEATURE_STORE", "memory"),
        ("INERTIA_SSR", "false"),
        ("JINA_API_KEY", ""),
        ("JINA_READER_URL", "https://reader.test"),
        ("MAIL_MAILER", "log"),
        ("NINEROUTER_FETCH_MODEL", ""),
        ("NINEROUTER_KEY", "router-key"),
        ("NINEROUTER_LLM_MODEL", "ollama/glm-5.3-flash"),
        ("NINEROUTER_URL", "https://router.test"),
        ("OTEL_SDK_DISABLED", "true"),
        ("QUEUE_CONNECTION", "sync"),
        ("SEARCH_ENGINE", "database"),
        ("SESSION_DRIVER", "memory"),
        ("SHORTLINK_BASE_URL", ""),
        ("SHORTLINK_TIMEZONE", "Asia/Jakarta"),
        ("SMS_SENDER", "log"),
        ("SPOTIFY_CLIENT_ID", "spotify-client"),
        ("SPOTIFY_CLIENT_SECRET", "spotify-secret"),
        ("SPOTIFY_REDIRECT_URI", "https://soul.test/spotify/callback"),
        ("SPOTIFY_SCOPES", "user-read-private,user-read-currently-playing"),
        ("WORKFLOW_STORE", "memory"),
    ])
}
