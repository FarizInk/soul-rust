//! Database backups (spec §4.15, inventory §13): gzipped `VACUUM INTO` snapshots on the `backup`
//! disk under `{BACKUP_NAME}/`, the scheduled auto backup, and restore. Replaces
//! spatie/laravel-backup, which has no Rust counterpart.
// LARAVEL-RUST-UPGRADE: switch to an official/mature backup package for laravel-rust once one exists.

pub mod restore;
pub mod settings;

use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};

use flate2::Compression;
use flate2::write::GzEncoder;
use laravel::db;
use laravel::db::sqlx::{self, Sqlite};
use laravel::storage::{self, Bytes, Disk};
use laravel::stream::{Stream, TryStreamExt, try_stream};
use laravel::time::Timestamp;
use laravel::time::civil::DateTime;
use serde::Serialize;
use tokio::io::AsyncReadExt;

use crate::config::backups::Backups;

pub const DISK: &str = "backup";
pub const AUTO_PREFIX: &str = "auto-";
const EXTENSION: &str = ".sqlite.gz";
/// spatie's archives (a SQL dump in a zip). Listed so they can be downloaded, never restored.
const LEGACY_EXTENSION: &str = ".zip";

#[derive(Debug, Clone, Serialize)]
pub struct Backup {
    pub name: String,
    pub path: String,
    /// `None` when the disk listed the file but couldn't say how big it is.
    pub size: Option<u64>,
    pub date: Timestamp,
    pub size_formatted: String,
    pub legacy: bool,
}

pub fn disk() -> laravel::Result<Disk> {
    storage::disk(DISK)
}

fn config() -> Backups {
    laravel::config().section::<Backups>().clone()
}

/// Backups on the disk, newest first.
pub async fn list() -> laravel::Result<Vec<Backup>> {
    let disk = disk()?;
    let folder = config().name();
    let paths: Vec<String> = match disk.files(&folder).try_collect().await {
        Ok(paths) => paths,
        Err(error) if error.is::<storage::NotFound>() => Vec::new(),
        Err(error) => return Err(error),
    };

    let mut backups = Vec::new();
    for path in paths {
        let name = path.rsplit('/').next().unwrap_or(&path).to_owned();
        let legacy = name.ends_with(LEGACY_EXTENSION);
        if !legacy && !name.ends_with(EXTENSION) {
            continue;
        }
        // One HEAD per file, and the production bucket now and then answers one with a bare 403:
        // that must cost the backup its size, not the whole page.
        let metadata = match disk.metadata(&path).await {
            Ok(metadata) => Some(metadata),
            Err(error) => {
                tracing::warn!(%path, error = %error, "Can't read backup metadata");
                None
            }
        };
        let modified = metadata
            .as_ref()
            .and_then(|metadata| metadata.last_modified)
            .and_then(|at| Timestamp::try_from(at).ok());
        let Some(date) = date_in_name(&name).or(modified) else {
            continue;
        };
        let size = metadata.map(|metadata| metadata.size);
        backups.push(Backup {
            size_formatted: size.map_or_else(|| "—".to_owned(), format_size),
            size,
            date,
            legacy,
            name,
            path,
        });
    }
    backups.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.name.cmp(&a.name)));

    Ok(backups)
}

/// The backup called `name`. Only names the listing knows resolve, so a crafted name can't
/// reach other files on the disk.
pub async fn find(name: &str) -> laravel::Result<Option<Backup>> {
    Ok(list().await?.into_iter().find(|backup| backup.name == name))
}

/// Snapshots the live database into `{prefix}{BACKUP_NAME}-Y-m-d-H-i-s.sqlite.gz` (UTC).
pub async fn create(prefix: &str) -> laravel::Result<Backup> {
    let work = tempfile::tempdir()?;
    let snapshot = work.path().join("snapshot.sqlite");
    let archive = work.path().join("snapshot.sqlite.gz");

    vacuum_into(&snapshot).await?;
    let (source, target) = (snapshot.clone(), archive.clone());
    laravel::task::spawn_blocking(move || gzip(&source, &target)).await??;

    let config = config();
    let name = format!(
        "{prefix}{}-{}{EXTENSION}",
        config.name(),
        laravel::now().strftime("%Y-%m-%d-%H-%M-%S")
    );
    let path = format!("{}/{name}", config.name());
    disk()?.write_stream(&path, file_chunks(archive)).await?;

    find(&name)
        .await?
        .ok_or_else(|| laravel::Error::msg(format!("Backup {name} was written but can't be found.")))
}

/// `false` when there is no such backup.
pub async fn delete(name: &str) -> laravel::Result<bool> {
    let Some(backup) = find(name).await? else {
        return Ok(false);
    };
    disk()?.delete(&backup.path).await?;

    Ok(true)
}

/// Keeps the newest `keep` automatic backups. Manual backups are never pruned.
pub async fn prune(keep: u32) -> laravel::Result<()> {
    let old = list()
        .await?
        .into_iter()
        .filter(|backup| backup.name.starts_with(AUTO_PREFIX) && !backup.legacy)
        .skip(keep as usize);
    let disk = disk()?;
    for backup in old {
        disk.delete(&backup.path).await?;
    }

    Ok(())
}

/// The scheduler calls this every minute; it backs up only in the minute that
/// `auto-backup-setting` names, read in `BACKUP_TIMEZONE`.
pub async fn run_auto_backup() -> laravel::Result<()> {
    if laravel::config().app.env.is_local() {
        return Ok(());
    }
    let settings = settings::get().await?;
    let local = laravel::now().in_tz(&config().timezone)?;
    if !settings.is_due(&local) {
        return Ok(());
    }

    let backup = create(AUTO_PREFIX).await?;
    tracing::info!(backup = %backup.name, size = ?backup.size, "Auto backup created");
    prune(settings.max_backups).await
}

/// `VACUUM INTO` writes a consistent copy while the app keeps running. It can't run inside a
/// transaction, so it takes a connection of its own from the pool.
async fn vacuum_into(target: &Path) -> laravel::Result<()> {
    let mut connection = db::default_connection_for::<Sqlite>()?.acquire().await?;
    sqlx::query("VACUUM INTO ?")
        .bind(target.to_string_lossy().into_owned())
        .execute(&mut *connection)
        .await?;

    Ok(())
}

fn gzip(source: &Path, target: &Path) -> std::io::Result<()> {
    let mut reader = BufReader::new(std::fs::File::open(source)?);
    let mut encoder = GzEncoder::new(BufWriter::new(std::fs::File::create(target)?), Compression::default());
    std::io::copy(&mut reader, &mut encoder)?;
    encoder
        .finish()?
        .into_inner()
        .map_err(std::io::IntoInnerError::into_error)?;

    Ok(())
}

/// Streams a local file in 64 KiB chunks, so uploads never hold a whole backup in memory.
fn file_chunks(path: PathBuf) -> impl Stream<Item = std::io::Result<Bytes>> + Send + 'static {
    try_stream! {
        let mut file = tokio::fs::File::open(path).await?;
        let mut buffer = vec![0; 64 * 1024];
        loop {
            let count = file.read(&mut buffer).await?;
            if count == 0 {
                break;
            }
            yield Bytes::copy_from_slice(&buffer[..count]);
        }
    }
}

/// The `Y-m-d-H-i-s` stamp in our and spatie's file names, which is UTC.
fn date_in_name(name: &str) -> Option<Timestamp> {
    let stamp = regex::Regex::new(r"\d{4}-\d{2}-\d{2}-\d{2}-\d{2}-\d{2}")
        .expect("a valid pattern")
        .find(name)?;
    let datetime = DateTime::strptime("%Y-%m-%d-%H-%M-%S", stamp.as_str()).ok()?;

    datetime.in_tz("UTC").ok().map(|zoned| zoned.timestamp())
}

/// soul's `formatSize`: `round($bytes, 2).' '.$unit`.
fn format_size(bytes: u64) -> String {
    let units = ["B", "KB", "MB", "GB"];
    #[allow(clippy::cast_precision_loss)]
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < units.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    let rounded = (size * 100.0).round() / 100.0;

    format!("{rounded} {}", units[unit])
}
