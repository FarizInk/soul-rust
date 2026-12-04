//! `PATCH /api/links/{short_link}/toggle`: flips `is_active`.

use laravel::prelude::*;

use crate::actions::short_links;
use crate::models::{ShortLink, ShortLinkJson};

pub async fn update(link: ShortLink) -> laravel::Result<Json<ShortLinkJson>> {
    let link = short_links::toggle(link).await?;

    Ok(Json(link.into_json()))
}
