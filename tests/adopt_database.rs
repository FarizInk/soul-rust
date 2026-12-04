use laravel::db;
use laravel::testing::prelude::*;

const PHP_FRAMEWORK_TABLES: [&str; 6] = ["cache", "cache_locks", "jobs", "failed_jobs", "job_batches", "sessions"];
const SOUL_TABLES_MIGRATION: &str = "2026_12_04_100000_create_soul_tables";

/// Turn the freshly migrated test database into what soul (PHP) leaves behind:
/// soul's app tables, PHP's framework tables and PHP's `migrations` rows.
async fn make_php_shaped() -> laravel::Result<()> {
    db::query!(
        "DROP TABLE sessions; DROP TABLE cache; DROP TABLE cache_locks; DROP TABLE jobs;
         DROP TABLE failed_jobs; DROP TABLE job_batches; DROP TABLE job_batch_jobs;
         DELETE FROM migrations;"
    )
    .unprepared()
    .await?;
    db::default_connection()?
        .query(include_str!("fixtures/php_framework_tables.sql"))
        .unprepared()
        .await?;
    db::query!(
        "INSERT INTO migrations (migration, batch) VALUES
            ('0001_01_01_000000_create_users_table', 1),
            ('2026_12_04_000000_add_link_summarize_failures_to_notes_table', 2);
         INSERT INTO notes (id, name, created_at, updated_at, deleted_at)
            VALUES ('0b9c5f0e-6a43-4d5e-9d2a-3f1c2b7e8a90', 'php note', '2026-05-13 10:59:55', '2026-05-14 08:00:00', NULL);"
    )
    .unprepared()
    .await?;
    Ok(())
}

async fn table_exists(name: &str) -> laravel::Result<bool> {
    let count = db::query!("SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = {name}")
        .scalar::<i64>()
        .await?;
    Ok(count == Some(1))
}

async fn recorded_migrations() -> laravel::Result<Vec<String>> {
    db::query!("SELECT migration FROM migrations ORDER BY id")
        .select_as::<String>()
        .await
}

#[laravel::test]
async fn adopts_a_php_database(app: Application) -> laravel::Result<()> {
    make_php_shaped().await?;

    app.command("soul:adopt-database").await.assert_successful();

    for table in PHP_FRAMEWORK_TABLES {
        assert!(table_exists(&format!("php_{table}")).await?, "php_{table} kept");
        assert!(!table_exists(table).await?, "{table} left for `migrate`");
    }
    let migrations = recorded_migrations().await?;
    assert!(migrations.contains(&SOUL_TABLES_MIGRATION.to_string()));
    assert!(
        !migrations
            .iter()
            .any(|m| m.starts_with("2026_12_04_1000") && m != SOUL_TABLES_MIGRATION)
    );

    Ok(())
}

async fn note_columns() -> laravel::Result<Vec<String>> {
    db::query!("SELECT name FROM pragma_table_info('notes')")
        .select_as::<String>()
        .await
}

/// Production soul ran without its last migration (`37a6f4a`, `link_summarize_failures`), so the
/// column soul-rust's models read was missing after the 2026-12-04 cutover.
#[laravel::test]
async fn adoption_adds_the_summarize_failures_column_soul_had_not_migrated(app: Application) -> laravel::Result<()> {
    make_php_shaped().await?;
    db::query!(
        "ALTER TABLE notes DROP COLUMN link_summarize_failures;
         DELETE FROM migrations WHERE migration = '2026_12_04_000000_add_link_summarize_failures_to_notes_table';"
    )
    .unprepared()
    .await?;

    app.command("soul:adopt-database --dry-run")
        .await
        .assert_successful()
        .assert_output_contains("add notes.link_summarize_failures");
    assert!(!note_columns().await?.contains(&"link_summarize_failures".to_owned()));

    app.command("soul:adopt-database").await.assert_successful();

    assert!(note_columns().await?.contains(&"link_summarize_failures".to_owned()));
    let failures = db::query!("SELECT link_summarize_failures FROM notes WHERE name = 'php note'")
        .scalar::<i64>()
        .await?;
    assert_eq!(failures, Some(0));
    Ok(())
}

#[laravel::test]
async fn an_adopted_database_missing_the_column_gets_it_on_a_second_run(app: Application) -> laravel::Result<()> {
    make_php_shaped().await?;
    app.command("soul:adopt-database").await.assert_successful();
    db::query!("ALTER TABLE notes DROP COLUMN link_summarize_failures")
        .unprepared()
        .await?;

    app.command("soul:adopt-database").await.assert_successful();

    assert!(note_columns().await?.contains(&"link_summarize_failures".to_owned()));
    Ok(())
}

#[laravel::test]
async fn adoption_normalizes_php_timestamps(app: Application) -> laravel::Result<()> {
    make_php_shaped().await?;

    app.command("soul:adopt-database").await.assert_successful();

    let row = db::query!("SELECT created_at, updated_at, deleted_at FROM notes WHERE name = 'php note'")
        .select_one()
        .await?
        .expect("note");
    assert_eq!(row.try_get::<String>("created_at")?, "2026-05-13T10:59:55+00:00");
    assert_eq!(row.try_get::<String>("updated_at")?, "2026-05-14T08:00:00+00:00");
    assert_eq!(row.try_get::<Option<String>>("deleted_at")?, None);

    Ok(())
}

#[laravel::test]
async fn adopting_twice_changes_nothing(app: Application) -> laravel::Result<()> {
    make_php_shaped().await?;
    app.command("soul:adopt-database").await.assert_successful();
    let before = recorded_migrations().await?;

    app.command("soul:adopt-database")
        .await
        .assert_successful()
        .assert_error_output_contains("already adopted");

    assert_eq!(recorded_migrations().await?, before);

    Ok(())
}

#[laravel::test]
async fn a_database_built_by_soul_rust_counts_as_adopted(app: Application) -> laravel::Result<()> {
    app.command("soul:adopt-database")
        .await
        .assert_successful()
        .assert_error_output_contains("already adopted");

    Ok(())
}

#[laravel::test]
async fn refuses_a_database_without_soul_tables(app: Application) -> laravel::Result<()> {
    make_php_shaped().await?;
    db::query!("DROP TABLE short_link_clicks").statement().await?;

    app.command("soul:adopt-database")
        .await
        .assert_failed()
        .assert_error_output_contains("short_link_clicks");

    assert!(table_exists("cache").await?, "nothing renamed");
    assert!(
        !recorded_migrations()
            .await?
            .contains(&SOUL_TABLES_MIGRATION.to_string())
    );

    Ok(())
}

#[laravel::test]
async fn dry_run_only_prints_the_plan(app: Application) -> laravel::Result<()> {
    make_php_shaped().await?;

    app.command("soul:adopt-database --dry-run")
        .await
        .assert_successful()
        .assert_output_contains("php_sessions");

    assert!(table_exists("sessions").await?, "nothing renamed");
    assert!(
        !recorded_migrations()
            .await?
            .contains(&SOUL_TABLES_MIGRATION.to_string())
    );
    let created_at = db::query!("SELECT created_at FROM notes WHERE name = 'php note'")
        .scalar::<String>()
        .await?;
    assert_eq!(created_at.as_deref(), Some("2026-05-13 10:59:55"));

    Ok(())
}
