use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

/// soul-rust runs on SQLite only: the same file soul (PHP) used, shared by the
/// web, queue and scheduler processes. WAL plus a busy timeout let those three
/// processes write without `database is locked` errors.
pub const DEFAULT_SQLITE_URL: &str =
    "sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal&synchronous=normal&busy_timeout=5000";

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "sqlite",
            // Whole seconds, so timestamps look like the ones adopted from soul
            // (`soul:adopt-database`, spike Q2). `DB_TIME_PRECISION` may still override it.
            ConnectionConfig::new(DEFAULT_SQLITE_URL).time_precision(0),
        )
        .apply_env(env);

    database
}
