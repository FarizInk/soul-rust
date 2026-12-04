//! The `/summarizer` page (soul's `Web\SummarizerController`), which now summarizes in the
//! background and polls a run (spec §4.13 point 5, D11).

use laravel::http::client;
use laravel::queue;
use laravel::testing::prelude::*;

use app::actions::summarizer::runs::{self, RunStatus};
use app::jobs::SummarizeUrlJob;
use app::models::User;

fn url(path: &str) -> String {
    format!("{}{path}", laravel::config().app.url)
}

fn chat_reply(text: &str) -> serde_json::Value {
    json!({ "choices": [{ "message": { "role": "assistant", "content": text } }] })
}

fn run_id_from(location: &str) -> String {
    location
        .split_once("run=")
        .map(|(_, id)| id.to_owned())
        .expect("a run id in the redirect")
}

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get("/summarizer").await.assert_redirect_to(url("/login"));
    app.post("/summarizer/summarize")
        .form([("url", "https://example.com")])
        .await
        .assert_redirect_to(url("/login"));
    app.get("/summarizer/runs/abc")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn the_page_renders_without_a_run(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/summarizer")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("summarizer/index")
        .equals("run", serde_json::Value::Null);
    app.get("/summarizer?run=unknown")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("run", serde_json::Value::Null);
    Ok(())
}

#[laravel::test]
async fn summarize_queues_a_run_and_redirects_to_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let queue = queue::fake();

    let response = app
        .post("/summarizer/summarize")
        .acting_as(&user)
        .form([("url", "https://example.com/post")])
        .await;
    response.assert_redirect_contains("/summarizer?run=");
    let location = response
        .headers()
        .get("location")
        .and_then(|value| value.to_str().ok())
        .expect("a Location header")
        .to_owned();
    let run_id = run_id_from(&location);

    queue.assert_pushed_where::<SummarizeUrlJob>(|job| {
        job.run_id == run_id && job.url == "https://example.com/post" && job.queue() == "summarize"
    });
    app.get(format!("/summarizer/runs/{run_id}"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({
            "status": "pending",
            "summary": null,
            "content_length": null,
            "url": "https://example.com/post",
            "error": null,
        }));
    app.get(format!("/summarizer?run={run_id}"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("run.id", run_id.as_str())
        .equals("run.status", "pending");
    Ok(())
}

#[laravel::test]
async fn the_url_is_validated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let queue = queue::fake();

    for bad in ["", "not a url", &format!("https://example.com/{}", "a".repeat(2048))] {
        app.post("/summarizer/summarize")
            .acting_as(&user)
            .from(&url("/summarizer"))
            .form([("url", bad)])
            .await
            .assert_redirect_back_with_errors(&["url"]);
    }
    queue.assert_nothing_pushed();
    Ok(())
}

#[laravel::test]
async fn a_finished_run_reports_the_summary(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let _http = client::fake()
        .with("ollama.test/api/web_fetch", json!({ "content": "Article text" }))
        .with("ai.test/v1/chat/completions", chat_reply("**A short** summary."))
        .prevent_stray_requests();

    // The test queue is `sync`, so the job runs before the redirect.
    let response = app
        .post("/summarizer/summarize")
        .acting_as(&user)
        .form([("url", "https://example.com/post")])
        .await;
    let location = response
        .headers()
        .get("location")
        .and_then(|value| value.to_str().ok())
        .expect("a Location header")
        .to_owned();
    let run_id = run_id_from(&location);

    app.get(format!("/summarizer/runs/{run_id}"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({
            "status": "done",
            "summary": "A short summary.",
            "content_length": 12,
            "url": "https://example.com/post",
            "error": null,
        }));
    Ok(())
}

#[laravel::test]
async fn a_failed_run_reports_the_error(app: Application) -> laravel::Result<()> {
    // Ollama web fetch fails and the direct fetch refuses a private address.
    let _http = client::fake()
        .with("ollama.test/api/web_fetch", 500)
        .prevent_stray_requests();
    let run = runs::start("http://127.0.0.1/private").await?;

    app.job(SummarizeUrlJob {
        run_id: run.id.clone(),
        url: "http://127.0.0.1/private".into(),
    })
    .await
    .assert_succeeded();

    let run = runs::find(&run.id).await?.expect("the run");
    assert_eq!(run.status, RunStatus::Failed);
    assert_eq!(run.error.as_deref(), Some("Failed to fetch content from the URL"));
    assert_eq!(run.summary, None);
    Ok(())
}

#[laravel::test]
async fn an_unknown_or_expired_run_is_a_404(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let run = runs::start("https://example.com/post").await?;

    app.get("/summarizer/runs/nope")
        .acting_as(&user)
        .header("Accept", "application/json")
        .await
        .assert_not_found();

    app.travel(61.minutes());
    app.get(format!("/summarizer/runs/{}", run.id))
        .acting_as(&user)
        .header("Accept", "application/json")
        .await
        .assert_not_found();
    Ok(())
}
