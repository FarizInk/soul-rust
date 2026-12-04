//! The `/links` admin page (Inertia `links/index`, inventory §7).

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

use crate::actions::short_links::{self, StoreShortLink, UpdateShortLink};
use crate::config::short_links::ShortLinks;
use crate::models::ShortLink;

#[laravel::query]
pub struct LinkFilters {
    pub search: Option<String>,
    pub range: Option<String>,
    pub link: Option<String>,
}

/// Every matching link, latest first, with the stats of `?link=` or else the newest.
pub async fn index(Query(filters): Query<LinkFilters>) -> laravel::Result<Page> {
    let search = filters.search.as_deref().unwrap_or_default().trim().to_owned();
    let range = short_links::range_or_default(filters.range.as_deref());

    let mut query = ShortLink::query();
    if let Some(matching) = ShortLink::matching(&search) {
        query = query.filter(matching);
    }
    let links = query
        .order_by(ShortLink::created_at.desc())
        .order_by(ShortLink::id.desc())
        .get()
        .await?;

    let selected = match filters.link.as_deref().map(str::trim).filter(|id| !id.is_empty()) {
        Some(id) => match id.parse::<Uuid>() {
            Ok(id) => ShortLink::find(id).await?,
            Err(_) => None,
        },
        None => links.first().cloned(),
    };
    let stats = match &selected {
        Some(link) => Some(short_links::stats(link, range, false).await?),
        None => None,
    };

    Ok(inertia::render(
        "links/index",
        props! {
            links => links.into_iter().map(ShortLink::into_json).collect::<Vec<_>>(),
            selected => selected.map(ShortLink::into_json),
            stats => stats,
            filters => json!({ "search": search, "range": range }),
            shortBase => laravel::config().section::<ShortLinks>().base(),
        },
    ))
}

pub async fn store(Valid(input): Valid<StoreShortLink>) -> laravel::Result<Redirect> {
    let link = short_links::create(input).await?;

    Ok(redirect!(index, link = link.id.to_string()).with("success", "Short link created."))
}

pub async fn update(link: ShortLink, Valid(input): Valid<UpdateShortLink>) -> laravel::Result<Redirect> {
    let link = short_links::update(link, input).await?;

    Ok(redirect!(index, link = link.id.to_string()).with("success", "Short link updated."))
}

pub async fn destroy(link: ShortLink) -> laravel::Result<Redirect> {
    short_links::delete(link).await?;

    Ok(redirect!(index).with("success", "Short link deleted."))
}
