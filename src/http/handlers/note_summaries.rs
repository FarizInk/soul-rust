//! `POST /notes/{note}/summarize`: the notebook's "Summarize" button queues a summary.

use laravel::prelude::*;

use crate::actions::notes::summarize::{self, SummarizeStatus};
use crate::http::handlers::notes;
use crate::models::Note;

pub async fn store(note: Note) -> laravel::Result<Redirect> {
    let note = note.untrashed()?;
    let back = redirect!(notes::show, note = note.id.to_string());

    if note.link.as_deref().is_none_or(str::is_empty) {
        return Ok(back.with("error", "This note has no link to summarize."));
    }
    if summarize::status(&note).await? == Some(SummarizeStatus::Pending) {
        return Ok(back.with("success", "Summarization is already in progress."));
    }

    summarize::dispatch(&note).await?;
    Ok(back.with("success", "Summarization started."))
}
