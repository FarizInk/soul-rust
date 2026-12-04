//! `temp-upload:cleanup`, soul's hourly `CleanupExpired` (inventory §6, decision D6).

use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

use app::actions::temp_uploads;
use app::models::{File, Metadata};

mod support;

use support::{temp_file, temp_shortlink};

#[laravel::test]
async fn expired_uploads_lose_their_files_objects_and_rows(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("s3")?;
    let now = laravel::now().timestamp();
    let (expired, old_file) = temp_file("old.txt", now - 1.minutes()).await?;
    let (fresh, new_file) = temp_file("new.txt", now + 1.hour()).await?;
    let gone = temp_shortlink("gone1234", &[old_file.id], now - 1.minutes()).await?;
    let live = temp_shortlink("live1234", &[new_file.id], now + 1.hour()).await?;

    app.command("temp-upload:cleanup")
        .await
        .assert_successful()
        .assert_error_output_contains("Deleted 1 expired temp files and 1 expired share links.");

    disk.assert_missing(&old_file.s3_key).await;
    disk.assert_exists(&new_file.s3_key).await;
    assert!(File::find(old_file.id).await?.is_none());
    assert!(Metadata::find(expired.id).await?.is_none());
    assert!(Metadata::find(gone.id).await?.is_none());
    assert!(File::find(new_file.id).await?.is_some());
    assert!(Metadata::find(fresh.id).await?.is_some());
    assert!(Metadata::find(live.id).await?.is_some());
    Ok(())
}

/// soul compared `"…T10:00:00.000000Z" < "… 11:00:00"` as strings, so a row expiring earlier the
/// same day lived until the date changed.
#[laravel::test]
async fn expiry_is_compared_as_a_time_not_a_string(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    app.travel_to("2026-12-05T11:00:00Z".parse::<Timestamp>().unwrap());
    let soul_row = create!(Metadata {
        name: "temp-file",
        data: json!({ "expires_at": "2026-12-05T10:00:00.000000Z", "file_count": 0, "files": [] }),
    })
    .await?;
    let tomorrow = create!(Metadata {
        name: "temp-shortlink",
        data: json!({ "shortlink_code": "tomorrow", "file_ids": [], "expires_at": "2026-12-06T09:00:00.000000Z" }),
    })
    .await?;

    let stats = temp_uploads::cleanup_expired().await?;

    assert_eq!(stats.deleted_files_count, 0);
    assert!(stats.errors.is_empty());
    assert!(Metadata::find(soul_row.id).await?.is_none());
    assert!(Metadata::find(tomorrow.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn rows_without_an_expiry_and_other_metadata_are_kept(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let no_expiry = create!(Metadata {
        name: "temp-file",
        data: json!({ "file_count": 0 })
    })
    .await?;
    let summary = create!(Metadata {
        name: "finance_summary",
        data: json!({ "expires_at": "2000-01-01T00:00:00.000000Z" }),
    })
    .await?;

    app.command("temp-upload:cleanup")
        .await
        .assert_successful()
        .assert_error_output_contains("Deleted 0 expired temp files and 0 expired share links.");

    let stats = temp_uploads::cleanup_expired().await?;
    assert_eq!((stats.deleted_files_count, stats.deleted_shortlinks_count), (0, 0));
    assert!(Metadata::find(no_expiry.id).await?.is_some());
    assert!(Metadata::find(summary.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn the_cleanup_reports_what_it_deleted(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let (_, file) = temp_file("old.txt", laravel::now().timestamp() - 1.hour()).await?;

    let stats = temp_uploads::cleanup_expired().await?;

    assert_eq!(stats.deleted_files_count, 1);
    assert_eq!(stats.deleted_shortlinks_count, 0);
    assert_eq!(stats.deleted_s3_keys, vec![file.s3_key]);
    assert!(stats.errors.is_empty());
    Ok(())
}
