//! `POST /backups/{backup}/restore`.

use laravel::prelude::*;

use crate::actions::backups::{self, restore};
use crate::http::handlers::backups::{index, not_found};

pub async fn store(Params(name): Params<String>) -> laravel::Result<Redirect> {
    let Some(backup) = backups::find(&name).await? else {
        return Ok(not_found());
    };
    if backup.legacy {
        return Ok(redirect!(index).with(
            "error",
            "This backup is in the old format (.zip) and can't be restored here.",
        ));
    }

    Ok(match restore::restore(&backup).await {
        Ok(restored) => {
            tracing::warn!(backup = %backup.name, tables = ?restored.tables, "Database restored from backup");
            redirect!(index).with("result", "Database restored successfully.")
        }
        Err(error) => {
            tracing::error!(backup = %backup.name, %error, "Restore failed");
            redirect!(index).with("error", format!("Failed to restore database: {error}"))
        }
    })
}
