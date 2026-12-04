//! soul's two `DrawingController`s (inventory §8): the Excalidraw island's session API and pages.

use laravel::db::{self, col};
use laravel::model::update;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::Sometimes;
use serde::Serialize;
use serde_json::Value;

use crate::models::{Drawing, DrawingPolicy, User};
use crate::rules::PhpArray;

const UNTITLED: &str = "Untitled Drawing";

/// `POST /api/drawings`. Blank strings arrive as null (`ConvertEmptyStringsToNull`).
#[laravel::input]
#[validate(authenticated)]
pub struct StoreDrawing {
    #[validate(max_length(255))]
    pub title: Option<String>,
    #[validate(PhpArray)]
    pub data: Option<Value>,
    pub thumbnail: Option<String>,
}

/// `PUT /api/drawings/{drawing}`: soul's `$drawing->update($validated)`, so a field left out
/// keeps its value. Ownership is checked before the rules, as soul did.
#[laravel::input]
#[validate(authorize(DrawingPolicy::update, route("drawing")))]
pub struct UpdateDrawing {
    #[validate(max_length(255))]
    pub title: Sometimes<Option<String>>,
    #[validate(PhpArray)]
    pub data: Sometimes<Option<Value>>,
    pub thumbnail: Sometimes<Option<String>>,
    pub is_public: Sometimes<Option<bool>>,
}

/// The list columns soul selected, without the (large) scene data.
#[derive(Debug, Serialize, db::FromRow)]
pub struct DrawingSummary {
    pub id: Uuid,
    pub title: String,
    pub thumbnail: Option<String>,
    pub is_public: bool,
    pub updated_at: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
}

pub async fn list(user: &User) -> laravel::Result<Vec<DrawingSummary>> {
    db::table("drawings")
        .select(["id", "title", "thumbnail", "is_public", "updated_at", "created_at"])
        .filter(col("user_id").eq(user.id))
        .order_by(col("updated_at").desc())
        .order_by(col("id").desc())
        .get()
        .await
}

pub async fn create(user: &User, input: StoreDrawing) -> laravel::Result<Drawing> {
    Drawing::create()
        .user_id(user.id)
        .title(input.title.unwrap_or_else(|| UNTITLED.to_owned()))
        .data(input.data)
        .thumbnail(input.thumbnail)
        .await
}

/// A null title or `is_public` keeps the current value: both columns are `NOT NULL`, where soul
/// failed with a 500.
pub async fn update(mut drawing: Drawing, input: UpdateDrawing) -> laravel::Result<Drawing> {
    let mut update = drawing.update();
    if let Sometimes::Present(Some(title)) = input.title {
        update = update.title(title);
    }
    if let Sometimes::Present(data) = input.data {
        update = update.data(data);
    }
    if let Sometimes::Present(thumbnail) = input.thumbnail {
        update = update.thumbnail(thumbnail);
    }
    if let Sometimes::Present(Some(is_public)) = input.is_public {
        update = update.is_public(is_public);
    }
    update.await?;

    drawing.refresh().await?;

    Ok(drawing)
}

pub async fn toggle_public(mut drawing: Drawing) -> laravel::Result<Drawing> {
    let is_public = !drawing.is_public;
    update!(drawing { is_public: is_public }).await?;

    Ok(drawing)
}
