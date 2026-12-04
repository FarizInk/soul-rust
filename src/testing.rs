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
        ("AI_API_KEY", "ai-key"),
        ("AI_BASE_URL", "https://ai.test/v1"),
        ("AI_MODEL", "glm-5.3-flash"),
        ("APP_DEBUG", "true"),
        ("APP_ENV", "testing"),
        // Tests read the developer's .env: its app name and real buckets must not leak in.
        ("APP_NAME", "Soul"),
        ("AWS_ACCESS_KEY_ID", ""),
        ("AWS_BACKUP_ACCESS_KEY_ID", ""),
        ("AWS_BACKUP_BUCKET", ""),
        ("AWS_BACKUP_ENDPOINT", ""),
        ("AWS_BACKUP_REGION", ""),
        ("AWS_BACKUP_SECRET_ACCESS_KEY", ""),
        ("AWS_BACKUP_URL", ""),
        ("AWS_BACKUP_USE_PATH_STYLE_ENDPOINT", ""),
        ("AWS_BUCKET", ""),
        ("AWS_DEFAULT_REGION", "us-east-1"),
        ("AWS_ENDPOINT", ""),
        ("AWS_SECRET_ACCESS_KEY", ""),
        ("AWS_URL", ""),
        ("AWS_USE_PATH_STYLE_ENDPOINT", "false"),
        ("BACKUP_DISK", "local"),
        ("BACKUP_NAME", ""),
        ("BACKUP_TIMEZONE", "Asia/Jakarta"),
        ("BCRYPT_ROUNDS", "4"),
        ("BROADCAST_CONNECTION", "discard"),
        ("CACHE_STORE", "memory"),
        ("FEATURE_STORE", "memory"),
        ("INERTIA_SSR", "false"),
        ("MAIL_MAILER", "log"),
        ("OLLAMA_API_KEY", "ollama-key"),
        ("OLLAMA_API_URL", "https://ollama.test"),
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
