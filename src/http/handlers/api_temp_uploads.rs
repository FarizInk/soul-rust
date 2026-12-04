//! `POST /api/temp-upload/upload`: anyone may upload up to ten files of 100 MB for 24 hours
//! (inventory §6). The route is rate limited per IP (decision D7).

use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::temp_uploads;

#[laravel::input]
#[validate(anyone)]
pub struct UploadTempFiles {
    #[validate(required, max_items(10), max_kilobytes(102400))]
    pub files: Vec<UploadedFile>,
}

pub async fn store(Valid(input): Valid<UploadTempFiles>) -> Response {
    match temp_uploads::upload(&input.files).await {
        Ok((metadata, uploaded)) => {
            let body = json!({
                "success": true,
                "data": {
                    "id": metadata.id,
                    "name": metadata.name,
                    "data": metadata.data,
                    "files": crate::actions::files::json_all(uploaded).await,
                },
            });
            (StatusCode::CREATED, Json(body)).into_response()
        }
        Err(error) => {
            tracing::error!(%error, "Temp upload failed");
            let body = json!({
                "success": false,
                "error": { "code": "UPLOAD_FAILED", "message": format!("Failed to upload files: {error}") },
            });
            (StatusCode::INTERNAL_SERVER_ERROR, Json(body)).into_response()
        }
    }
}
