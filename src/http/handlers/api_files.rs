//! `/api/files`: generic S3 uploads (inventory §5). soul's versions always failed against a real
//! bucket (decision D3); these sign URLs through the storage API.

use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{Map, Value, json};

use crate::actions::files;
use crate::models::File;

#[laravel::input]
#[validate(anyone)]
pub struct UploadFiles {
    #[validate(required, max_items(10), max_kilobytes(10240))]
    pub files: Vec<UploadedFile>,
    #[validate(one_of("note", "event", "metadata"))]
    pub related_type: Option<String>,
    /// `files.related_id` is NOT NULL, so soul's "nullable" only ever failed at the insert.
    #[validate(required)]
    pub related_id: Uuid,
    pub metadata: Option<Map<String, Value>>,
}

pub async fn store(Valid(input): Valid<UploadFiles>) -> laravel::Result<Response> {
    let related_type = input.related_type.as_deref().unwrap_or("note");
    let metadata = input.metadata.map(Value::Object);

    let mut uploaded = Vec::with_capacity(input.files.len());
    for upload in &input.files {
        match files::upload(upload, related_type, input.related_id, metadata.clone()).await {
            Ok(file) => uploaded.push(files::details(file).await),
            Err(error) => {
                let body = json!({
                    "success": false,
                    "error": { "code": "UPLOAD_ERROR", "message": format!("Failed to upload file: {error}") },
                });
                return Ok((StatusCode::INTERNAL_SERVER_ERROR, Json(body)).into_response());
            }
        }
    }

    let body = json!({ "success": true, "data": { "count": uploaded.len(), "files": uploaded } });
    Ok((StatusCode::CREATED, Json(body)).into_response())
}

pub async fn show(file: File) -> Json<Value> {
    Json(json!({ "success": true, "data": files::details(file).await }))
}

pub async fn destroy(file: File) -> laravel::Result<Response> {
    let id = file.id;
    if let Err(error) = files::delete(file).await {
        let body = json!({
            "success": false,
            "error": { "code": "DELETE_ERROR", "message": format!("Failed to delete file: {error}") },
        });
        return Ok((StatusCode::INTERNAL_SERVER_ERROR, Json(body)).into_response());
    }

    Ok(Json(json!({ "success": true, "data": { "id": id, "deleted": true } })).into_response())
}
