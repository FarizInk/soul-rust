//! Restoring a backup over the live database (spec §4.15). The backup is attached next to the
//! live database and its app tables are copied over in one transaction, so the web, queue and
//! scheduler processes keep running on the same file and a failure leaves everything as it was.
//! Runtime tables (sessions, cache, queue, migrations, soul's `php_*` leftovers) stay as they are.

use std::collections::HashSet;
use std::io::{BufReader, BufWriter};
use std::path::Path;

use flate2::read::GzDecoder;
use laravel::db;
use laravel::db::sqlx::{self, AssertSqlSafe, Sqlite, SqliteConnection};
use laravel::stream::TryStreamExt;
use tokio::io::AsyncWriteExt;

use super::Backup;

const RUNTIME_TABLES: &[&str] = &[
    "migrations",
    "sessions",
    "cache",
    "cache_locks",
    "jobs",
    "job_batches",
    "job_batch_jobs",
    "failed_jobs",
];
const RUNTIME_PREFIX: &str = "php_";
/// A file without these isn't a soul database.
const REQUIRED_TABLES: &[&str] = &["users", "notes"];

/// Rows copied per table.
#[derive(Debug, Default)]
pub struct Restored {
    pub tables: Vec<(String, u64)>,
}

pub async fn restore(backup: &Backup) -> laravel::Result<Restored> {
    if backup.legacy {
        return Err(laravel::Error::msg(
            "Backups in the old format (.zip) can't be restored.",
        ));
    }
    let work = tempfile::tempdir()?;
    let archive = work.path().join("backup.sqlite.gz");

    let mut file = super::disk()?.read_stream(&backup.path).await?;
    let mut out = tokio::fs::File::create(&archive).await?;
    while let Some(chunk) = file.stream.try_next().await? {
        out.write_all(&chunk).await?;
    }
    out.flush().await?;
    drop(out);

    from_archive(&archive).await
}

/// Restores a `.sqlite.gz` file.
pub async fn from_archive(archive: &Path) -> laravel::Result<Restored> {
    let work = tempfile::tempdir()?;
    let sqlite = work.path().join("backup.sqlite");
    let (source, target) = (archive.to_owned(), sqlite.clone());
    laravel::task::spawn_blocking(move || gunzip(&source, &target)).await??;

    from_sqlite(&sqlite).await
}

/// Restores a plain SQLite file.
pub async fn from_sqlite(path: &Path) -> laravel::Result<Restored> {
    // ATTACH and `PRAGMA foreign_keys` belong to one connection, so the whole restore runs on
    // a connection of its own, which goes back to the pool as it came.
    let mut connection = db::default_connection_for::<Sqlite>()?.acquire().await?;
    sqlx::query("ATTACH DATABASE ? AS backup")
        .bind(path.to_string_lossy().into_owned())
        .execute(&mut *connection)
        .await?;

    let restored = copy_tables(&mut connection).await;
    if restored.is_err() {
        let _ = sqlx::query("ROLLBACK").execute(&mut *connection).await;
    }
    let foreign_keys = sqlx::query("PRAGMA foreign_keys = ON").execute(&mut *connection).await;
    let detached = sqlx::query("DETACH DATABASE backup").execute(&mut *connection).await;

    let restored = restored?;
    foreign_keys?;
    detached?;
    Ok(restored)
}

async fn copy_tables(connection: &mut SqliteConnection) -> laravel::Result<Restored> {
    let check: Vec<String> = sqlx::query_scalar("PRAGMA backup.integrity_check")
        .fetch_all(&mut *connection)
        .await?;
    if check != ["ok"] {
        return Err(laravel::Error::msg(format!(
            "The backup failed its integrity check: {}",
            check.iter().take(3).cloned().collect::<Vec<_>>().join("; ")
        )));
    }

    let in_backup = tables(connection, "backup").await?;
    let missing: Vec<&str> = REQUIRED_TABLES
        .iter()
        .copied()
        .filter(|table| !in_backup.iter().any(|name| name == table))
        .collect();
    if !missing.is_empty() {
        return Err(laravel::Error::msg(format!(
            "The backup is not a soul database (missing tables: {}).",
            missing.join(", ")
        )));
    }
    let live: HashSet<String> = tables(connection, "main").await?.into_iter().collect();
    let mut copies = Vec::new();
    for table in in_backup {
        if !live.contains(&table) || RUNTIME_TABLES.contains(&table.as_str()) || table.starts_with(RUNTIME_PREFIX) {
            continue;
        }
        let in_backup: HashSet<String> = columns(connection, &table, "backup").await?.into_iter().collect();
        let shared: Vec<String> = columns(connection, &table, "main")
            .await?
            .into_iter()
            .filter(|column| in_backup.contains(column))
            .map(|column| quote(&column))
            .collect();
        copies.push((table, shared.join(", ")));
    }

    // Off before BEGIN (it's a no-op inside a transaction), so deleting a parent table doesn't
    // cascade into rows already copied back.
    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *connection)
        .await?;
    sqlx::query("BEGIN IMMEDIATE").execute(&mut *connection).await?;
    for (table, _) in &copies {
        sqlx::query(AssertSqlSafe(format!("DELETE FROM main.{}", quote(table))))
            .execute(&mut *connection)
            .await?;
    }
    let mut restored = Restored::default();
    for (table, columns) in &copies {
        let table_name = quote(table);
        // Identifiers come from the two schemas and are quoted, never from a request.
        let copied = sqlx::query(AssertSqlSafe(format!(
            "INSERT INTO main.{table_name} ({columns}) SELECT {columns} FROM backup.{table_name}"
        )))
        .execute(&mut *connection)
        .await?;
        restored.tables.push((table.clone(), copied.rows_affected()));
    }
    sqlx::query("COMMIT").execute(&mut *connection).await?;

    Ok(restored)
}

async fn tables(connection: &mut SqliteConnection, schema: &str) -> laravel::Result<Vec<String>> {
    let sql = format!(
        "SELECT name FROM {schema}.sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name"
    );
    Ok(sqlx::query_scalar(AssertSqlSafe(sql))
        .fetch_all(&mut *connection)
        .await?)
}

async fn columns(connection: &mut SqliteConnection, table: &str, schema: &str) -> laravel::Result<Vec<String>> {
    Ok(
        sqlx::query_scalar("SELECT name FROM pragma_table_info(?1, ?2) ORDER BY cid")
            .bind(table)
            .bind(schema)
            .fetch_all(&mut *connection)
            .await?,
    )
}

fn quote(identifier: &str) -> String {
    format!("\"{}\"", identifier.replace('"', "\"\""))
}

fn gunzip(source: &Path, target: &Path) -> std::io::Result<()> {
    let mut decoder = GzDecoder::new(BufReader::new(std::fs::File::open(source)?));
    let mut writer = BufWriter::new(std::fs::File::create(target)?);
    std::io::copy(&mut decoder, &mut writer)?;
    writer
        .into_inner()
        .map_err(std::io::IntoInnerError::into_error)?
        .sync_all()?;

    Ok(())
}
