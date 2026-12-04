//! `GET /backups/{backup}/download`, streamed from the disk rather than read into memory.

use laravel::prelude::*;

use crate::actions::backups;
use crate::http::handlers::backups::not_found;

pub async fn show(Params(name): Params<String>) -> laravel::Result<Response> {
    let Some(backup) = backups::find(&name).await? else {
        return Ok(not_found().into_response());
    };
    let content_type = if backup.legacy {
        "application/zip"
    } else {
        "application/gzip"
    };

    Ok(backups::disk()?
        .download(&backup.path)?
        .name(backup.name)
        .content_type(content_type)
        .into_response())
}
