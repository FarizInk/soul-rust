//! The admin `/spotify` page (Inertia `Spotify`).

use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::actions::spotify;

pub async fn show() -> laravel::Result<Page> {
    let row = spotify::token_row().await?;
    let token = &row.data;
    let connected = token["access_token"].as_str().is_some_and(|token| !token.is_empty());

    Ok(inertia::render(
        "Spotify",
        props! {
            scopes => spotify::scopes(),
            spotify => json!({
                "connected": connected,
                "token_type": token.get("token_type"),
                "scope": token.get("scope"),
                "updated_at": row.updated_at,
            }),
        },
    ))
}
