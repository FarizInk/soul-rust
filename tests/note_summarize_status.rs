//! soul's `NoteSummarizeStatusTest`, plus the `failed` status and `summarize_error` (spec §4.13).

use laravel::cache;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::actions::notes::summarize::{self, SummarizeStatus};
use app::models::Note;

mod support;

use support::{queued_summary, token};

#[laravel::test]
async fn returns_null_when_note_has_no_link(_app: Application) -> laravel::Result<()> {
    let note = create!(Note::factory() { link: None::<String> }).await?;

    assert_eq!(summarize::status(&note).await?, None);
    Ok(())
}

#[laravel::test]
async fn returns_done_when_link_summarize_is_set(_app: Application) -> laravel::Result<()> {
    let note = create!(Note::factory() {
        link: "https://example.com",
        link_summarize: "Some summary text.",
        link_summarize_failures: 2,
    })
    .await?;

    assert_eq!(summarize::status(&note).await?, Some(SummarizeStatus::Done));
    Ok(())
}

#[laravel::test]
async fn returns_pending_when_a_summary_job_is_queued_for_the_note(_app: Application) -> laravel::Result<()> {
    let note = create!(Note::factory() { link: "https://example.com", link_summarize_failures: 1 }).await?;
    let other = create!(Note::factory() { link: "https://example.com" }).await?;
    queued_summary(note.id).await?;

    assert_eq!(summarize::status(&note).await?, Some(SummarizeStatus::Pending));
    assert_eq!(summarize::status(&other).await?, Some(SummarizeStatus::Idle));
    Ok(())
}

#[laravel::test]
async fn returns_idle_when_link_set_no_summary_no_queued_job(_app: Application) -> laravel::Result<()> {
    let note = create!(Note::factory() { link: "https://example.com" }).await?;

    assert_eq!(summarize::status(&note).await?, Some(SummarizeStatus::Idle));
    Ok(())
}

#[laravel::test]
async fn returns_failed_once_a_job_has_spent_its_retries(_app: Application) -> laravel::Result<()> {
    let note = create!(Note::factory() { link: "https://example.com", link_summarize_failures: 1 }).await?;

    assert_eq!(summarize::status(&note).await?, Some(SummarizeStatus::Failed));
    Ok(())
}

#[laravel::test]
async fn show_returns_the_status_and_the_error_of_a_failed_summary(app: Application) -> laravel::Result<()> {
    let note = create!(Note::factory() { link: "https://example.com", link_summarize_failures: 1 }).await?;
    summarize::remember_error(note.id, "Failed to fetch content from the URL").await?;

    app.get(format!("/api/notes/{}", note.id))
        .token(&token().await?)
        .await
        .assert_ok()
        .assert_json_path("data.summarize_status", "failed")
        .assert_json_path("data.summarize_error", "Failed to fetch content from the URL");
    Ok(())
}

#[laravel::test]
async fn the_error_is_null_unless_the_summary_failed(app: Application) -> laravel::Result<()> {
    let note = create!(Note::factory() { link: "https://example.com" }).await?;
    summarize::remember_error(note.id, "stale").await?;
    let token = token().await?;

    app.get(format!("/api/notes/{}", note.id))
        .token(&token)
        .await
        .assert_json_path("data.summarize_status", "idle")
        .assert_json_path("data.summarize_error", serde_json::Value::Null);
    Ok(())
}

#[laravel::test]
async fn a_new_run_clears_the_last_error(_app: Application) -> laravel::Result<()> {
    let _queue = laravel::queue::fake();
    let note = create!(Note::factory() { link: "https://example.com", link_summarize_failures: 1 }).await?;
    summarize::remember_error(note.id, "Failed to generate summary").await?;

    summarize::dispatch(&note).await?;

    assert_eq!(
        cache::get::<String>(&format!("notes:{}:summarize-error", note.id)).await?,
        None
    );
    Ok(())
}
