//! `GET /api/links/{short_link}/stats?range=7d|30d|90d|all&include_bots=bool`.

use laravel::prelude::*;

use crate::actions::short_links::{self, ShortLinkStats};
use crate::models::ShortLink;

#[laravel::query]
pub struct StatsFilters {
    pub range: Option<String>,
    pub include_bots: Option<String>,
}

pub async fn show(link: ShortLink, Query(filters): Query<StatsFilters>) -> laravel::Result<Json<ShortLinkStats>> {
    let range = filters.range.as_deref().unwrap_or("30d");
    let include_bots = filters.include_bots.as_deref().is_some_and(is_php_true);

    Ok(Json(short_links::stats(&link, range, include_bots).await?))
}

/// `$request->boolean()`: PHP's `FILTER_VALIDATE_BOOLEAN`.
fn is_php_true(value: &str) -> bool {
    matches!(value.trim().to_ascii_lowercase().as_str(), "1" | "true" | "on" | "yes")
}
