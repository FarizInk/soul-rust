//! `PATCH /api/notes/{note}/toggle-pin`.

use laravel::prelude::*;
use serde_json::json;

use crate::actions::notes;
use crate::models::Note;

pub async fn update(note: Note) -> laravel::Result<Json<serde_json::Value>> {
    let note = notes::toggle_pin(note.untrashed()?).await?;

    Ok(Json(json!({ "success": true, "data": note })))
}
