//! Creating, restoring and pruning backups (spec §4.15, inventory §13). `VACUUM INTO` and
//! `ATTACH` can't run inside the transaction every other test runs in, so each test here gets a
//! migrated database file of its own. The ideas of soul's `RestoreDatabaseTest` carry over:
//! restoring over the live database, leaving it untouched when the restore fails, and keeping
//! the live runtime tables.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use laravel::db;
use laravel::db::sqlx::{self, Connection, Row};
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

use app::actions::backups;
use app::config::backups::Backups;
use app::models::{Metadata, Note, User};

static DATABASES: AtomicUsize = AtomicUsize::new(0);

fn scratch_dir() -> PathBuf {
    let dir = std::env::temp_dir().join("soul-rust-backup-tests");
    std::fs::create_dir_all(&dir).expect("a temp dir");
    dir
}

fn scratch_path(extension: &str) -> PathBuf {
    let n = DATABASES.fetch_add(1, Ordering::SeqCst);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    scratch_dir().join(format!("{}-{n}-{nanos}.{extension}", std::process::id()))
}

fn scratch_database() -> Application {
    let url = format!(
        "sqlite://{}?mode=rwc&journal_mode=wal&busy_timeout=5000",
        scratch_path("sqlite").display()
    );
    app::testing::configure_on_database(&url).create()
}

fn scratch_database_in_local() -> Application {
    let url = format!("sqlite://{}?mode=rwc", scratch_path("sqlite").display());
    app::testing::configure_on_database(&url)
        .with_env("APP_ENV", "local")
        .create()
}

fn url(path: &str) -> String {
    format!("{}{path}", laravel::config().app.url)
}

fn folder() -> String {
    laravel::config().section::<Backups>().name()
}

fn at(time: &str) -> Timestamp {
    time.parse().unwrap()
}

async fn migrate(app: &Application) {
    app.command("migrate --force").await.assert_successful();
}

async fn note(name: &str) -> laravel::Result<Note> {
    create!(Note::factory() { name: name }).await
}

async fn note_names() -> laravel::Result<Vec<String>> {
    db::query!("SELECT name FROM notes ORDER BY name")
        .select_as::<String>()
        .await
}

async fn backup_names() -> laravel::Result<Vec<String>> {
    Ok(backups::list().await?.into_iter().map(|backup| backup.name).collect())
}

async fn gunzip_from_disk(path: &str) -> laravel::Result<PathBuf> {
    let bytes = storage::disk("backup")?.get_with_limit(path, 64 * 1024 * 1024).await?;
    let mut sqlite = Vec::new();
    GzDecoder::new(&bytes[..]).read_to_end(&mut sqlite)?;
    let file = scratch_path("sqlite");
    std::fs::write(&file, sqlite)?;
    Ok(file)
}

#[laravel::test(app = scratch_database)]
async fn creating_a_backup_stores_a_gzipped_snapshot(app: Application) -> laravel::Result<()> {
    migrate(&app).await;
    let disk = storage::fake("backup")?;
    let admin = User::factory().admin().create().await?;
    note("kept in the snapshot").await?;
    app.travel_to(at("2026-12-04T10:20:30Z"));

    app.post("/backups")
        .acting_as(&admin)
        .await
        .assert_redirect_to(url("/backups"))
        .assert_session_has("result", "Backup created successfully.");

    let path = format!("{0}/{0}-2026-12-04-10-20-30.sqlite.gz", folder());
    disk.assert_exists(&path).await;
    let snapshot = gunzip_from_disk(&path).await?;
    let mut connection = sqlx::SqliteConnection::connect(&format!("sqlite://{}?mode=ro", snapshot.display())).await?;
    let check: String = sqlx::query("PRAGMA integrity_check")
        .fetch_one(&mut connection)
        .await?
        .get(0);
    assert_eq!(check, "ok");
    let name: String = sqlx::query("SELECT name FROM notes")
        .fetch_one(&mut connection)
        .await?
        .get(0);
    assert_eq!(name, "kept in the snapshot");
    Ok(())
}

#[laravel::test(app = scratch_database)]
async fn restoring_brings_back_app_data_and_keeps_runtime_tables(app: Application) -> laravel::Result<()> {
    migrate(&app).await;
    let _disk = storage::fake("backup")?;
    let admin = User::factory().admin().create().await?;
    note("before").await?;
    let backup = backups::create("").await?;

    note("after").await?;
    Note::query().filter(Note::name.eq("before")).delete().await?;
    db::table("cache")
        .insert(db::values! { key: "live-cache", value: "x", expiration: laravel::now().timestamp() })
        .await?;
    let migrations = db::query!("SELECT COUNT(*) FROM migrations").scalar::<i64>().await?;

    app.post(format!("/backups/{}/restore", backup.name))
        .acting_as(&admin)
        .await
        .assert_redirect_to(url("/backups"))
        .assert_session_has("result", "Database restored successfully.");

    assert_eq!(note_names().await?, ["before"]);
    assert_eq!(
        db::query!("SELECT COUNT(*) FROM cache WHERE key = 'live-cache'")
            .scalar::<i64>()
            .await?,
        Some(1)
    );
    assert_eq!(
        db::query!("SELECT COUNT(*) FROM migrations").scalar::<i64>().await?,
        migrations
    );
    // Cascading foreign keys stay on afterwards.
    let user = User::factory().create().await?;
    create!(app::models::Drawing {
        user_id: user.id,
        title: "cascade",
    })
    .await?;
    User::query().filter(User::id.eq(user.id)).delete().await?;
    app.assert_database_count("drawings", 0).await;
    Ok(())
}

#[laravel::test(app = scratch_database)]
async fn a_broken_backup_is_refused_and_the_database_is_untouched(app: Application) -> laravel::Result<()> {
    migrate(&app).await;
    let _disk = storage::fake("backup")?;
    let admin = User::factory().admin().create().await?;
    note("live").await?;
    let mut garbage = GzEncoder::new(Vec::new(), Compression::default());
    garbage.write_all(&[0x42; 8192])?;
    let name = format!("{}-2026-12-01-00-00-00.sqlite.gz", folder());
    storage::disk("backup")?
        .put(&format!("{}/{name}", folder()), garbage.finish()?)
        .await?;

    app.post(format!("/backups/{name}/restore"))
        .acting_as(&admin)
        .await
        .assert_redirect_to(url("/backups"))
        .assert_session_where("error", |error: String| {
            error.starts_with("Failed to restore database: ")
        });

    assert_eq!(note_names().await?, ["live"]);
    Ok(())
}

#[laravel::test(app = scratch_database)]
async fn a_database_that_is_not_souls_is_refused(app: Application) -> laravel::Result<()> {
    migrate(&app).await;
    note("live").await?;
    let other = scratch_path("sqlite");
    let mut connection = sqlx::SqliteConnection::connect(&format!("sqlite://{}?mode=rwc", other.display())).await?;
    sqlx::query("CREATE TABLE notes (id TEXT)")
        .execute(&mut connection)
        .await?;
    connection.close().await?;

    let error = backups::restore::from_sqlite(&other).await.unwrap_err();

    assert!(error.to_string().contains("users"), "{error}");
    assert_eq!(note_names().await?, ["live"]);
    Ok(())
}

#[laravel::test(app = scratch_database)]
async fn db_restore_restores_by_name_index_or_path(app: Application) -> laravel::Result<()> {
    migrate(&app).await;
    let _disk = storage::fake("backup")?;
    note("first").await?;
    app.travel_to(at("2026-12-01T00:00:00Z"));
    let first = backups::create("").await?;
    note("second").await?;
    app.travel_to(at("2026-12-02T00:00:00Z"));
    backups::create("").await?;
    note("third").await?;

    app.command(&format!("db:restore {} --force", first.name))
        .await
        .assert_successful()
        .assert_error_output_contains("Database restored");
    assert_eq!(note_names().await?, ["first"]);

    // `db:list` numbers the newest backup 1.
    app.command("db:restore 1 --force").await.assert_successful();
    assert_eq!(note_names().await?, ["first", "second"]);

    let local = scratch_path("sqlite.gz");
    std::fs::write(&local, storage::disk("backup")?.get(&first.path).await?)?;
    app.command_args(["db:restore", "--path", local.to_str().unwrap(), "--force"])
        .await
        .assert_successful();
    assert_eq!(note_names().await?, ["first"]);

    app.command("db:restore 9 --force").await.assert_failed();
    Ok(())
}

#[laravel::test(app = scratch_database)]
async fn db_restore_without_force_asks_first(app: Application) -> laravel::Result<()> {
    migrate(&app).await;
    let _disk = storage::fake("backup")?;
    note("kept").await?;
    let backup = backups::create("").await?;
    note("also kept").await?;

    app.command(&format!("db:restore {}", backup.name))
        .expects_confirmation(format!("Restore {} over the current database?", backup.name), false)
        .await
        .assert_failed();
    assert_eq!(note_names().await?, ["also kept", "kept"]);
    Ok(())
}

#[laravel::test(app = scratch_database)]
async fn db_list_and_db_restore_without_arguments_list_the_backups(app: Application) -> laravel::Result<()> {
    migrate(&app).await;
    let _disk = storage::fake("backup")?;
    app.command("db:list")
        .await
        .assert_successful()
        .assert_error_output_contains("No backups found.");

    app.travel_to(at("2026-12-01T00:00:00Z"));
    let older = backups::create("").await?;
    app.travel_to(at("2026-12-02T00:00:00Z"));
    let newer = backups::create("auto-").await?;

    app.command("db:list")
        .await
        .assert_successful()
        .assert_output_contains(&format!("[1] {}", newer.name))
        .assert_output_contains(&format!("[2] {}", older.name));
    app.command("db:list --latest-only")
        .await
        .assert_successful()
        .assert_output_contains(&newer.name)
        .assert_output_missing(&older.name);
    app.command("db:restore")
        .await
        .assert_successful()
        .assert_output_contains(&format!("[2] {}", older.name));
    Ok(())
}

async fn save_settings(settings: serde_json::Value) -> laravel::Result<()> {
    create!(Metadata {
        name: "auto-backup-setting",
        data: settings,
    })
    .await?;
    Ok(())
}

#[laravel::test(app = scratch_database)]
async fn auto_backup_runs_at_the_set_time_and_keeps_the_newest_auto_backups(app: Application) -> laravel::Result<()> {
    migrate(&app).await;
    let _disk = storage::fake("backup")?;
    save_settings(json!({ "enabled": true, "schedule": "daily", "schedule_time": "02:00", "max_backups": 2 })).await?;
    app.travel_to(at("2026-11-01T00:00:00Z"));
    let manual = backups::create("").await?;

    // 02:00 in Asia/Jakarta is 19:00 UTC the day before.
    for day in ["2026-11-30", "2026-12-01", "2026-12-02"] {
        let date: laravel::time::civil::Date = day.parse().unwrap();
        let previous = date.yesterday().unwrap();
        app.travel_to(at(&format!("{previous}T19:00:00Z")));
        backups::run_auto_backup().await?;
    }
    app.travel_to(at("2026-12-02T19:01:00Z"));
    backups::run_auto_backup().await?;

    let name = folder();
    assert_eq!(
        backup_names().await?,
        [
            format!("auto-{name}-2026-12-01-19-00-00.sqlite.gz"),
            format!("auto-{name}-2026-11-30-19-00-00.sqlite.gz"),
            manual.name,
        ]
    );
    Ok(())
}

#[laravel::test(app = scratch_database)]
async fn auto_backup_does_nothing_when_disabled(app: Application) -> laravel::Result<()> {
    migrate(&app).await;
    let _disk = storage::fake("backup")?;
    save_settings(json!({ "enabled": false, "schedule": "daily", "schedule_time": "00:00", "max_backups": 3 })).await?;
    app.travel_to(at("2026-12-03T17:00:00Z"));

    backups::run_auto_backup().await?;

    assert!(backup_names().await?.is_empty());
    Ok(())
}

#[laravel::test(app = scratch_database_in_local)]
async fn auto_backup_is_off_in_local_development(app: Application) -> laravel::Result<()> {
    migrate(&app).await;
    let _disk = storage::fake("backup")?;
    app.travel_to(at("2026-12-03T17:00:00Z"));

    backups::run_auto_backup().await?;

    assert!(backup_names().await?.is_empty());
    let admin = User::factory().admin().create().await?;
    app.get("/backups")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("auto_backup_disabled_reason", |reason: String| reason.contains("local"));
    Ok(())
}
