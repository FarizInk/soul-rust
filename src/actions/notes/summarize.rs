//! `summarize_status` and the background summary of a note's link (spec §4.4, §4.13).

use laravel::cache;
use laravel::db::{self, col};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;

use crate::jobs::SummarizeLinkJob;
use crate::models::Note;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SummarizeStatus {
    Idle,
    Pending,
    Done,
    Failed,
}

/// `null` without a link; otherwise done, pending, failed (every retry of the last job spent)
/// or idle, in that order.
pub async fn status(note: &Note) -> laravel::Result<Option<SummarizeStatus>> {
    if note.link.as_deref().is_none_or(str::is_empty) {
        return Ok(None);
    }
    if note
        .link_summarize
        .as_deref()
        .is_some_and(|summary| !summary.is_empty() && summary != "0")
    {
        return Ok(Some(SummarizeStatus::Done));
    }
    if is_pending(note.id).await? {
        return Ok(Some(SummarizeStatus::Pending));
    }
    if note.link_summarize_failures > 0 {
        return Ok(Some(SummarizeStatus::Failed));
    }

    Ok(Some(SummarizeStatus::Idle))
}

/// The error of the last failed run, only while the status is `failed`.
pub async fn error(note: &Note, status: Option<SummarizeStatus>) -> laravel::Result<Option<String>> {
    if status != Some(SummarizeStatus::Failed) {
        return Ok(None);
    }

    cache::get(&error_key(note.id)).await
}

// LARAVEL-RUST-UPGRADE: replace with the framework's way of finding a queued job once
// laravel-rust has one; 0.2.0 can only be asked through the `jobs` table's payload, as soul did.
pub async fn is_pending(note_id: Uuid) -> laravel::Result<bool> {
    db::table("jobs")
        .filter(col("payload").like("%\"notes.summarize-link\"%") & col("payload").like(format!("%{note_id}%")))
        .exists()
        .await
}

/// Queue a summary of the note's link; a new run clears the last failure's error.
pub async fn dispatch(note: &Note) -> laravel::Result<()> {
    let Some(url) = note.link.clone().filter(|link| !link.is_empty()) else {
        return Ok(());
    };

    forget_error(note.id).await?;
    SummarizeLinkJob { note_id: note.id, url }.dispatch().await?;

    Ok(())
}

pub async fn remember_error(note_id: Uuid, error: &str) -> laravel::Result<()> {
    cache::put(&error_key(note_id), error, 7.days()).await
}

pub async fn forget_error(note_id: Uuid) -> laravel::Result<()> {
    cache::forget(&error_key(note_id)).await?;

    Ok(())
}

fn error_key(note_id: Uuid) -> String {
    format!("notes:{note_id}:summarize-error")
}
