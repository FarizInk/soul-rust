//! The `/tags` manager (Inertia `tags/index`, inventory §3). Create, show and edit are
//! redirects: the manager opens its modal from `?new=1` / `?edit={slug}`.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::tags::{self, StoreTagForm, TagFilters, UpdateTagForm};
use crate::http::handlers::notes;
use crate::models::Tag;

/// Every live tag (not paginated), most used first unless asked otherwise.
pub async fn index(Query(mut filters): Query<TagFilters>) -> laravel::Result<Page> {
    filters.order_by.get_or_insert_with(|| "notes_count".to_owned());
    filters.order_direction.get_or_insert_with(|| "desc".to_owned());
    let tags = tags::query(&filters, "notes_count").get().await?;

    Ok(inertia::render(
        "tags/index",
        props! {
            tags => tags,
            filters => json!({
                "search": filters.search.unwrap_or_default(),
                "order_by": filters.order_by,
                "order_direction": filters.order_direction,
            }),
        },
    ))
}

pub async fn create() -> laravel::Result<Redirect> {
    Ok(redirect!(index, new = 1))
}

pub async fn store(Valid(input): Valid<StoreTagForm>) -> laravel::Result<Redirect> {
    tags::create(input.tag, Some(input.name), Some(input.color)).await?;

    Ok(redirect!(index).with("success", "Tag created successfully."))
}

pub async fn show(tag: Tag) -> laravel::Result<Redirect> {
    let tag = tag.untrashed()?;

    Ok(redirect!(notes::index, tag = tag.id.to_string()))
}

pub async fn edit(tag: Tag) -> laravel::Result<Redirect> {
    let tag = tag.untrashed()?;

    Ok(redirect!(index, edit = tag.tag))
}

pub async fn update(tag: Tag, Valid(input): Valid<UpdateTagForm>) -> laravel::Result<Redirect> {
    tags::update_from_form(tag.untrashed()?, input).await?;

    Ok(redirect!(index).with("success", "Tag updated successfully."))
}

pub async fn destroy(tag: Tag) -> laravel::Result<Redirect> {
    tags::delete(tag.untrashed()?).await?;

    Ok(redirect!(index).with("success", "Tag deleted successfully."))
}
