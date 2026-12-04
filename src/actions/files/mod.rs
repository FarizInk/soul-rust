//! S3 attachments (spec §4.7, inventory §5): uploads, deletes and presigned URLs.

use laravel::config::filesystems::DiskConfig;
use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::Value;

use crate::models::File;

const DISK: &str = "s3";

/// A file as notes return it: every visible column plus a presigned URL.
#[derive(Debug, Serialize)]
pub struct FileJson {
    #[serde(flatten)]
    pub file: File,
    pub presigned_url: Option<String>,
}

/// The shape `/api/files*` and `/api/notes/{note}/files` answer with.
#[derive(Debug, Serialize)]
pub struct FileDetails {
    pub id: Uuid,
    pub original_name: String,
    pub filename: String,
    pub mime_type: String,
    pub size: i64,
    pub presigned_url: Option<String>,
    pub upload_source: String,
    pub metadata: Option<Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub async fn json(file: File) -> FileJson {
    let presigned_url = presigned_url(&file.s3_key).await;

    FileJson { file, presigned_url }
}

pub async fn json_all(files: Vec<File>) -> Vec<FileJson> {
    let mut json_files = Vec::with_capacity(files.len());
    for file in files {
        json_files.push(json(file).await);
    }

    json_files
}

pub async fn details(file: File) -> FileDetails {
    FileDetails {
        presigned_url: presigned_url(&file.s3_key).await,
        id: file.id,
        original_name: file.original_name,
        filename: file.filename,
        mime_type: file.mime_type,
        size: file.size,
        upload_source: file.upload_source,
        metadata: file.metadata,
        created_at: file.created_at,
        updated_at: file.updated_at,
    }
}

/// soul's `FileHelper::generatePresignedUrl`: an hour long, `null` when signing fails.
pub async fn presigned_url(key: &str) -> Option<String> {
    let url = match storage::disk(DISK) {
        Ok(disk) => disk.temporary_url(key, 3600.seconds()).await,
        Err(error) => Err(error),
    };

    url.inspect_err(|error| tracing::error!(s3_key = %key, %error, "Failed to generate presigned URL"))
        .ok()
}

/// Store an upload under `{related_type}/Y/m/d/{slug}-{unix time}.{ext}` and record it.
pub async fn upload(
    upload: &UploadedFile,
    related_type: &str,
    related_id: Uuid,
    metadata: Option<Value>,
) -> laravel::Result<File> {
    let now = laravel::now();
    let filename = format!(
        "{}-{}.{}",
        slugged_stem(upload),
        now.timestamp().as_second(),
        upload.client_extension().unwrap_or_default()
    );
    let directory = format!("{related_type}/{}", now.format("%Y/%m/%d"));

    store(upload, &directory, filename, related_type, related_id, "api", metadata).await
}

/// Copy an upload to `directory/filename` on S3 and record it.
///
/// The filesystem API doesn't hand back the object's ETag, so the row keeps soul's fallback:
/// an empty ETag and the bucket as the location.
pub async fn store(
    upload: &UploadedFile,
    directory: &str,
    filename: String,
    related_type: &str,
    related_id: Uuid,
    upload_source: &str,
    metadata: Option<Value>,
) -> laravel::Result<File> {
    let key = upload.store_as(directory, &filename).disk(DISK).await?;
    let (bucket, region) = bucket_and_region();

    create!(File {
        original_name: upload.client_name(),
        filename: filename,
        mime_type: mime_type(upload),
        size: i64::try_from(upload.size()).unwrap_or(i64::MAX),
        s3_key: key,
        s3_location: bucket.clone(),
        s3_bucket: bucket,
        s3_region: region,
        s3_etag: Some(String::new()),
        related_type: related_type,
        related_id: related_id,
        upload_source: upload_source,
        metadata: metadata,
    })
    .await
}

/// PHP's `Str::slug(pathinfo($originalName, PATHINFO_FILENAME))`.
pub fn slugged_stem(upload: &UploadedFile) -> String {
    std::path::Path::new(upload.client_name())
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default()
        .ascii()
        .slug()
        .to_string()
}

/// Remove an object from S3.
pub async fn delete_object(key: &str) -> laravel::Result<()> {
    storage::disk(DISK)?.delete(key).await
}

/// Remove the object from S3, then the row.
pub async fn delete(file: File) -> laravel::Result<()> {
    delete_object(&file.s3_key).await?;

    file.delete().await
}

/// Like PHP's `getMimeType()`: sniffed from the bytes, falling back to what the browser sent.
fn mime_type(upload: &UploadedFile) -> String {
    upload
        .content_type()
        .or_else(|| upload.client_content_type())
        .unwrap_or("application/octet-stream")
        .to_owned()
}

fn bucket_and_region() -> (String, String) {
    match laravel::config().filesystems.disks.get(DISK) {
        Some(DiskConfig::S3(disk)) => (disk.bucket.clone(), disk.region.clone()),
        _ => (String::new(), String::new()),
    }
}
