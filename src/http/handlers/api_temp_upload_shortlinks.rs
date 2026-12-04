//! `/api/temp-upload/shortlink`: public share links for temp uploads (inventory §6).

use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

use crate::actions::temp_uploads::{self, UPLOAD_SOURCE};
use crate::models::File;

#[laravel::input]
#[validate(anyone)]
pub struct StoreShortlink {
    /// Only temp uploads may be shared (decision D4): soul accepted any file id, private note
    /// attachments included.
    #[validate(
        required,
        min_items(1),
        bail,
        max_items(50),
        each(exists(File::id, filter = File::upload_source.eq(UPLOAD_SOURCE)))
    )]
    pub file_ids: Vec<Uuid>,
}

pub async fn store(Valid(input): Valid<StoreShortlink>) -> Response {
    let Ok(link) = temp_uploads::create_shortlink(input.file_ids).await else {
        return failure(
            StatusCode::INTERNAL_SERVER_ERROR,
            "CREATE_FAILED",
            "Failed to create shortlink",
        );
    };

    let code = link.data["shortlink_code"].as_str().unwrap_or_default();
    let body = json!({
        "success": true,
        "data": {
            "id": link.id,
            "shortlink_code": code,
            "shortlink_url": temp_uploads::shortlink_url(code),
            "file_ids": link.data["file_ids"],
            "expires_at": link.data["expires_at"],
        },
    });
    (StatusCode::CREATED, Json(body)).into_response()
}

pub async fn show(Params(code): Params<String>) -> Response {
    match temp_uploads::find_shortlink(&code).await {
        Ok(Some(shared)) => Json(json!({ "success": true, "data": shared })).into_response(),
        Ok(None) => failure(StatusCode::NOT_FOUND, "NOT_FOUND", "Shortlink not found or expired"),
        Err(error) => {
            tracing::error!(%error, code, "Failed to fetch temp shortlink");
            failure(
                StatusCode::INTERNAL_SERVER_ERROR,
                "FETCH_FAILED",
                "Failed to fetch files",
            )
        }
    }
}

fn failure(status: StatusCode, code: &str, message: &str) -> Response {
    let body = json!({ "success": false, "error": { "code": code, "message": message } });
    (status, Json(body)).into_response()
}
