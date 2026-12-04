//! `POST /api/notes/check-link`: is this link (or its site) already saved?

use laravel::prelude::*;
use serde_json::json;

use crate::actions::notes;

#[laravel::input]
#[validate(anyone)]
pub struct CheckLink {
    #[validate(required, url)]
    pub url: String,
}

pub async fn store(Valid(input): Valid<CheckLink>) -> laravel::Result<Json<serde_json::Value>> {
    let result = notes::check_link(&input.url).await?;

    Ok(Json(json!({ "success": true, "data": result })))
}
