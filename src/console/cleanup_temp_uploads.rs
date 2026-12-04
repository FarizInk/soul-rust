use laravel::console::{Console, command};

use crate::actions::temp_uploads;

/// Delete expired temp uploads (their S3 objects too) and expired share links.
#[command("temp-upload:cleanup")]
pub async fn cleanup_temp_uploads(console: &mut Console) -> laravel::Result<u8> {
    let stats = temp_uploads::cleanup_expired().await?;

    if stats.deleted_files_count > 0 || stats.deleted_shortlinks_count > 0 {
        tracing::info!(
            deleted_files_count = stats.deleted_files_count,
            deleted_shortlinks_count = stats.deleted_shortlinks_count,
            deleted_s3_keys_count = stats.deleted_s3_keys.len(),
            "Temp upload cleanup completed"
        );
    }
    if !stats.errors.is_empty() {
        tracing::error!(errors = ?stats.errors, "Temp upload cleanup errors");
        for error in &stats.errors {
            console.error(error);
        }
    }

    console.info(format!(
        "Deleted {} expired temp files and {} expired share links.",
        stats.deleted_files_count, stats.deleted_shortlinks_count
    ));
    Ok(u8::from(!stats.errors.is_empty()))
}
