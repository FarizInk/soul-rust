use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::User;

/// Flash keys soul's pages read from `page.props.flash` (Inventaris §1).
const FLASH_KEYS: [&str; 5] = ["result", "success", "error", "newKey", "summary"];

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let session = request.session().ok();
        let flash: serde_json::Map<String, Value> = FLASH_KEYS
            .iter()
            .map(|key| {
                let value = session.and_then(|session| session.get::<Value>(key));
                (key.to_string(), value.unwrap_or(Value::Null))
            })
            .collect();

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => json!({ "user": user }),
            // Vestigial in soul too: nothing writes `sidebar_state`, so this stays true.
            sidebarOpen => request.cookie("sidebar_state").as_deref() != Some("false"),
            flash => flash,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        // The back button must not restore pages after logout (`clear_history` in auth::destroy).
        config.encrypt_history(true)
    }
}
