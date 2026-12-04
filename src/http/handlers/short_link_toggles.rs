//! `PATCH /links/{short_link}/toggle` from the `/links` page.

use laravel::prelude::*;

use crate::actions::short_links;
use crate::http::handlers::short_links as links;
use crate::models::ShortLink;

pub async fn update(link: ShortLink) -> laravel::Result<Redirect> {
    let link = short_links::toggle(link).await?;
    let message = if link.is_active {
        "Link is live again."
    } else {
        "Link turned off."
    };

    Ok(redirect!(links::index, link = link.id.to_string()).with("success", message))
}
