//! soul's `CleanupExpired`, run hourly by `temp-upload:cleanup`.

use serde::Serialize;

use super::{SHORTLINK, TEMP_FILE, is_expired};
use crate::actions::files;
use crate::models::{File, Metadata};

#[derive(Debug, Default, Serialize)]
pub struct CleanupStats {
    pub deleted_files_count: usize,
    pub deleted_shortlinks_count: usize,
    pub deleted_s3_keys: Vec<String>,
    pub errors: Vec<String>,
}

/// Delete expired uploads (objects, file rows, then the metadata row) and expired share links.
pub async fn cleanup_expired() -> laravel::Result<CleanupStats> {
    let mut stats = CleanupStats::default();

    for upload in expired(TEMP_FILE).await? {
        let id = upload.id;
        if let Err(error) = remove_upload(upload, &mut stats).await {
            tracing::error!(metadata_id = %id, %error, "Failed to cleanup expired temp file");
            stats.errors.push(format!("Failed to cleanup temp file {id}: {error}"));
        }
    }

    for link in expired(SHORTLINK).await? {
        let id = link.id;
        match link.delete().await {
            Ok(()) => stats.deleted_shortlinks_count += 1,
            Err(error) => {
                tracing::error!(metadata_id = %id, %error, "Failed to cleanup expired shortlink");
                stats.errors.push(format!("Failed to cleanup shortlink {id}: {error}"));
            }
        }
    }

    Ok(stats)
}

/// The rows are few (they're deleted a day after they're written), so expiry is checked in Rust,
/// where it is compared as a time rather than as text (decision D6).
async fn expired(name: &str) -> laravel::Result<Vec<Metadata>> {
    let now = laravel::now().timestamp();
    let rows = Metadata::query().filter(Metadata::name.eq(name)).get().await?;

    Ok(rows.into_iter().filter(|row| is_expired(row, now)).collect())
}

/// soul deleted a file's row even when deleting its object failed, orphaning the object. Here the
/// row (and the upload's metadata) stay, so the next run tries again.
async fn remove_upload(upload: Metadata, stats: &mut CleanupStats) -> laravel::Result<()> {
    let uploaded = File::query()
        .filter(File::related_type.eq("metadata") & File::related_id.eq(upload.id))
        .get()
        .await?;

    let mut kept = false;
    for file in uploaded {
        if !file.s3_key.is_empty() {
            if let Err(error) = files::delete_object(&file.s3_key).await {
                tracing::error!(s3_key = %file.s3_key, %error, "Failed to delete file from S3");
                stats
                    .errors
                    .push(format!("Failed to delete from S3: {} - {error}", file.s3_key));
                kept = true;
                continue;
            }
            stats.deleted_s3_keys.push(file.s3_key.clone());
        }
        file.delete().await?;
        stats.deleted_files_count += 1;
    }

    if !kept {
        upload.delete().await?;
    }

    Ok(())
}
