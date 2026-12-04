//! `PATCH /notes/{note}/toggle-pin` from the notebook.

use laravel::prelude::*;

use crate::actions::notes;
use crate::models::Note;

pub async fn update(note: Note) -> laravel::Result<Redirect> {
    let note = notes::toggle_pin(note.untrashed()?).await?;
    let message = if note.is_pinned {
        "Note pinned."
    } else {
        "Note unpinned."
    };

    Ok(Redirect::back().with("success", message))
}
