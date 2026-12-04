//! `POST /api/notes/{noteId}/restore`.

use laravel::prelude::*;
use serde_json::json;

use crate::actions::notes::{self, NoteJson};
use crate::http::handlers::api_trashed_notes::find_with_trashed;

pub async fn store(Params(note_id): Params<String>) -> laravel::Result<Json<serde_json::Value>> {
    let mut note = find_with_trashed(&note_id).await?;
    if note.is_trashed() {
        note.restore().await?;
    }
    let note = notes::fresh(note.id).await?;

    Ok(Json(json!({ "success": true, "data": NoteJson::new(note).await })))
}
