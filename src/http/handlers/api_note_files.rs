//! `GET /api/notes/{note}/files`.

use laravel::prelude::*;
use serde_json::json;

use crate::actions::files;
use crate::models::{File, Note};

/// Newest first, each with an hour-long presigned URL.
pub async fn index(note: Note) -> laravel::Result<Json<serde_json::Value>> {
    let note = note.untrashed()?;
    let rows = note
        .files()
        .filter(File::deleted_at.is_null())
        .order_by(File::created_at.desc())
        .get()
        .await?;

    let mut list = Vec::with_capacity(rows.len());
    for file in rows {
        list.push(files::details(file).await);
    }

    Ok(Json(
        json!({ "success": true, "data": { "count": list.len(), "files": list } }),
    ))
}
