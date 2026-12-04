use laravel::db::{self, col};
use laravel::queue::{Queueable, job};
use laravel::str::Uuid;

use crate::actions::notes::summarize;
use crate::actions::summarizer::Summarizer;
use crate::models::Note;

/// soul's `SummarizeLinkJob`. Runs on its own `summarize` queue so a long summary never holds
/// up the default queue.
#[derive(Queueable)]
pub struct SummarizeLinkJob {
    pub note_id: Uuid,
    /// The link at dispatch time; a failure only counts against the note while it still has it.
    pub url: String,
}

#[job(
    name = "notes.summarize-link",
    queue = "summarize",
    tries = 3,
    backoff = 60.seconds(),
    timeout = 30.minutes()
)]
impl SummarizeLinkJob {
    async fn handle(self) -> laravel::Result<()> {
        let Some(note) = Note::active().filter(Note::id.eq(self.note_id)).first().await? else {
            tracing::warn!(note_id = %self.note_id, "SummarizeLinkJob: note not found");
            return Ok(());
        };
        // The link may have changed since dispatch; summarize what the note links to now.
        let Some(link) = note.link.filter(|link| !link.is_empty()) else {
            return Ok(());
        };

        let summary = Summarizer::from_config()
            .summarize_url(&link)
            .await
            .inspect_err(|error| {
                tracing::info!(note_id = %self.note_id, url = %link, %error, "SummarizeLinkJob: no result, retrying");
            })?;

        Note::query()
            .filter(Note::id.eq(self.note_id) & Note::link.eq(&link))
            .update()
            .link_summarize(Some(summary.summary))
            .link_summarize_failures(0)
            .await?;
        summarize::forget_error(self.note_id).await?;
        tracing::info!(note_id = %self.note_id, url = %link, "SummarizeLinkJob: summary generated");

        Ok(())
    }

    /// Every retry is spent: count it on the note (without touching `updated_at`) so
    /// `notes:summarize-pending` gives up on the link after a few rounds.
    pub async fn failed(self, error: &laravel::Error) -> laravel::Result<()> {
        db::table("notes")
            .filter(col("id").eq(self.note_id) & col("link").eq(&self.url))
            .increment("link_summarize_failures", 1)
            .await?;
        summarize::remember_error(self.note_id, &error.to_string()).await
    }
}
