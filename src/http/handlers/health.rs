use laravel::prelude::*;
use serde_json::json;

/// soul's `/api/health`, kept next to the framework's `/up` because fariz.dev and
/// uptime checks call it.
pub async fn show() -> Json<serde_json::Value> {
    Json(json!({
        "status": "ok",
        "service": "api",
        "timestamp": laravel::now().format("%Y-%m-%dT%H:%M:%S+00:00").to_string(),
        "version": "1.0.0",
    }))
}
