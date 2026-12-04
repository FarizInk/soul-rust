//! soul's `tests/Feature/SummarizerServiceTest.php` (as of soul `57529aa`), plus the parsing,
//! chunking and cleanup the service ports from `SummarizerService`.

use laravel::http::client::{self, Request};
use laravel::testing::prelude::*;

use app::actions::summarizer::{MAX_FETCH_BYTES, SummarizeError, Summarizer, chunk_content, clean_summary};

fn summarizer() -> Summarizer {
    Summarizer {
        base_url: "https://router.test".into(),
        api_key: "router-key".into(),
        llm_model: "ollama/glm-5.3-flash".into(),
        fetch_model: None,
        jina_reader_url: "https://reader.test".into(),
        jina_api_key: None,
        ollama_url: "https://ollama.test".into(),
        ollama_api_key: None,
    }
}

fn with_ollama_key() -> Summarizer {
    Summarizer {
        ollama_api_key: Some(concat!("ollama_", "fixture").into()),
        ..summarizer()
    }
}

fn with_fetch_model() -> Summarizer {
    Summarizer {
        fetch_model: Some("fetch-combo".into()),
        ..summarizer()
    }
}

fn chat_reply(text: &str) -> serde_json::Value {
    json!({ "choices": [{ "message": { "role": "assistant", "content": text } }] })
}

fn is_chat(request: &Request) -> bool {
    request.url().ends_with("/v1/chat/completions")
}

#[laravel::test]
async fn it_fetches_via_jina_reader_and_summarizes_with_a_non_streaming_chat_request(
    _app: Application,
) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "reader.test/*",
            json!({ "code": 200, "data": { "title": "Hello", "content": "Body text" } }),
        )
        .with("router.test/v1/chat/completions", chat_reply("A short summary."))
        .prevent_stray_requests();

    let result = summarizer().summarize_url("https://example.com/post").await.unwrap();

    assert_eq!(result.summary, "A short summary.");
    assert_eq!(result.url, "https://example.com/post");
    http.assert_sent(|request| {
        request.url() == "https://reader.test/https://example.com/post" && request.header("authorization").is_none()
    });
    http.assert_sent(|request| {
        is_chat(request)
            && request.has_header("authorization", "Bearer router-key")
            && request.data()["model"] == "ollama/glm-5.3-flash"
            && request.data()["stream"] == false
            && request.data()["messages"][1]["content"]
                .as_str()
                .is_some_and(|content| content.contains("# Hello\n\nBody text"))
    });
    http.assert_not_sent(|request| request.url().contains("/v1/web/fetch"));
    Ok(())
}

#[laravel::test]
async fn jina_gets_the_api_key_when_one_is_set(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with("reader.test/*", json!({ "data": { "content": "Body text" } }))
        .with("router.test/v1/chat/completions", chat_reply("Summary."))
        .prevent_stray_requests();
    let summarizer = Summarizer {
        jina_api_key: Some(concat!("jina_", "fixture").into()),
        ..summarizer()
    };

    summarizer.summarize_url("https://example.com").await.unwrap();

    http.assert_sent(|request| {
        request.url().contains("reader.test") && request.has_header("authorization", "Bearer jina_fixture")
    });
    Ok(())
}

#[laravel::test]
async fn it_uses_9router_web_fetch_first_when_a_fetch_model_is_configured(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "router.test/v1/web/fetch",
            json!({ "content": { "text": "Router text" } }),
        )
        .with("router.test/v1/chat/completions", chat_reply("Summary."))
        .prevent_stray_requests();

    assert!(with_fetch_model().summarize_url("https://example.com").await.is_ok());

    http.assert_sent(|request| {
        request.url() == "https://router.test/v1/web/fetch"
            && request.data()["model"] == "fetch-combo"
            && request.data()["url"] == "https://example.com"
    });
    http.assert_not_sent(|request| request.url().contains("reader.test"));
    Ok(())
}

#[laravel::test]
async fn it_falls_back_to_jina_when_9router_web_fetch_fails(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "router.test/v1/web/fetch",
            client::response().status(502).body("error code: 502"),
        )
        .with(
            "reader.test/*",
            json!({ "code": 200, "data": { "content": "Jina text" } }),
        )
        .with("router.test/v1/chat/completions", chat_reply("Summary."))
        .prevent_stray_requests();

    assert!(with_fetch_model().summarize_url("https://example.com").await.is_ok());

    http.assert_sent(|request| request.url().contains("reader.test"));
    Ok(())
}

#[laravel::test]
async fn it_fetches_via_ollama_web_fetch_when_an_ollama_key_is_set(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "ollama.test/api/web_fetch",
            json!({ "title": "Hello", "content": "Ollama text", "links": ["https://example.com/a"] }),
        )
        .with("router.test/v1/chat/completions", chat_reply("Summary."))
        .prevent_stray_requests();

    let result = with_ollama_key().summarize_url("https://example.com").await.unwrap();

    assert_eq!(result.content_length, "# Hello\n\nOllama text".len());
    http.assert_sent(|request| {
        request.url() == "https://ollama.test/api/web_fetch"
            && request.has_header("authorization", "Bearer ollama_fixture")
            && request.data()["url"] == "https://example.com"
    });
    http.assert_not_sent(|request| request.url().contains("reader.test"));
    Ok(())
}

#[laravel::test]
async fn ollama_web_fetch_is_skipped_without_a_key(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with("reader.test/*", json!({ "data": { "content": "Jina text" } }))
        .with("router.test/v1/chat/completions", chat_reply("Summary."))
        .prevent_stray_requests();

    assert!(summarizer().summarize_url("https://example.com").await.is_ok());

    http.assert_not_sent(|request| request.url().contains("ollama.test"));
    Ok(())
}

#[laravel::test]
async fn a_failed_9router_fetch_falls_back_to_ollama_before_jina(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "router.test/v1/web/fetch",
            client::response().status(502).body("error code: 502"),
        )
        .with(
            "ollama.test/api/web_fetch",
            json!({ "title": "", "content": "Ollama text" }),
        )
        .with("router.test/v1/chat/completions", chat_reply("Summary."))
        .prevent_stray_requests();
    let summarizer = Summarizer {
        fetch_model: Some("fetch-combo".into()),
        ..with_ollama_key()
    };

    let result = summarizer.summarize_url("https://example.com").await.unwrap();

    assert_eq!(result.content_length, "Ollama text".len());
    http.assert_not_sent(|request| request.url().contains("reader.test"));
    Ok(())
}

#[laravel::test]
async fn it_falls_back_to_jina_when_ollama_web_fetch_fails(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "ollama.test/api/web_fetch",
            client::response().status(401).body(r#"{"error":"unauthorized"}"#),
        )
        .with("reader.test/*", json!({ "data": { "content": "Jina text" } }))
        .with("router.test/v1/chat/completions", chat_reply("Summary."))
        .prevent_stray_requests();

    let result = with_ollama_key().summarize_url("https://example.com").await.unwrap();

    assert_eq!(result.content_length, "Jina text".len());
    http.assert_sent(|request| request.url().contains("reader.test"));
    Ok(())
}

#[laravel::test]
async fn it_falls_back_to_a_direct_html_fetch_when_jina_fails(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "reader.test/*",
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
        .with("router.test/v1/chat/completions", chat_reply("Summary."))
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
        .with("reader.test/*", client::response().status(503).body("down"))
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
        .with("reader.test/*", 503)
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
        .with("router.test/v1/chat/completions", chat_reply("Summary."))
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
        .with("reader.test/*", 503)
        .with(
            "*/admin",
            client::response().header("Content-Type", "text/plain").body("Internal"),
        )
        .with("router.test/v1/chat/completions", chat_reply("Summary."))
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
        .with("reader.test/*", 503)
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
        .with("reader.test/*", 503)
        .with(
            "http://93.184.215.14/*",
            client::response().header("Content-Type", "text/plain").body(body),
        )
        .with("router.test/v1/chat/completions", chat_reply("Part."))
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
async fn oversized_9router_and_jina_responses_fall_through_to_the_next_source(
    _app: Application,
) -> laravel::Result<()> {
    let huge = "x".repeat(MAX_FETCH_BYTES + 1);
    let http = client::fake()
        .with(
            "router.test/v1/web/fetch",
            json!({ "content": { "text": huge.clone() } }),
        )
        .with("reader.test/*", json!({ "data": { "content": huge } }))
        .with(
            "http://93.184.215.14/*",
            client::response()
                .header("Content-Type", "text/plain")
                .body("Plain words"),
        )
        .with("router.test/v1/chat/completions", chat_reply("Summary."))
        .prevent_stray_requests();

    let result = with_fetch_model()
        .summarize_url("http://93.184.215.14/post")
        .await
        .unwrap();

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
        .with("reader.test/*", json!({ "data": { "content": "Body text" } }))
        .with("router.test/v1/chat/completions", client::response().body(body))
        .prevent_stray_requests();

    let result = summarizer().summarize_url("https://example.com").await.unwrap();

    assert_eq!(result.summary, "Bold point.");
    Ok(())
}

#[laravel::test]
async fn reasoning_content_is_used_when_content_is_null(_app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("reader.test/*", json!({ "data": { "content": "Body text" } }))
        .with(
            "router.test/v1/chat/completions",
            json!({ "choices": [{ "message": { "content": null, "reasoning_content": "Thought summary." } }] }),
        )
        .prevent_stray_requests();

    let result = summarizer().summarize_url("https://example.com").await.unwrap();

    assert_eq!(result.summary, "Thought summary.");
    Ok(())
}

#[laravel::test]
async fn an_llm_error_or_empty_reply_fails_the_summary(_app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("reader.test/*", json!({ "data": { "content": "Body text" } }))
        .with(
            "router.test/v1/chat/completions",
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
        .with("reader.test/*", json!({ "data": { "content": page } }))
        .with("router.test/v1/chat/completions", chat_reply("Part."))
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
