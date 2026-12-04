//! `POST /api/notes/{note}/regenerate-summarize`: queues a new summary and answers at once;
//! clients poll `GET /api/notes/{note}` for `summarize_status` (spec §4.13, decision D11).

use laravel::prelude::*;
use serde_json::json;

use crate::actions::notes;
use crate::models::Note;

pub async fn store(note: Note) -> laravel::Result<Response> {
    let note = note.untrashed()?;
    if note.link.as_deref().is_none_or(str::is_empty) {
        let body = json!({
            "success": false,
            "error": { "code": "NO_LINK", "message": "This note has no link to summarize." },
        });
        return Ok((StatusCode::BAD_REQUEST, Json(body)).into_response());
    }

    let id = note.id;
    notes::regenerate_summary(note).await?;

    let body = json!({ "success": true, "data": { "id": id, "summarize_status": "pending" } });
    Ok((StatusCode::ACCEPTED, Json(body)).into_response())
}
