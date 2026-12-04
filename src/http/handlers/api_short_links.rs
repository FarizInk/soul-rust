//! `/api/links`: the short link admin API (admin token or API key, inventory §7).

use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::actions::short_links::{self, StoreShortLink, UpdateShortLink};
use crate::models::{ShortLink, ShortLinkJson};

const PER_PAGE: u64 = 20;

#[laravel::query]
pub struct LinkSearch {
    pub search: Option<String>,
}

/// The raw Laravel paginator, latest first.
pub async fn index(Query(filters): Query<LinkSearch>) -> laravel::Result<Json<Paginator<ShortLinkJson>>> {
    let mut query = ShortLink::query();
    if let Some(matching) = ShortLink::matching(filters.search.as_deref().unwrap_or_default()) {
        query = query.filter(matching);
    }

    let links = query
        .order_by(ShortLink::created_at.desc())
        .order_by(ShortLink::id.desc())
        .paginate(PER_PAGE)
        .await?
        .with_query_string()
        .map(ShortLink::into_json);

    Ok(Json(links))
}

pub async fn store(Valid(input): Valid<StoreShortLink>) -> laravel::Result<(StatusCode, Json<ShortLinkJson>)> {
    let link = short_links::create(input).await?;

    Ok((StatusCode::CREATED, Json(link.into_json())))
}

pub async fn show(link: ShortLink) -> Json<ShortLinkJson> {
    Json(link.into_json())
}

pub async fn update(link: ShortLink, Valid(input): Valid<UpdateShortLink>) -> laravel::Result<Json<ShortLinkJson>> {
    let link = short_links::update(link, input).await?;

    Ok(Json(link.into_json()))
}

pub async fn destroy(link: ShortLink) -> laravel::Result<StatusCode> {
    short_links::delete(link).await?;

    Ok(StatusCode::NO_CONTENT)
}
