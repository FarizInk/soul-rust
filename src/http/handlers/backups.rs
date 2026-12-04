//! The admin `/backups` page (Inertia `backups/index`); the list itself loads from
//! `backup_lists`, like soul's page.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::Value;

use crate::actions::backups::{self, settings};
use crate::config::backups::Backups;

pub async fn index() -> laravel::Result<Page> {
    let config = laravel::config().section::<Backups>().clone();
    let disabled_reason = laravel::config()
        .app
        .env
        .is_local()
        .then_some("Auto backup is disabled in local development environment to prevent unnecessary disk usage.");

    Ok(inertia::render(
        "backups/index",
        props! {
            disk => config.disk.clone(),
            settings => settings::get().await?,
            server_time => laravel::now().in_tz(&config.timezone)?.strftime("%Y-%m-%d %H:%M:%S %Z").to_string(),
            auto_backup_disabled_reason => disabled_reason.map_or(Value::Null, Value::from),
        },
    ))
}

pub async fn store() -> laravel::Result<Redirect> {
    Ok(match backups::create("").await {
        Ok(_) => redirect!(index).with("result", "Backup created successfully."),
        Err(error) => {
            tracing::error!(%error, "Backup failed");
            redirect!(index).with("error", format!("Failed to create backup: {error}"))
        }
    })
}

pub async fn destroy(Params(name): Params<String>) -> laravel::Result<Redirect> {
    Ok(if backups::delete(&name).await? {
        redirect!(index).with("result", "Backup deleted successfully.")
    } else {
        not_found()
    })
}

pub fn not_found() -> Redirect {
    redirect!(index).with("error", "Backup file not found.")
}
