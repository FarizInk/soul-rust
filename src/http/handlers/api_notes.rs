//! `/api/notes`: listing and reading are open to guests (public notes only); writes need a
//! token or API key (inventory §2).

use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::actions::notes::summarize::{self, SummarizeStatus};
use crate::actions::notes::{self, NoteJson, StoreNote, UpdateNote};
use crate::auth::optional_user;
use crate::models::Note;
use crate::support::listing::{Pagination, per_page, php_boolean};

#[laravel::query]
pub struct NoteFilters {
    pub search: Option<String>,
    pub is_public: Option<String>,
    pub is_favorite: Option<String>,
    pub is_pinned: Option<String>,
    pub tag: Option<String>,
    pub include_tags: Option<String>,
    pub exclude_tags: Option<String>,
    pub sort_by: Option<String>,
    pub sort_order: Option<String>,
    pub limit: Option<String>,
}

/// An invalid token reads as a guest rather than failing, like soul's `OptionalAuth`.
pub async fn index(Query(filters): Query<NoteFilters>, request: Request) -> laravel::Result<Json<serde_json::Value>> {
    let authenticated = optional_user(&request).await.is_some();

    let mut query = Note::active().with((Note::tags, Note::files));
    if !authenticated {
        query = query.filter(Note::is_public.eq(true));
    }
    query = notes::search(query, filters.search.as_deref(), &["name", "link", "description"]);
    if authenticated && let Some(is_public) = &filters.is_public {
        query = query.filter(Note::is_public.eq(php_boolean(is_public)));
    }
    if let Some(is_favorite) = &filters.is_favorite {
        query = query.filter(Note::is_favorite.eq(php_boolean(is_favorite)));
    }
    if let Some(is_pinned) = &filters.is_pinned {
        query = query.filter(Note::is_pinned.eq(php_boolean(is_pinned)));
    }
    query = notes::with_tag(query, filters.tag.as_deref());
    if authenticated {
        if let Some(include) = &filters.include_tags {
            query = query.has_where(Note::tags, crate::models::Tag::id.is_in(notes::tag_ids(include)));
        }
        if let Some(exclude) = &filters.exclude_tags {
            query = query.doesnt_have_where(Note::tags, crate::models::Tag::id.is_in(notes::tag_ids(exclude)));
        }
    }
    let ascending = filters
        .sort_order
        .as_deref()
        .is_some_and(|order| order.eq_ignore_ascii_case("asc"));
    let query = notes::sorted(query, filters.sort_by.as_deref().unwrap_or("created_at"), ascending);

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

pub async fn store(Valid(input): Valid<StoreNote>) -> laravel::Result<(StatusCode, Json<serde_json::Value>)> {
    let (data, attachments) = input.into_parts();
    let note = notes::create(data, attachments).await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "success": true, "data": NoteJson::new(note).await })),
    ))
}

#[derive(Serialize)]
struct NoteWithStatus {
    #[serde(flatten)]
    note: NoteJson,
    summarize_status: Option<SummarizeStatus>,
    summarize_error: Option<String>,
}

pub async fn show(note: Note, request: Request) -> laravel::Result<Response> {
    let note = note.untrashed()?;
    if !note.is_public && optional_user(&request).await.is_none() {
        let body = json!({
            "success": false,
            "error": {
                "code": "FORBIDDEN",
                "message": "This note is not public. Admin access required.",
            },
        });
        return Ok((StatusCode::FORBIDDEN, Json(body)).into_response());
    }

    let note = notes::fresh(note.id).await?;
    let summarize_status = summarize::status(&note).await?;
    let summarize_error = summarize::error(&note, summarize_status).await?;
    let data = NoteWithStatus {
        note: NoteJson::new(note).await,
        summarize_status,
        summarize_error,
    };

    Ok(Json(json!({ "success": true, "data": data })).into_response())
}

pub async fn update(note: Note, Valid(input): Valid<UpdateNote>) -> laravel::Result<Json<serde_json::Value>> {
    let (data, attachments) = input.into_parts();
    let note = notes::update(note.untrashed()?, data, attachments).await?;

    Ok(Json(json!({ "success": true, "data": NoteJson::new(note).await })))
}

/// A soft delete only (decision D10): files and tags stay so the note can be restored.
pub async fn destroy(note: Note) -> laravel::Result<Json<serde_json::Value>> {
    let mut note = note.untrashed()?;
    note.soft_delete().await?;

    Ok(Json(json!({
        "success": true,
        "data": {
            "id": note.id,
            "deleted": true,
            "message": "Note deleted successfully.",
            "deleted_files_count": 0,
        },
    })))
}
