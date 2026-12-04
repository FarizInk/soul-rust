//! `GET /api/notes/deleted` and `DELETE /api/notes/{noteId}/permanent`.

use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

use crate::actions::notes::{self, NoteJson};
use crate::models::Note;
use crate::support::listing::{Pagination, per_page};

#[laravel::query]
pub struct TrashFilters {
    pub search: Option<String>,
    pub tag: Option<String>,
    pub limit: Option<String>,
}

/// Most recently deleted first, with their tags.
pub async fn index(Query(filters): Query<TrashFilters>) -> laravel::Result<Json<serde_json::Value>> {
    let query = Note::only_trashed().with(Note::tags);
    let query = notes::search(query, filters.search.as_deref(), &["name", "link", "description"]);
    let query = notes::with_tag(query, filters.tag.as_deref())
        .order_by(Note::deleted_at.desc())
        .order_by(Note::id.desc());

    let page = query.paginate(per_page(filters.limit.as_deref())).await?;
    let pagination = Pagination::from(&page);

    Ok(Json(json!({
        "success": true,
        "data": {
            "notes": NoteJson::all(page.into_items()).await,
            "pagination": pagination,
        },
    })))
}

/// Deleted or not, the note goes for good, with its files and tag links.
pub async fn destroy(Params(note_id): Params<String>) -> laravel::Result<Json<serde_json::Value>> {
    let note = find_with_trashed(&note_id).await?;
    let deleted_files_count = notes::delete_permanently(note).await?;

    Ok(Json(json!({
        "success": true,
        "data": {
            "id": note_id,
            "deleted": true,
            "permanent": true,
            "message": "Note permanently deleted",
            "deleted_files_count": deleted_files_count,
        },
    })))
}

pub async fn find_with_trashed(note_id: &str) -> laravel::Result<Note> {
    let Ok(id) = note_id.parse::<Uuid>() else {
        return Err(laravel::abort(404));
    };

    Note::with_trashed()
        .filter(Note::id.eq(id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))
}
