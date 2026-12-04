//! The notebook (Inertia `notes/index`, `notes/create`, `notes/edit`; inventory §2).

use laravel::inertia::{self, Page, props};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::actions::notes::summarize;
use crate::actions::notes::{self, NoteData, NoteJson, Pagination, StoreNoteForm, UpdateNoteForm};
use crate::models::{Note, Tag};

const PER_PAGE: u64 = 30;

#[laravel::query]
pub struct NotebookFilters {
    pub search: Option<String>,
    pub is_public: Option<String>,
    pub is_favorite: Option<String>,
    pub tag: Option<String>,
    pub sort_by: Option<String>,
    pub sort_order: Option<String>,
}

/// The tag picker's options.
#[derive(Serialize)]
struct TagOption {
    id: laravel::str::Uuid,
    tag: String,
    name: Option<String>,
    color: Option<String>,
}

impl From<Tag> for TagOption {
    fn from(tag: Tag) -> Self {
        Self {
            id: tag.id,
            tag: tag.tag,
            name: tag.name,
            color: tag.color,
        }
    }
}

pub async fn index(Query(filters): Query<NotebookFilters>) -> laravel::Result<Page> {
    notebook(filters, None).await
}

pub async fn show(note: Note, Query(filters): Query<NotebookFilters>) -> laravel::Result<Page> {
    let note = notes::fresh(note.untrashed()?.id).await?;

    notebook(filters, Some(note)).await
}

/// soul's `ListNotes`: 30 a page, searched by name or description, pinned first.
async fn notebook(filters: NotebookFilters, note: Option<Note>) -> laravel::Result<Page> {
    let (sort_by, sort_order) = match filters.sort_by.as_deref().unwrap_or("created_at") {
        sort @ ("created_at" | "updated_at" | "name") if filters.sort_order.as_deref() == Some("asc") => (sort, "asc"),
        sort @ ("created_at" | "updated_at" | "name") => (sort, "desc"),
        _ => ("created_at", "desc"),
    };

    let mut query = Note::active().with(Note::tags);
    query = notes::search(
        query,
        filters.search.as_deref().filter(|search| !search.is_empty()),
        &["name", "description"],
    );
    if let Some(is_public) = &filters.is_public {
        query = query.filter(Note::is_public.eq(is_public == "true"));
    }
    if let Some(is_favorite) = &filters.is_favorite {
        query = query.filter(Note::is_favorite.eq(is_favorite == "true"));
    }
    query = notes::with_tag(query, filters.tag.as_deref().filter(|tag| !tag.is_empty()));
    let page: Paginator<Note> = notes::sorted(query, sort_by, sort_order == "asc")
        .paginate(PER_PAGE)
        .await?
        .with_query_string();
    let pagination = Pagination::from(&page);

    let summarize_status = match &note {
        Some(note) => summarize::status(note).await?,
        None => None,
    };
    let note = match note {
        Some(note) => Some(NoteJson::new(note).await),
        None => None,
    };

    Ok(inertia::render(
        "notes/index",
        props! {
            notes => NoteJson::all(page.into_items()).await,
            pagination => pagination,
            filters => json!({
                "search": filters.search.unwrap_or_default(),
                "is_public": filters.is_public,
                "is_favorite": filters.is_favorite,
                "tag": filters.tag,
                "sort_by": sort_by,
                "sort_order": sort_order,
            }),
            allTags => tag_options(true).await?,
            note => note,
            summarize_status => summarize_status,
        },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render(
        "notes/create",
        props! { allTags => tag_options(false).await? },
    ))
}

pub async fn store(Valid(form): Valid<StoreNoteForm>) -> laravel::Result<Redirect> {
    let note = notes::create(NoteData::from(form), notes::Attachments::default()).await?;

    Ok(redirect!(show, note = note.id.to_string()).with("success", "Note created."))
}

pub async fn edit(note: Note) -> laravel::Result<Page> {
    let note = notes::fresh(note.untrashed()?.id).await?;

    Ok(inertia::render(
        "notes/edit",
        props! {
            note => NoteJson::new(note).await,
            allTags => tag_options(false).await?,
        },
    ))
}

pub async fn update(note: Note, Valid(form): Valid<UpdateNoteForm>) -> laravel::Result<Redirect> {
    let note = notes::update(note.untrashed()?, NoteData::from(form), notes::Attachments::default()).await?;

    Ok(redirect!(show, note = note.id.to_string()).with("success", "Note saved."))
}

pub async fn destroy(note: Note) -> laravel::Result<Redirect> {
    note.untrashed()?.soft_delete().await?;

    Ok(redirect!(index).with("success", "Note deleted successfully."))
}

async fn tag_options(by_name: bool) -> laravel::Result<Vec<TagOption>> {
    let mut query = Tag::active();
    if by_name {
        query = query.order_by(Tag::name);
    }

    Ok(query.get().await?.into_iter().map(TagOption::from).collect())
}
