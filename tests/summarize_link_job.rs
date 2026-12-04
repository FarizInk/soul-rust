//! `SummarizeLinkJob` (soul's job plus spec §4.13): one attempt at a time, run directly.

use laravel::cache;
use laravel::http::client;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

use app::jobs::SummarizeLinkJob;
use app::models::Note;

fn chat_reply(text: &str) -> serde_json::Value {
    json!({ "choices": [{ "message": { "role": "assistant", "content": text } }] })
}

fn fake_summarizer(summary: &str) -> client::HttpFake {
    client::fake()
        .with("ollama.test/api/web_fetch", json!({ "content": "Article text" }))
        .with("ai.test/v1/chat/completions", chat_reply(summary))
        .prevent_stray_requests()
}

#[laravel::test]
async fn it_stores_the_summary_and_resets_the_failure_count(app: Application) -> laravel::Result<()> {
    let http = fake_summarizer("A fresh summary.");
    let note = create!(Note::factory() {
        link: "https://example.com/post",
        link_summarize_failures: 2,
    })
    .await?;
    cache::put(&format!("notes:{}:summarize-error", note.id), "old error", 1.hours()).await?;

    app.job(SummarizeLinkJob {
        note_id: note.id,
        url: "https://example.com/post".into(),
    })
    .await
    .assert_succeeded();

    let note = Note::find_or_fail(note.id).await?;
    assert_eq!(note.link_summarize.as_deref(), Some("A fresh summary."));
    assert_eq!(note.link_summarize_failures, 0);
    assert_eq!(
        cache::get::<String>(&format!("notes:{}:summarize-error", note.id)).await?,
        None
    );
    http.assert_sent(|request| {
        request.url() == "https://ollama.test/api/web_fetch" && request.data()["url"] == "https://example.com/post"
    });
    Ok(())
}

#[laravel::test]
async fn it_summarizes_the_link_the_note_has_when_it_runs(app: Application) -> laravel::Result<()> {
    let http = fake_summarizer("Summary.");
    let note = create!(Note::factory() { link: "https://example.com/new" }).await?;

    app.job(SummarizeLinkJob {
        note_id: note.id,
        url: "https://example.com/old".into(),
    })
    .await
    .assert_succeeded();

    http.assert_sent(|request| {
        request.url() == "https://ollama.test/api/web_fetch" && request.data()["url"] == "https://example.com/new"
    });
    http.assert_not_sent(|request| request.url().contains("example.com/old"));
    assert_eq!(
        Note::find_or_fail(note.id).await?.link_summarize.as_deref(),
        Some("Summary.")
    );
    Ok(())
}

#[laravel::test]
async fn a_missing_trashed_or_linkless_note_ends_quietly(app: Application) -> laravel::Result<()> {
    let http = client::fake().prevent_stray_requests();
    let mut trashed = create!(Note::factory() { link: "https://example.com" }).await?;
    trashed.soft_delete().await?;
    let linkless = create!(Note::factory() { link: "" }).await?;

    for note_id in [laravel::str::Uuid::max(), trashed.id, linkless.id] {
        app.job(SummarizeLinkJob {
            note_id,
            url: "https://example.com".into(),
        })
        .await
        .assert_succeeded();
    }

    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn an_attempt_without_a_summary_fails_so_the_worker_retries(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("ollama.test/api/web_fetch", json!({ "content": "Article text" }))
        .with("ai.test/v1/chat/completions", 500)
        .prevent_stray_requests();
    let note = create!(Note::factory() { link: "https://example.com" }).await?;

    app.job(SummarizeLinkJob {
        note_id: note.id,
        url: "https://example.com".into(),
    })
    .await
    .assert_failed();

    let note = Note::find_or_fail(note.id).await?;
    assert_eq!(note.link_summarize, None);
    assert_eq!(note.link_summarize_failures, 0);
    Ok(())
}

#[laravel::test]
async fn spent_retries_count_against_the_link_and_keep_the_error(_app: Application) -> laravel::Result<()> {
    let note = create!(Note::factory() { link: "https://example.com", link_summarize_failures: 1 }).await?;
    let error = laravel::Error::msg("Failed to fetch content from the URL");

    SummarizeLinkJob {
        note_id: note.id,
        url: "https://example.com".into(),
    }
    .failed(&error)
    .await?;

    let reloaded = Note::find_or_fail(note.id).await?;
    assert_eq!(reloaded.link_summarize_failures, 2);
    assert_eq!(reloaded.updated_at, note.updated_at);
    assert_eq!(
        cache::get::<String>(&format!("notes:{}:summarize-error", note.id))
            .await?
            .as_deref(),
        Some("Failed to fetch content from the URL")
    );
    Ok(())
}

#[laravel::test]
async fn a_failure_for_an_old_link_does_not_count(_app: Application) -> laravel::Result<()> {
    let note = create!(Note::factory() { link: "https://example.com/new" }).await?;

    SummarizeLinkJob {
        note_id: note.id,
        url: "https://example.com/old".into(),
    }
    .failed(&laravel::Error::msg("Failed to generate summary"))
    .await?;

    assert_eq!(Note::find_or_fail(note.id).await?.link_summarize_failures, 0);
    Ok(())
}

#[laravel::test]
async fn the_job_runs_on_the_summarize_queue(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let note = create!(Note::factory() { link: "https://example.com" }).await?;

    SummarizeLinkJob {
        note_id: note.id,
        url: "https://example.com".into(),
    }
    .dispatch()
    .await?;

    queue.assert_pushed_where::<SummarizeLinkJob>(|job| job.queue() == "summarize" && job.note_id == note.id);
    Ok(())
}
