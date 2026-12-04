use laravel::console::{Console, command};

use crate::actions::notes::summarize;
use crate::models::Note;

/// Stop auto-retrying a link after this many fully failed jobs (each job already retries three
/// times). A manual trigger or a link change still summarizes it.
pub const MAX_FAILURES: i64 = 3;

/// Dispatch summary jobs for public notes that have a link but no summary yet (backstop for
/// failed or missed summarization).
#[command("notes:summarize-pending")]
pub async fn summarize_pending_notes(console: &mut Console) -> laravel::Result<u8> {
    let notes = Note::active()
        .filter(Note::link.is_not_null() & Note::link.ne(""))
        .filter(Note::link_summarize.is_null())
        .filter(Note::is_public.eq(true))
        .filter(Note::link_summarize_failures.lt(MAX_FAILURES))
        .order_by(Note::created_at)
        .get()
        .await?;

    if notes.is_empty() {
        console.info("No pending notes to summarize.");
        return Ok(0);
    }

    let (mut dispatched, mut skipped) = (0, 0);
    for note in &notes {
        if summarize::is_pending(note.id).await? {
            skipped += 1;
            continue;
        }

        summarize::dispatch(note).await?;
        dispatched += 1;
        console.line(format!(
            "Dispatched: {} ({})",
            note.name.as_deref().unwrap_or_default(),
            note.link.as_deref().unwrap_or_default()
        ));
    }

    console.new_line();
    console.info(format!(
        "Done. Dispatched: {dispatched}, skipped (already queued): {skipped}."
    ));
    Ok(0)
}
