//! `PATCH /api/drawings/{drawing}/toggle-public`: shares or unshares a drawing.

use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::drawings;
use crate::models::{Drawing, DrawingPolicy, User};

pub async fn update(Authenticated(user): Authenticated<User>, drawing: Drawing) -> laravel::Result<Json<Drawing>> {
    user.authorize(DrawingPolicy::update, &drawing).await?;

    Ok(Json(drawings::toggle_public(drawing).await?))
}
