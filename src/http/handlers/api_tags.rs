//! `/api/tags` (token or API key, inventory §3). Bodies are the raw tag JSON and the
//! list is the raw Laravel paginator, as soul returned them.

use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::actions::tags::{self, StoreTag, TagFilters, UpdateTag};
use crate::models::Tag;

const PER_PAGE: u64 = 10;

pub async fn index(Query(filters): Query<TagFilters>) -> laravel::Result<Json<Paginator<Tag>>> {
    // `paginate(0)` falls back to the model's 15 in Laravel.
    let per_page = match filters.limit {
        Some(0) => 15,
        Some(limit) => limit,
        None => PER_PAGE,
    };
    let tags = tags::query(&filters, "created_at")
        .paginate(per_page)
        .await?
        .with_query_string();

    Ok(Json(tags))
}

pub async fn store(Valid(input): Valid<StoreTag>) -> laravel::Result<(StatusCode, Json<Tag>)> {
    let tag = tags::create(input.tag, input.name, input.color).await?;

    Ok((StatusCode::CREATED, Json(tag)))
}

pub async fn show(tag: Tag) -> laravel::Result<Json<Tag>> {
    Ok(Json(tag.untrashed()?))
}

pub async fn update(tag: Tag, Valid(input): Valid<UpdateTag>) -> laravel::Result<Json<Tag>> {
    let tag = tags::update(tag.untrashed()?, input).await?;

    Ok(Json(tag))
}

pub async fn destroy(tag: Tag) -> laravel::Result<StatusCode> {
    tags::delete(tag.untrashed()?).await?;

    Ok(StatusCode::NO_CONTENT)
}
