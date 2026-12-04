//! The Excalidraw pages (inventory §8). They are plain views that mount the React island
//! (`resources/js/excalidraw.ts`), outside Inertia.

use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::view::View;

use crate::actions::drawings;
use crate::models::{Drawing, DrawingPolicy, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    let drawings = drawings::list(&user).await?;

    Ok(view("excalidraw.index", data! { drawings }))
}

pub async fn create() -> View {
    view("excalidraw.editor", ())
}

pub async fn edit(Authenticated(user): Authenticated<User>, drawing: Drawing) -> laravel::Result<View> {
    user.authorize(DrawingPolicy::update, &drawing).await?;

    Ok(view("excalidraw.editor", data! { drawing }))
}
