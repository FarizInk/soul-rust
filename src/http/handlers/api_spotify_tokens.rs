//! `GET /api/spotify/token`: public, read by fariz.dev's "now playing" widget.

use laravel::prelude::*;
use serde_json::json;

use crate::actions::spotify::{self, TokenError};

pub async fn show() -> laravel::Result<Response> {
    let (status, code, error) = match spotify::access_token().await? {
        Ok(token) => return Ok(Json(json!({ "success": true, "data": token })).into_response()),
        Err(error @ TokenError::NoToken) => (StatusCode::NOT_FOUND, "NO_TOKEN", error),
        Err(error @ TokenError::RefreshFailed) => (StatusCode::INTERNAL_SERVER_ERROR, "REFRESH_FAILED", error),
    };
    let body = json!({ "success": false, "error": { "code": code, "message": error.to_string() } });

    Ok((status, Json(body)).into_response())
}
