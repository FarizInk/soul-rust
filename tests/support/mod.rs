//! Helpers shared by the note test files.

#![allow(dead_code)]

use laravel::db;
use laravel::str::Uuid;
use serde_json::json;

use app::models::User;
use app::support::sanctum::issue_token;

/// A `jobs` row as the database queue writes it for a queued summary. Tests run on the `sync`
/// connection, which never writes one.
pub async fn queued_summary(note_id: Uuid) -> laravel::Result<()> {
    let payload = json!({
        "version": 1,
        "id": "1",
        "job": "notes.summarize-link",
        "data": { "note_id": note_id, "url": "https://example.com" },
    });
    db::table("jobs")
        .insert(db::values! {
            queue: "summarize",
            payload: payload.to_string(),
            attempts: 0,
            available_at: laravel::now().timestamp(),
            created_at: laravel::now().timestamp(),
        })
        .await?;

    Ok(())
}

pub async fn token() -> laravel::Result<String> {
    let user = User::factory().create().await?;

    issue_token(&user, "api-token").await
}

pub fn url(path: &str) -> String {
    format!("{}{path}", laravel::config().app.url)
}
