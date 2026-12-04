//! soul's `App\Actions\Tag\*` and the validation of its two tag controllers (inventory §3).

use laravel::db::{self, Builder, col};
use laravel::model::Relation;
use laravel::str::Uuid;
use laravel::validation::Sometimes;
use serde::Serialize;

use crate::models::{Note, Tag};

/// `POST /api/tags`. `unique` counts soft-deleted tags too, so a deleted slug stays taken.
#[laravel::input]
#[validate(anyone)]
pub struct StoreTag {
    #[validate(required, max_length(50), unique(Tag::tag))]
    pub tag: String,
    #[validate(max_length(255))]
    pub name: Option<String>,
    #[validate(hex_color, max_length(7))]
    pub color: Option<String>,
}

/// `PUT|PATCH /api/tags/{tag}`: a null or missing field keeps its value.
#[laravel::input]
#[validate(anyone)]
pub struct UpdateTag {
    #[validate(max_length(50), unique(Tag::tag, ignore = route("tag")))]
    pub tag: Option<String>,
    #[validate(max_length(255))]
    pub name: Option<String>,
    #[validate(hex_color, max_length(7))]
    pub color: Option<String>,
}

/// The tag manager's create form, which needs every field.
#[laravel::input]
#[validate(anyone)]
pub struct StoreTagForm {
    #[validate(required, max_length(50), unique(Tag::tag))]
    pub tag: String,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(7), regex(r"\A#[0-9A-Fa-f]{6}\z"))]
    pub color: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateTagForm {
    #[validate(max_length(50), unique(Tag::tag, ignore = route("tag")))]
    pub tag: Sometimes<String>,
    #[validate(max_length(255))]
    pub name: Sometimes<String>,
    #[validate(max_length(7), regex(r"\A#[0-9A-Fa-f]{6}\z"))]
    pub color: Sometimes<String>,
}

/// A tag as soul's `belongsToMany` serialized it on a note or transaction, with its pivot row.
#[derive(Debug, Serialize)]
pub struct PivotedTag {
    #[serde(flatten)]
    pub tag: Tag,
    pub pivot: Pivot,
}

#[derive(Debug, Serialize)]
pub struct Pivot {
    pub related_id: Uuid,
    pub tag_id: Uuid,
}

impl PivotedTag {
    pub fn new(tag: Tag, related_id: Uuid) -> Self {
        let tag_id = tag.id;

        Self {
            tag,
            pivot: Pivot { related_id, tag_id },
        }
    }
}

/// A tag picker option (`Tag::select(['id', 'tag', 'name', 'color'])`).
#[derive(Debug, Serialize)]
pub struct TagOption {
    pub id: Uuid,
    pub tag: String,
    pub name: Option<String>,
    pub color: Option<String>,
}

/// The live tags offered by a tag picker, optionally ordered by name.
pub async fn options(by_name: bool) -> laravel::Result<Vec<TagOption>> {
    let mut query = Tag::active();
    if by_name {
        query = query.order_by(Tag::name);
    }

    Ok(query
        .get()
        .await?
        .into_iter()
        .map(|tag| TagOption {
            id: tag.id,
            tag: tag.tag,
            name: tag.name,
            color: tag.color,
        })
        .collect())
}

#[laravel::query]
pub struct TagFilters {
    pub search: Option<String>,
    pub order_by: Option<String>,
    pub order_direction: Option<String>,
    pub limit: Option<u64>,
}

/// soul's `GetTags`: live tags with `notes_count` (live notes only), searched by name or slug.
/// `order_by` falls back to `created_at desc`; only an exact `asc` sorts ascending.
pub fn query(filters: &TagFilters, default_order: &str) -> Builder<Tag> {
    let live_notes = || Tag::notes.count_where(Note::deleted_at.is_null());
    let mut query = Tag::active().with_count(Tag::notes.query(|notes| notes.filter(Note::deleted_at.is_null())));

    if let Some(search) = filters.search.as_deref().filter(|search| !search.is_empty()) {
        let pattern = format!("%{search}%");
        query = query.filter(Tag::name.like(pattern.clone()) | Tag::tag.like(pattern));
    }

    let ascending = filters.order_direction.as_deref() == Some("asc");
    let order_by = filters.order_by.as_deref().unwrap_or(default_order);
    match (order_by, ascending) {
        ("name", true) => query.order_by(Tag::name),
        ("name", false) => query.order_by(Tag::name.desc()),
        ("tag", true) => query.order_by(Tag::tag),
        ("tag", false) => query.order_by(Tag::tag.desc()),
        ("notes_count", true) => query.order_by(live_notes()),
        ("notes_count", false) => query.order_by(live_notes().desc()),
        ("created_at", true) => query.order_by(Tag::created_at),
        _ => query.order_by(Tag::created_at.desc()),
    }
}

pub async fn create(tag: String, name: Option<String>, color: Option<String>) -> laravel::Result<Tag> {
    Tag::create().tag(tag).name(name).color(color).await
}

pub async fn update(mut tag: Tag, input: UpdateTag) -> laravel::Result<Tag> {
    let mut update = tag.update();
    if let Some(slug) = input.tag {
        update = update.tag(slug);
    }
    if let Some(name) = input.name {
        update = update.name(Some(name));
    }
    if let Some(color) = input.color {
        update = update.color(Some(color));
    }
    update.await?;
    tag.refresh().await?;

    Ok(tag)
}

pub async fn update_from_form(mut tag: Tag, input: UpdateTagForm) -> laravel::Result<Tag> {
    let mut update = tag.update();
    if let Sometimes::Present(slug) = input.tag {
        update = update.tag(slug);
    }
    if let Sometimes::Present(name) = input.name {
        update = update.name(Some(name));
    }
    if let Sometimes::Present(color) = input.color {
        update = update.color(Some(color));
    }
    update.await?;
    tag.refresh().await?;

    Ok(tag)
}

/// soul's `DeleteTag`: `$tag->notes()->detach()` ignores the relation's type filter, so every
/// link of the tag goes (transactions too) before the soft delete.
pub async fn delete(mut tag: Tag) -> laravel::Result<()> {
    db::table("taggable_relations")
        .filter(col("tag_id").eq(tag.id))
        .delete()
        .await?;

    tag.soft_delete().await
}
