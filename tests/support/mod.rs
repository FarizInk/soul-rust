//! Helpers shared by the note test files.

#![allow(dead_code)]

use laravel::db;
use laravel::str::Uuid;
use serde_json::json;

use app::models::User;
use app::support::sanctum::issue_token;

/// A `jobs` row as the database queue writes it for a queued summary. Tests run on the `sync`
/// connection, which never writes one.
pub async fn queued_summary(note_id: Uuid) -> laravel::Result<()> {
    let payload = json!({
        "version": 1,
        "id": "1",
        "job": "notes.summarize-link",
        "data": { "note_id": note_id, "url": "https://example.com" },
    });
    db::table("jobs")
        .insert(db::values! {
            queue: "summarize",
            payload: payload.to_string(),
            attempts: 0,
            available_at: laravel::now().timestamp(),
            created_at: laravel::now().timestamp(),
        })
        .await?;

    Ok(())
}

pub async fn token() -> laravel::Result<String> {
    let user = User::factory().create().await?;

    issue_token(&user, "api-token").await
}

pub fn url(path: &str) -> String {
    format!("{}{path}", laravel::config().app.url)
}

/// A `temp-file` metadata row with one uploaded file, as `/api/temp-upload/upload` (or soul)
/// leaves them. The S3 disk must be faked first.
pub async fn temp_file(
    name: &str,
    expires_at: laravel::time::Timestamp,
) -> laravel::Result<(app::models::Metadata, app::models::File)> {
    use app::actions::temp_uploads;
    use app::models::{File, Metadata};
    use laravel::model::create;

    let metadata = create!(Metadata {
        name: "temp-file",
        data: json!({
            "expires_at": temp_uploads::php_json_time(expires_at),
            "file_count": 1,
            "files": [],
        }),
    })
    .await?;
    let key = format!("temp/2026/12/04/{name}");
    laravel::storage::disk("s3")?.put(&key, "bytes").await?;
    let file = create!(File {
        original_name: name,
        filename: name,
        mime_type: "text/plain",
        size: 5,
        s3_key: key,
        s3_location: "bucket",
        s3_bucket: "bucket",
        s3_region: "us-east-1",
        related_type: "metadata",
        related_id: metadata.id,
        upload_source: "temp-upload",
    })
    .await?;

    Ok((metadata, file))
}

/// A `temp-shortlink` metadata row sharing `file_ids`.
pub async fn temp_shortlink(
    code: &str,
    file_ids: &[Uuid],
    expires_at: laravel::time::Timestamp,
) -> laravel::Result<app::models::Metadata> {
    use app::actions::temp_uploads;
    use app::models::Metadata;
    use laravel::model::create;

    create!(Metadata {
        name: "temp-shortlink",
        data: json!({
            "shortlink_code": code,
            "file_ids": file_ids,
            "expires_at": temp_uploads::php_json_time(expires_at),
            "created_at": temp_uploads::php_json_time(laravel::now().timestamp()),
        }),
    })
    .await
}
