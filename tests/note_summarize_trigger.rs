//! soul's `NoteSummarizeTriggerTest` (the command cases live in `summarize_pending_notes.rs`) and
//! `POST /api/notes/{note}/regenerate-summarize` (spec §4.13 point 2).

use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

use app::jobs::SummarizeLinkJob;
use app::models::Note;

mod support;

use support::{queued_summary, token};

#[laravel::test]
async fn creating_a_public_note_with_a_link_summarizes_it(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();

    app.post("/api/notes")
        .token(&token().await?)
        .json(json!({ "name": "Public", "link": "https://example.com", "is_public": true }))
        .await
        .assert_created();

    queue.assert_pushed_where::<SummarizeLinkJob>(|job| job.url == "https://example.com" && job.queue() == "summarize");
    Ok(())
}

#[laravel::test]
async fn creating_a_private_note_does_not_summarize_it(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();

    app.post("/api/notes")
        .token(&token().await?)
        .json(json!({ "name": "Private", "link": "https://example.com", "is_public": false }))
        .await
        .assert_created();

    queue.assert_not_pushed::<SummarizeLinkJob>();
    Ok(())
}

#[laravel::test]
async fn a_link_another_note_already_summarized_reuses_that_summary(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    create!(Note::factory() { link: "https://example.com", link_summarize: "Known summary." }).await?;

    app.post("/api/notes")
        .token(&token().await?)
        .json(json!({ "name": "Again", "link": "https://example.com", "is_public": true }))
        .await
        .assert_created()
        .assert_json_path("data.link_summarize", "Known summary.");

    queue.assert_not_pushed::<SummarizeLinkJob>();
    Ok(())
}

#[laravel::test]
async fn changing_a_public_notes_link_summarizes_it_again(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let note = create!(Note::factory() {
        link: "https://old.example.com",
        link_summarize: "Old summary.",
        is_public: true,
        link_summarize_failures: 3,
    })
    .await?;

    app.put(format!("/api/notes/{}", note.id))
        .token(&token().await?)
        .json(json!({ "link": "https://new.example.com", "is_public": true }))
        .await
        .assert_ok()
        .assert_json_path("data.link_summarize", serde_json::Value::Null)
        .assert_json_path("data.link_summarize_failures", 0);

    queue.assert_pushed_where::<SummarizeLinkJob>(|job| job.note_id == note.id && job.url == "https://new.example.com");
    Ok(())
}

#[laravel::test]
async fn changing_a_private_notes_link_does_not_summarize_it(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let note = create!(Note::factory() { link: "https://old.example.com", is_public: false }).await?;

    app.put(format!("/api/notes/{}", note.id))
        .token(&token().await?)
        .json(json!({ "link": "https://new.example.com" }))
        .await
        .assert_ok();

    queue.assert_not_pushed::<SummarizeLinkJob>();
    Ok(())
}

#[laravel::test]
async fn keeping_the_same_link_keeps_the_summary_and_failures(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let note = create!(Note::factory() {
        link: "https://example.com",
        link_summarize: "Kept.",
        is_public: true,
        link_summarize_failures: 2,
    })
    .await?;

    app.put(format!("/api/notes/{}", note.id))
        .token(&token().await?)
        .json(json!({ "link": "https://example.com", "name": "Renamed" }))
        .await
        .assert_ok()
        .assert_json_path("data.link_summarize", "Kept.")
        .assert_json_path("data.link_summarize_failures", 2);

    queue.assert_not_pushed::<SummarizeLinkJob>();
    Ok(())
}

#[laravel::test]
async fn regenerating_clears_the_summary_queues_a_job_and_answers_202(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let note = create!(Note::factory() {
        link: "https://example.com",
        link_summarize: "Old.",
        is_public: false,
    })
    .await?;

    app.post(format!("/api/notes/{}/regenerate-summarize", note.id))
        .token(&token().await?)
        .await
        .assert_status(202)
        .assert_exact_json(json!({
            "success": true,
            "data": { "id": note.id, "summarize_status": "pending" },
        }));

    assert_eq!(Note::find_or_fail(note.id).await?.link_summarize, None);
    queue.assert_pushed_where::<SummarizeLinkJob>(|job| job.note_id == note.id);
    Ok(())
}

#[laravel::test]
async fn regenerating_while_a_job_is_queued_does_not_queue_another(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let note = create!(Note::factory() { link: "https://example.com" }).await?;
    queued_summary(note.id).await?;

    app.post(format!("/api/notes/{}/regenerate-summarize", note.id))
        .token(&token().await?)
        .await
        .assert_status(202)
        .assert_json_path("data.summarize_status", "pending");

    queue.assert_nothing_pushed();
    Ok(())
}

#[laravel::test]
async fn regenerating_a_note_without_a_link_is_a_400(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let note = create!(Note::factory() { link: None::<String> }).await?;

    app.post(format!("/api/notes/{}/regenerate-summarize", note.id))
        .token(&token().await?)
        .await
        .assert_status(400)
        .assert_exact_json(json!({
            "success": false,
            "error": { "code": "NO_LINK", "message": "This note has no link to summarize." },
        }));

    queue.assert_nothing_pushed();
    Ok(())
}
