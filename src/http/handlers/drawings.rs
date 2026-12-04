//! The Excalidraw pages (inventory §8): Inertia `drawings/index` and `drawings/edit`, inside the
//! app shell so the dock and the palette stay reachable. The editor page mounts the React canvas.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::drawings;
use crate::models::{Drawing, DrawingPolicy, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let drawings = drawings::list(&user).await?;

    Ok(inertia::render("drawings/index", props! { drawings => drawings }))
}

pub async fn create() -> Page {
    inertia::render("drawings/edit", props! { drawing => None::<Drawing> })
}

pub async fn edit(Authenticated(user): Authenticated<User>, drawing: Drawing) -> laravel::Result<Page> {
    user.authorize(DrawingPolicy::update, &drawing).await?;

    Ok(inertia::render("drawings/edit", props! { drawing => drawing }))
}
