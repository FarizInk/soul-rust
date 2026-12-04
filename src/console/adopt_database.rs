use laravel::console::{Console, command};
use laravel::db;
use laravel::db::sqlx::AssertSqlSafe;

const SOUL_TABLES_MIGRATION: &str = "2026_12_04_100000_create_soul_tables";

/// soul's app tables with the columns PHP filled with `Y-m-d H:i:s` UTC
/// timestamps. laravel-rust writes `Y-m-d\TH:i:sP` instead (spike Q2), so
/// adoption rewrites these to keep string comparisons in SQL consistent.
const SOUL_TABLES: &[(&str, &[&str])] = &[
    (
        "users",
        &[
            "email_verified_at",
            "two_factor_confirmed_at",
            "created_at",
            "updated_at",
        ],
    ),
    (
        "personal_access_tokens",
        &["last_used_at", "expires_at", "created_at", "updated_at"],
    ),
    ("api_keys", &["last_used_at", "revoked_at", "created_at", "updated_at"]),
    ("notes", &["created_at", "updated_at", "deleted_at"]),
    ("tags", &["created_at", "updated_at", "deleted_at"]),
    ("taggable_relations", &["created_at"]),
    ("files", &["created_at", "updated_at", "deleted_at"]),
    ("drawings", &["created_at", "updated_at"]),
    (
        "transactions",
        &["transaction_date", "created_at", "updated_at", "deleted_at"],
    ),
    ("metadata", &["created_at", "updated_at"]),
    (
        "short_links",
        &["expires_at", "last_clicked_at", "created_at", "updated_at"],
    ),
    ("short_link_clicks", &["clicked_at", "created_at"]),
];

/// PHP framework tables whose layout differs from laravel-rust's (spike Q7).
/// They are kept as `php_<name>` for reference; `migrate` then creates the new ones.
const PHP_FRAMEWORK_TABLES: &[&str] = &["cache", "cache_locks", "jobs", "failed_jobs", "job_batches", "sessions"];

/// Columns added by soul's late migrations. Production soul was cut over without
/// `2026_12_04_000000_add_link_summarize_failures_to_notes_table` (soul `37a6f4a`), so
/// adoption adds any that are missing, with the DDL Laravel's SQLite grammar wrote.
const LATE_COLUMNS: &[(&str, &str, &str)] = &[("notes", "link_summarize_failures", "integer not null default '0'")];

// Table and column names below only ever come from these constants, which is
// what makes the `AssertSqlSafe` identifier interpolation further down safe.
const PHP_TIMESTAMP_GLOB: &str = "[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9] [0-9][0-9]:[0-9][0-9]:[0-9][0-9]";

/// Take over soul's production database without re-running its DDL.
#[command("soul:adopt-database")]
pub async fn adopt_database(
    /// Print what would change without touching the database.
    #[arg(long)]
    dry_run: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let missing = missing_tables().await?;
    if !missing.is_empty() {
        console.error(format!("Not a soul database, missing tables: {}.", missing.join(", ")));
        return Ok(1);
    }

    let late_columns = missing_late_columns().await?;
    for (table, column, _) in &late_columns {
        console.line(format!("add {table}.{column}"));
    }

    if is_adopted().await? {
        if late_columns.is_empty() {
            console.info("Database already adopted, nothing to do.");
        } else if dry_run {
            console.info("Dry run, nothing changed.");
        } else {
            db::transaction(async |_tx| add_columns(&late_columns).await).await?;
            console.success("Missing columns added.");
        }
        return Ok(0);
    }

    let renames = framework_tables_to_rename().await?;
    for table in &renames {
        console.line(format!("rename {table} -> php_{table}"));
    }
    for (table, column, rows) in php_timestamps().await? {
        console.line(format!("normalize {table}.{column} ({rows} rows)"));
    }
    console.line(format!("record migration {SOUL_TABLES_MIGRATION}"));

    if dry_run {
        console.info("Dry run, nothing changed.");
        return Ok(0);
    }

    db::transaction(async |_tx| {
        add_columns(&late_columns).await?;
        let connection = db::default_connection()?;
        for table in &renames {
            connection
                .query(AssertSqlSafe(format!(r#"ALTER TABLE "{table}" RENAME TO "php_{table}""#)))
                .statement()
                .await?;
        }
        for (table, columns) in SOUL_TABLES {
            for column in *columns {
                connection
                    .query(AssertSqlSafe(format!(
                        r#"UPDATE "{table}" SET "{column}" = replace("{column}", ' ', 'T') || '+00:00' WHERE "{column}" GLOB '{PHP_TIMESTAMP_GLOB}'"#
                    )))
                    .statement()
                    .await?;
            }
        }
        db::query!(
            "INSERT INTO migrations (migration, batch)
             SELECT {SOUL_TABLES_MIGRATION}, COALESCE(MAX(batch), 0) + 1 FROM migrations"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await?;

    console.success("Database adopted. Run `migrate` next to create laravel-rust's framework tables.");
    Ok(0)
}

async fn missing_late_columns() -> laravel::Result<Vec<(&'static str, &'static str, &'static str)>> {
    let mut missing = Vec::new();
    for &(table, column, ddl) in LATE_COLUMNS {
        let count = db::query!("SELECT COUNT(*) FROM pragma_table_info({table}) WHERE name = {column}")
            .scalar::<i64>()
            .await?;
        if count == Some(0) {
            missing.push((table, column, ddl));
        }
    }
    Ok(missing)
}

async fn add_columns(columns: &[(&str, &str, &str)]) -> laravel::Result<()> {
    let connection = db::default_connection()?;
    for (table, column, ddl) in columns {
        connection
            .query(AssertSqlSafe(format!(
                r#"ALTER TABLE "{table}" ADD COLUMN "{column}" {ddl}"#
            )))
            .statement()
            .await?;
    }
    Ok(())
}

async fn table_exists(name: &str) -> laravel::Result<bool> {
    let count = db::query!("SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = {name}")
        .scalar::<i64>()
        .await?;
    Ok(count == Some(1))
}

async fn missing_tables() -> laravel::Result<Vec<&'static str>> {
    let mut missing = Vec::new();
    for table in SOUL_TABLES.iter().map(|(table, _)| *table).chain(["migrations"]) {
        if !table_exists(table).await? {
            missing.push(table);
        }
    }
    Ok(missing)
}

async fn is_adopted() -> laravel::Result<bool> {
    let count = db::query!("SELECT COUNT(*) FROM migrations WHERE migration = {SOUL_TABLES_MIGRATION}")
        .scalar::<i64>()
        .await?;
    Ok(count.unwrap_or(0) > 0)
}

async fn framework_tables_to_rename() -> laravel::Result<Vec<&'static str>> {
    let mut tables = Vec::new();
    for table in PHP_FRAMEWORK_TABLES {
        if table_exists(table).await? {
            tables.push(*table);
        }
    }
    Ok(tables)
}

async fn php_timestamps() -> laravel::Result<Vec<(&'static str, &'static str, i64)>> {
    let connection = db::default_connection()?;
    let mut found = Vec::new();
    for (table, columns) in SOUL_TABLES {
        for column in *columns {
            let rows = connection
                .query(AssertSqlSafe(format!(
                    r#"SELECT COUNT(*) FROM "{table}" WHERE "{column}" GLOB '{PHP_TIMESTAMP_GLOB}'"#
                )))
                .scalar::<i64>()
                .await?
                .unwrap_or(0);
            if rows > 0 {
                found.push((*table, *column, rows));
            }
        }
    }
    Ok(found)
}
