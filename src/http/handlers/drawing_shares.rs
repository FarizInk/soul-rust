//! The public `/excalidraw/s/{drawing}` viewer (inventory §8). A private drawing is a 404.

use laravel::prelude::*;
use laravel::view::View;

use crate::models::Drawing;

pub async fn show(drawing: Drawing) -> laravel::Result<View> {
    if !drawing.is_public {
        laravel::abort!(404);
    }

    Ok(view("excalidraw.share", data! { drawing }))
}
