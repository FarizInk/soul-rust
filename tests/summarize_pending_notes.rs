//! `notes:summarize-pending`, soul's backstop for missed or failed summaries.

use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

use app::jobs::SummarizeLinkJob;
use app::models::Note;

mod support;

use support::queued_summary;

#[laravel::test]
async fn it_queues_public_notes_whose_link_has_no_summary_yet(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let waiting = create!(Note::factory() { link: "https://example.com/a", is_public: true }).await?;
    create!(Note::factory() { link: "https://example.com/b", is_public: false }).await?;
    create!(Note::factory() { link: "https://example.com/c", is_public: true, link_summarize: "Done." }).await?;
    create!(Note::factory() { link: "https://example.com/d", is_public: true, link_summarize_failures: 3 }).await?;
    create!(Note::factory() { link: "", is_public: true }).await?;
    let mut trashed = create!(Note::factory() { link: "https://example.com/e", is_public: true }).await?;
    trashed.soft_delete().await?;

    app.command("notes:summarize-pending")
        .await
        .assert_successful()
        .assert_error_output_contains("Done. Dispatched: 1, skipped (already queued): 0.");

    queue.assert_pushed_times::<SummarizeLinkJob>(1);
    queue
        .assert_pushed_where::<SummarizeLinkJob>(|job| job.note_id == waiting.id && job.url == "https://example.com/a");
    Ok(())
}

#[laravel::test]
async fn notes_that_are_already_queued_are_skipped(app: Application) -> laravel::Result<()> {
    let note = create!(Note::factory() { link: "https://example.com", is_public: true }).await?;
    queued_summary(note.id).await?;
    let queue = queue::fake();

    app.command("notes:summarize-pending")
        .await
        .assert_successful()
        .assert_error_output_contains("skipped (already queued): 1");

    queue.assert_nothing_pushed();
    Ok(())
}

#[laravel::test]
async fn nothing_to_do_is_reported(app: Application) -> laravel::Result<()> {
    app.command("notes:summarize-pending")
        .await
        .assert_successful()
        .assert_error_output_contains("No pending notes to summarize.");
    Ok(())
}

#[laravel::test]
async fn it_is_scheduled_every_fifteen_minutes(app: Application) -> laravel::Result<()> {
    app.command("schedule:list")
        .await
        .assert_successful()
        .assert_output_contains("notes:summarize-pending")
        .assert_output_contains("*/15 * * * *");
    Ok(())
}
