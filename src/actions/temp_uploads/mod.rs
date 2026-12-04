//! Temp uploads and their public share links (spec §4.8, inventory §6), soul's
//! `App\Actions\TempUpload\*`. Both live in `metadata` rows: `temp-file` per upload, with its files
//! pointing back at it, and `temp-shortlink` per share link. Everything expires after 24 hours.

mod cleanup;

pub use cleanup::{CleanupStats, cleanup_expired};

use laravel::http::UploadedFile;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::{Value, json};

use crate::actions::files::{self, FileJson};
use crate::models::{File, Metadata};
use crate::rules::parse_php_date;

pub const TEMP_FILE: &str = "temp-file";
pub const SHORTLINK: &str = "temp-shortlink";
pub const UPLOAD_SOURCE: &str = "temp-upload";

/// The files a share link hands out.
#[derive(Debug, Serialize)]
pub struct SharedFiles {
    pub shortlink_code: String,
    pub expires_at: Value,
    pub files: Vec<FileJson>,
}

/// How Carbon serializes into soul's JSON columns (`2026-12-05T10:00:00.000000Z`). Rows written
/// here stay readable by soul if Fariz ever rolls back.
pub fn php_json_time(at: Timestamp) -> String {
    at.strftime("%Y-%m-%dT%H:%M:%S.%6fZ").to_string()
}

/// soul's `UploadFile`: the metadata row first, then each file to S3. A file that fails to upload
/// is logged and left out, as in soul.
pub async fn upload(uploads: &[UploadedFile]) -> laravel::Result<(Metadata, Vec<File>)> {
    let now = laravel::now().timestamp();
    let mut metadata = create!(Metadata {
        name: TEMP_FILE,
        data: json!({ "expires_at": php_json_time(now + 24.hours()), "file_count": uploads.len() }),
    })
    .await?;

    let mut uploaded = Vec::with_capacity(uploads.len());
    for upload in uploads {
        match upload_one(upload, metadata.id).await {
            Ok(file) => uploaded.push(file),
            Err(error) => tracing::error!(metadata_id = %metadata.id, %error, "Failed to upload temp file"),
        }
    }

    let mut data = metadata.data.clone();
    data["files"] = uploaded
        .iter()
        .map(|file| {
            json!({
                "id": file.id,
                "original_name": file.original_name,
                "filename": file.filename,
                "mime_type": file.mime_type,
                "size": file.size,
            })
        })
        .collect();
    data["uploaded_at"] = json!(iso8601(laravel::now().timestamp()));
    update!(metadata { data: data }).await?;

    Ok((metadata, uploaded))
}

/// `temp/Y/m/d/{slug}-{unix time}-{6 random}.{ext}`.
async fn upload_one(upload: &UploadedFile, metadata_id: Uuid) -> laravel::Result<File> {
    let now = laravel::now();
    let filename = format!(
        "{}-{}-{}.{}",
        files::slugged_stem(upload),
        now.timestamp().as_second(),
        laravel::str::random(6),
        upload.client_extension().unwrap_or_default()
    );
    let directory = format!("temp/{}", now.format("%Y/%m/%d"));

    files::store(
        upload,
        &directory,
        filename,
        "metadata",
        metadata_id,
        UPLOAD_SOURCE,
        None,
    )
    .await
}

/// soul's `CreateShortlink`. The ids were checked to be temp uploads (decision D4).
pub async fn create_shortlink(file_ids: Vec<Uuid>) -> laravel::Result<Metadata> {
    let code = unique_code().await?;
    let now = laravel::now().timestamp();

    create!(Metadata {
        name: SHORTLINK,
        data: json!({
            "shortlink_code": code,
            "file_ids": file_ids,
            "expires_at": php_json_time(now + 24.hours()),
            "created_at": php_json_time(now),
        }),
    })
    .await
}

async fn unique_code() -> laravel::Result<String> {
    loop {
        let code = laravel::str::random(8).to_lowercase();
        if find_shortlink_row(&code).await?.is_none() {
            return Ok(code);
        }
    }
}

pub fn shortlink_url(code: &str) -> String {
    laravel::url::to(&format!("/files/{code}"))
}

/// soul's `GetShortlink`, except that an expired link is gone right away (decision D5) and only
/// temp uploads are handed out, even for a link written before D4. Files keep the link's order.
pub async fn find_shortlink(code: &str) -> laravel::Result<Option<SharedFiles>> {
    let Some(link) = find_shortlink_row(code).await? else {
        return Ok(None);
    };
    if is_expired(&link, laravel::now().timestamp()) {
        return Ok(None);
    }

    let ids: Vec<Uuid> = link.data["file_ids"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|id| id.as_str()?.parse().ok())
        .collect();
    let mut shared = File::query()
        .filter(File::id.is_in(ids.clone()) & File::upload_source.eq(UPLOAD_SOURCE))
        .get()
        .await?;
    shared.sort_by_key(|file| ids.iter().position(|id| *id == file.id));

    Ok(Some(SharedFiles {
        shortlink_code: code.to_owned(),
        expires_at: link.data.get("expires_at").cloned().unwrap_or(Value::Null),
        files: files::json_all(shared).await,
    }))
}

async fn find_shortlink_row(code: &str) -> laravel::Result<Option<Metadata>> {
    Metadata::query()
        .filter(Metadata::name.eq(SHORTLINK) & Metadata::data.path("shortlink_code").eq(code))
        .first()
        .await
}

/// `expires_at` read as a time, whatever format soul or this app wrote it in (decision D6).
/// A row without one never expires, like soul's `whereNotNull`.
fn is_expired(metadata: &Metadata, now: Timestamp) -> bool {
    metadata
        .data
        .get("expires_at")
        .and_then(Value::as_str)
        .and_then(parse_php_date)
        .is_some_and(|expires_at| expires_at < now)
}

/// The admin page's latest 20 uploads.
pub async fn recent_uploads() -> laravel::Result<Vec<Value>> {
    let uploads = latest(TEMP_FILE).await?;

    Ok(uploads
        .into_iter()
        .map(|upload| {
            json!({
                "id": upload.id,
                "created_at": iso8601(upload.created_at),
                "expires_at": upload.data.get("expires_at").cloned().unwrap_or(Value::Null),
                "data": upload.data,
            })
        })
        .collect())
}

/// The admin page's latest 20 share links.
pub async fn recent_shortlinks() -> laravel::Result<Vec<Value>> {
    let links = latest(SHORTLINK).await?;

    Ok(links
        .into_iter()
        .map(|link| {
            let code = link.data["shortlink_code"].as_str().filter(|code| !code.is_empty());
            json!({
                "id": link.id,
                "shortlink_code": code,
                "file_ids": link.data.get("file_ids").cloned().unwrap_or_else(|| json!([])),
                "shortlink_url": code.map(shortlink_url),
                "created_at": iso8601(link.created_at),
                "expires_at": link.data.get("expires_at").cloned().unwrap_or(Value::Null),
            })
        })
        .collect())
}

async fn latest(name: &str) -> laravel::Result<Vec<Metadata>> {
    Metadata::query()
        .filter(Metadata::name.eq(name))
        .order_by(Metadata::created_at.desc())
        .order_by(Metadata::id.desc())
        .limit(20)
        .get()
        .await
}

/// Carbon's `toIso8601String()` in UTC.
fn iso8601(at: Timestamp) -> String {
    at.strftime("%Y-%m-%dT%H:%M:%S+00:00").to_string()
}
