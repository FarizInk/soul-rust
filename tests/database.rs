use laravel::db;
use laravel::testing::prelude::*;

/// The web, queue and scheduler processes share one SQLite file in production.
/// Without WAL, concurrent writers hit `database is locked`.
#[laravel::test]
async fn sqlite_runs_in_wal_mode(_app: Application) -> laravel::Result<()> {
    let row = db::query!("PRAGMA journal_mode")
        .select_one()
        .await?
        .expect("pragma row");
    let mode: String = row.try_get("journal_mode")?;

    assert_eq!(mode.to_lowercase(), "wal");

    Ok(())
}
