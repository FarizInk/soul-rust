//! `/api/drawings` (inventory §8): the Excalidraw island's JSON API. It lives in the web group,
//! so it takes the session cookie and CSRF token, never a Bearer token.

use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::drawings::{self, DrawingSummary, StoreDrawing, UpdateDrawing};
use crate::models::{Drawing, DrawingPolicy, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<DrawingSummary>>> {
    Ok(Json(drawings::list(&user).await?))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreDrawing>,
) -> laravel::Result<(StatusCode, Json<Drawing>)> {
    let drawing = drawings::create(&user, input).await?;

    Ok((StatusCode::CREATED, Json(drawing)))
}

pub async fn show(Authenticated(user): Authenticated<User>, drawing: Drawing) -> laravel::Result<Json<Drawing>> {
    user.authorize(DrawingPolicy::view, &drawing).await?;

    Ok(Json(drawing))
}

pub async fn update(drawing: Drawing, Valid(input): Valid<UpdateDrawing>) -> laravel::Result<Json<Drawing>> {
    Ok(Json(drawings::update(drawing, input).await?))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, drawing: Drawing) -> laravel::Result<Json<Value>> {
    user.authorize(DrawingPolicy::delete, &drawing).await?;
    drawing.delete().await?;

    Ok(Json(json!({ "message": "Deleted" })))
}
