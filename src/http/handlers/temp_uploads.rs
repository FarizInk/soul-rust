//! The admin `/temp-upload` page (Inertia `temp-upload/index`, inventory §6). Uploading and sharing
//! go through the public API from the page itself.

use laravel::inertia::{self, Page, props};

use crate::actions::temp_uploads;

pub async fn index() -> laravel::Result<Page> {
    Ok(inertia::render(
        "temp-upload/index",
        props! {
            recentUploads => temp_uploads::recent_uploads().await?,
            recentShortlinks => temp_uploads::recent_shortlinks().await?,
        },
    ))
}
