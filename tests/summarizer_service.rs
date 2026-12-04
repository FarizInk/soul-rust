//! soul's `tests/Feature/SummarizerServiceTest.php` (as of soul `57529aa`), reworked for Ollama web
//! fetch plus one OpenAI-compatible chat provider, and the chunking and cleanup ported from
//! `SummarizerService`.

use laravel::http::client::{self, Request};
use laravel::testing::prelude::*;

use app::actions::summarizer::{MAX_FETCH_BYTES, SummarizeError, Summarizer, chunk_content, clean_summary};

fn summarizer() -> Summarizer {
    Summarizer {
        ai_base_url: "https://ai.test/v1".into(),
        ai_api_key: "ai-key".into(),
        ai_model: "glm-5.3-flash".into(),
        ollama_url: "https://ollama.test".into(),
        ollama_api_key: Some(concat!("ollama_", "fixture").into()),
    }
}

fn chat_reply(text: &str) -> serde_json::Value {
    json!({ "choices": [{ "message": { "role": "assistant", "content": text } }] })
}

fn is_chat(request: &Request) -> bool {
    request.url() == "https://ai.test/v1/chat/completions"
}

#[laravel::test]
async fn it_fetches_via_ollama_web_fetch_and_summarizes_with_a_non_streaming_chat_request(
    _app: Application,
) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "ollama.test/api/web_fetch",
            json!({ "title": "Hello", "content": "Body text", "links": ["https://example.com/a"] }),
        )
        .with("ai.test/v1/chat/completions", chat_reply("A short summary."))
        .prevent_stray_requests();

    let result = summarizer().summarize_url("https://example.com/post").await.unwrap();

    assert_eq!(result.summary, "A short summary.");
    assert_eq!(result.url, "https://example.com/post");
    assert_eq!(result.content_length, "# Hello\n\nBody text".len());
    http.assert_sent(|request| {
        request.url() == "https://ollama.test/api/web_fetch"
            && request.has_header("authorization", "Bearer ollama_fixture")
            && request.data()["url"] == "https://example.com/post"
    });
    http.assert_sent(|request| {
        is_chat(request)
            && request.has_header("authorization", "Bearer ai-key")
            && request.data()["model"] == "glm-5.3-flash"
            && request.data()["stream"] == false
            && request.data()["messages"][1]["content"]
                .as_str()
                .is_some_and(|content| content.contains("# Hello\n\nBody text"))
    });
    Ok(())
}

#[laravel::test]
async fn without_an_ollama_key_the_page_is_fetched_directly(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "http://93.184.215.14/*",
            client::response()
                .header("Content-Type", "text/plain")
                .body("Plain words"),
        )
        .with("ai.test/v1/chat/completions", chat_reply("Summary."))
        .prevent_stray_requests();
    let summarizer = Summarizer {
        ollama_api_key: None,
        ..summarizer()
    };

    let result = summarizer.summarize_url("http://93.184.215.14/post").await.unwrap();

    assert_eq!(result.content_length, "Plain words".len());
    http.assert_not_sent(|request| request.url().contains("ollama.test"));
    Ok(())
}

#[laravel::test]
async fn it_falls_back_to_a_direct_html_fetch_when_ollama_web_fetch_fails(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "ollama.test/api/web_fetch",
            client::response()
                .status(402)
                .json(json!({ "code": 402, "name": "InsufficientBalanceError" })),
        )
        .with(
            "http://93.184.215.14/*",
            client::response()
                .header("Content-Type", "text/html; charset=utf-8")
                .body(concat!(
                    "<html><head><title>Page</title><script>var x = 1;</script></head><body><nav>Menu</nav>",
                    "<article><p>Real   article</p><p>text</p></article></body></html>",
                )),
        )
        .with("ai.test/v1/chat/completions", chat_reply("Summary."))
        .prevent_stray_requests();

    assert!(summarizer().summarize_url("http://93.184.215.14/post").await.is_ok());

    http.assert_sent(|request| {
        let content = request.data()["messages"][1]["content"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        is_chat(request)
            && content.contains("# Page\n\nReal article\ntext")
            && !content.contains("Menu")
            && !content.contains("var x")
    });
    Ok(())
}

#[laravel::test]
async fn the_direct_fetch_refuses_private_addresses(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with("ollama.test/api/web_fetch", client::response().status(503).body("down"))
        .prevent_stray_requests();

    let error = summarizer().summarize_url("http://127.0.0.1/admin").await.unwrap_err();

    assert_eq!(error, SummarizeError::FetchFailed);
    assert_eq!(error.to_string(), "Failed to fetch content from the URL");
    http.assert_sent_count(1);
    Ok(())
}

#[laravel::test]
async fn the_direct_fetch_returns_plain_text_as_is_and_ignores_other_types(_app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("ollama.test/api/web_fetch", 503)
        .with(
            "http://93.184.215.14/notes.txt",
            client::response()
                .header("Content-Type", "text/plain")
                .body("Plain words"),
        )
        .with(
            "http://93.184.215.14/image.png",
            client::response().header("Content-Type", "image/png").body("PNG"),
        )
        .with("ai.test/v1/chat/completions", chat_reply("Summary."))
        .prevent_stray_requests();

    assert!(
        summarizer()
            .summarize_url("http://93.184.215.14/notes.txt")
            .await
            .is_ok()
    );
    assert_eq!(
        summarizer().summarize_url("http://93.184.215.14/image.png").await,
        Err(SummarizeError::FetchFailed)
    );
    Ok(())
}

#[laravel::test]
async fn the_direct_fetch_refuses_nat64_and_6to4_addresses(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with("ollama.test/api/web_fetch", 503)
        .with(
            "*/admin",
            client::response().header("Content-Type", "text/plain").body("Internal"),
        )
        .with("ai.test/v1/chat/completions", chat_reply("Summary."))
        .prevent_stray_requests();

    for url in ["http://[64:ff9b::7f00:1]/admin", "http://[2002:7f00:1::1]/admin"] {
        assert_eq!(summarizer().summarize_url(url).await, Err(SummarizeError::FetchFailed));
    }

    http.assert_not_sent(|request| request.url().starts_with("http://["));
    Ok(())
}

#[laravel::test]
async fn the_direct_fetch_refuses_a_declared_body_over_the_size_cap(_app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("ollama.test/api/web_fetch", 503)
        .with(
            "http://93.184.215.14/*",
            client::response()
                .header("Content-Type", "text/html")
                .header("Content-Length", &(MAX_FETCH_BYTES + 1).to_string())
                .body("<p>Small after all</p>"),
        )
        .prevent_stray_requests();

    assert_eq!(
        summarizer().summarize_url("http://93.184.215.14/huge.html").await,
        Err(SummarizeError::FetchFailed)
    );
    Ok(())
}

#[laravel::test]
async fn the_direct_fetch_stops_reading_at_the_size_cap(_app: Application) -> laravel::Result<()> {
    let line = format!("{}\n", "word ".repeat(200));
    let body = line.repeat(MAX_FETCH_BYTES / line.len() + 1_000);
    let _http = client::fake()
        .with("ollama.test/api/web_fetch", 503)
        .with(
            "http://93.184.215.14/*",
            client::response().header("Content-Type", "text/plain").body(body),
        )
        .with("ai.test/v1/chat/completions", chat_reply("Part."))
        .prevent_stray_requests();

    let result = summarizer()
        .summarize_url("http://93.184.215.14/big.txt")
        .await
        .unwrap();

    assert!(result.content_length <= MAX_FETCH_BYTES);
    assert!(result.content_length > MAX_FETCH_BYTES - line.len());
    Ok(())
}

#[laravel::test]
async fn an_oversized_ollama_reply_falls_through_to_the_direct_fetch(_app: Application) -> laravel::Result<()> {
    let huge = "x".repeat(MAX_FETCH_BYTES + 1);
    let http = client::fake()
        .with("ollama.test/api/web_fetch", json!({ "title": "", "content": huge }))
        .with(
            "http://93.184.215.14/*",
            client::response()
                .header("Content-Type", "text/plain")
                .body("Plain words"),
        )
        .with("ai.test/v1/chat/completions", chat_reply("Summary."))
        .prevent_stray_requests();

    let result = summarizer().summarize_url("http://93.184.215.14/post").await.unwrap();

    assert_eq!(result.content_length, "Plain words".len());
    http.assert_sent(|request| request.url() == "http://93.184.215.14/post");
    Ok(())
}

#[laravel::test]
async fn an_invalid_url_is_rejected_before_any_request(_app: Application) -> laravel::Result<()> {
    let http = client::fake().prevent_stray_requests();

    let error = summarizer().summarize_url("not a url").await.unwrap_err();

    assert_eq!(error.to_string(), "Invalid URL format");
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn a_trailing_done_frame_after_the_json_is_tolerated(_app: Application) -> laravel::Result<()> {
    let body = format!("{}\n\ndata: [DONE]\n\n", chat_reply("**Bold** point."));
    let _http = client::fake()
        .with("ollama.test/api/web_fetch", json!({ "content": "Body text" }))
        .with("ai.test/v1/chat/completions", client::response().body(body))
        .prevent_stray_requests();

    let result = summarizer().summarize_url("https://example.com").await.unwrap();

    assert_eq!(result.summary, "Bold point.");
    Ok(())
}

#[laravel::test]
async fn reasoning_text_is_used_when_content_is_null_or_empty(_app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("ollama.test/api/web_fetch", json!({ "content": "Body text" }))
        .with(
            "ai.test/v1/chat/completions",
            client::sequence()
                .push(
                    json!({ "choices": [{ "message": { "content": null, "reasoning_content": "Thought summary." } }] }),
                )
                .push(json!({ "choices": [{ "message": { "content": "", "reasoning": "Ollama thought." } }] })),
        )
        .prevent_stray_requests();

    let first = summarizer().summarize_url("https://example.com").await.unwrap();
    let second = summarizer().summarize_url("https://example.com").await.unwrap();

    assert_eq!(first.summary, "Thought summary.");
    assert_eq!(second.summary, "Ollama thought.");
    Ok(())
}

#[laravel::test]
async fn an_llm_error_or_empty_reply_fails_the_summary(_app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("ollama.test/api/web_fetch", json!({ "content": "Body text" }))
        .with(
            "ai.test/v1/chat/completions",
            client::sequence().push(500).push(chat_reply("")),
        )
        .prevent_stray_requests();

    for _ in 0..2 {
        let error = summarizer().summarize_url("https://example.com").await.unwrap_err();
        assert_eq!(error.to_string(), "Failed to generate summary");
    }
    Ok(())
}

#[laravel::test]
async fn long_pages_are_summarized_in_parts_then_combined(_app: Application) -> laravel::Result<()> {
    let page = "Sentence about things. ".repeat(6_000);
    let http = client::fake()
        .with("ollama.test/api/web_fetch", json!({ "content": page }))
        .with("ai.test/v1/chat/completions", chat_reply("Part."))
        .prevent_stray_requests();

    let result = summarizer().summarize_url("https://example.com").await.unwrap();

    assert_eq!(result.content_length, page.trim().chars().count());
    // Two parts, then the synthesis.
    http.assert_sent_count(4);
    http.assert_sent(|request| {
        is_chat(request)
            && request.data()["messages"][0]["content"]
                .as_str()
                .is_some_and(|prompt| prompt.starts_with("You are summarizing part 2 of 2"))
    });
    http.assert_sent(|request| {
        is_chat(request)
            && request.data()["messages"][0]["content"]
                .as_str()
                .is_some_and(|prompt| prompt.starts_with("You are given summaries of different parts"))
    });
    Ok(())
}

#[test]
fn chunks_overlap_and_end_at_a_sentence_boundary() {
    let text = "Sentence about things. ".repeat(6_000);

    let chunks = chunk_content(&text);

    assert_eq!(chunks.len(), 2);
    assert!(chunks[0].chars().count() <= 100_000);
    assert!(chunks[0].ends_with("things. "));
    let first_len = chunks[0].chars().count();
    assert_eq!(first_len + chunks[1].chars().count() - 1_000, text.chars().count());
}

#[test]
fn short_text_is_a_single_chunk() {
    assert_eq!(chunk_content("Short."), vec!["Short.".to_owned()]);
}

#[test]
fn clean_summary_strips_markdown_and_boilerplate_headers() {
    let raw = "## Summary\n\nThis is **bold** and *italic* with `code`.\n\n* First [link](https://x.test)\n* Second\n\n---\n\n\n\nKey Points:\n- Done   now";

    assert_eq!(
        clean_summary(raw),
        // What soul's PHP returns for the same input (its italic rule eats the `*` bullets).
        "This is bold and italic with code.\n\nFirst link (https://x.test)\nSecond\n\n- Done now"
    );
}
