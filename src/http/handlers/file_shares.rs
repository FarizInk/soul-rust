//! The public `/files/{code}` page (Inertia `file-share/index`, inventory §6).

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::Value;

use crate::actions::temp_uploads;

/// An unknown or expired link shows the same page, empty, with a 404, so it can explain that the
/// link expired.
pub async fn show(Params(code): Params<String>) -> laravel::Result<Page> {
    let page = match temp_uploads::find_shortlink(&code).await? {
        Some(shared) => inertia::render(
            "file-share/index",
            props! {
                shortlinkCode => shared.shortlink_code,
                files => shared.files,
                expiresAt => shared.expires_at,
            },
        ),
        None => inertia::render(
            "file-share/index",
            props! {
                shortlinkCode => code,
                files => Vec::<Value>::new(),
                expiresAt => Value::Null,
            },
        )
        .with_status(404),
    };

    Ok(page)
}
