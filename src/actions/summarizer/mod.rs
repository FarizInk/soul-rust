//! soul's `App\Services\SummarizerService` as of soul `57529aa` (spec §4.13, inventory §11):
//! fetch a page's text (9router web fetch when configured, then Ollama web fetch when keyed, then
//! Jina Reader, then a direct HTML fetch of public hosts), then summarize it with the 9router LLM, chunking long pages.

mod clean;
mod fetch;
mod html;
pub mod runs;

use std::sync::LazyLock;

use laravel::http::client;
use laravel::prelude::*;
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};

use crate::config::services::{Jina, NineRouter, Ollama};

pub use clean::clean_summary;
pub use fetch::MAX_FETCH_BYTES;

/// About 25k tokens.
const CHUNK_SIZE: usize = 100_000;
const CHUNK_OVERLAP: usize = 1_000;
const BREAK_LOOKBEHIND: usize = 500;

const DEFAULT_PROMPT: &str = r###"You are an expert content summarizer. Your task is to create a clear, concise, and well-structured summary of the provided content.

Follow these guidelines:
1. Identify the main topic and purpose of the content
2. Extract key points, insights, and important details
3. Organize the information logically with bullet points
4. Maintain the original meaning and tone
5. Use clear and concise language
6. If the content contains actionable information, highlight it

IMPORTANT: Start directly with your summary. Do NOT use headers like "## Summary", "## Key Points", etc. Just provide the summary content in a clean, readable format with bullet points.

Begin with a 2-3 sentence overview, then list key points with bullets."###;

const FINAL_PROMPT: &str = "You are given summaries of different parts of a document. Create a comprehensive, \
     well-structured final summary that synthesizes all the key points. Organize the information logically and \
     remove any redundancies.";

/// The messages soul returned in `['error' => ...]`; the summarizer page shows them as is.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SummarizeError {
    #[error("Invalid URL format")]
    InvalidUrl,
    #[error("Failed to fetch content from the URL")]
    FetchFailed,
    #[error("Failed to generate summary")]
    SummaryFailed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Summary {
    pub summary: String,
    /// In characters, like PHP's `Str::length`.
    pub content_length: usize,
    pub url: String,
}

#[derive(Debug, Clone)]
pub struct Summarizer {
    pub base_url: String,
    pub api_key: String,
    pub llm_model: String,
    pub fetch_model: Option<String>,
    pub jina_reader_url: String,
    pub jina_api_key: Option<String>,
    pub ollama_url: String,
    pub ollama_api_key: Option<String>,
}

impl Summarizer {
    pub fn from_config() -> Self {
        let config = laravel::config();
        let router = config.section::<NineRouter>();
        let jina = config.section::<Jina>();
        let ollama = config.section::<Ollama>();
        let filled = |value: &Option<String>| value.clone().filter(|value| !value.trim().is_empty());

        Self {
            base_url: router
                .base_url
                .clone()
                .unwrap_or_default()
                .trim_end_matches('/')
                .to_owned(),
            api_key: router.api_key.clone().unwrap_or_default(),
            llm_model: router.llm_model.clone(),
            fetch_model: filled(&router.fetch_model),
            jina_reader_url: jina.reader_url.trim_end_matches('/').to_owned(),
            jina_api_key: filled(&jina.api_key),
            ollama_url: ollama.api_url.trim_end_matches('/').to_owned(),
            ollama_api_key: filled(&ollama.api_key),
        }
    }

    pub async fn summarize_url(&self, url: &str) -> Result<Summary, SummarizeError> {
        if !is_valid_url(url) {
            return Err(SummarizeError::InvalidUrl);
        }

        let content = self.fetch_content(url).await.ok_or(SummarizeError::FetchFailed)?;
        let content_length = content.chars().count();

        let summary = if content_length <= CHUNK_SIZE {
            self.summarize_with_llm(&content, DEFAULT_PROMPT).await
        } else {
            self.summarize_large_content(&content).await
        };

        Ok(Summary {
            summary: summary.ok_or(SummarizeError::SummaryFailed)?,
            content_length,
            url: url.to_owned(),
        })
    }

    async fn summarize_large_content(&self, content: &str) -> Option<String> {
        let chunks = chunk_content(content);
        let mut summaries = Vec::with_capacity(chunks.len());
        for (index, chunk) in chunks.iter().enumerate() {
            let prompt = format!(
                "You are summarizing part {} of {} of a larger document. Provide a concise summary of this part, \
                 focusing on the key points. Keep it brief as these summaries will be combined later.",
                index + 1,
                chunks.len()
            );
            summaries.push(self.summarize_with_llm(chunk, &prompt).await?);
        }

        self.summarize_with_llm(&summaries.join("\n\n"), FINAL_PROMPT).await
    }

    async fn summarize_with_llm(&self, content: &str, prompt: &str) -> Option<String> {
        let response = client::post(format!("{}/v1/chat/completions", self.base_url))
            .timeout(300.seconds())
            .token(&self.api_key)
            .json(json!({
                "model": self.llm_model,
                "messages": [
                    { "role": "system", "content": prompt },
                    { "role": "user", "content": format!("--- CONTENT START ---\n\n{content}\n\n--- CONTENT END ---") },
                ],
                "temperature": 0.7,
                "max_tokens": 8192,
                // 9router streams by default; a streamed Ollama request fails and puts the
                // provider into cooldown.
                "stream": false,
            }))
            .await;

        let response = match response {
            Ok(response) => response,
            Err(error) => {
                tracing::error!(%error, "9router LLM exception");
                return None;
            }
        };
        if !response.successful() {
            tracing::error!(status = %response.status(), body = %response.text(), "9router LLM error");
            return None;
        }

        let data = parse_chat_response(&response.text())?;
        let message = &data["choices"][0]["message"];
        // Reasoning models that run out of tokens leave `content` empty and answer in
        // `reasoning_content`; PHP's `??` only falls back on null.
        let text = match &message["content"] {
            Value::Null => &message["reasoning_content"],
            content => content,
        };
        match text.as_str() {
            Some(text) if !text.is_empty() && text != "0" => Some(clean_summary(text)),
            _ => {
                tracing::error!(%data, "9router LLM: no text in response");
                None
            }
        }
    }
}

/// PHP's `filter_var($url, FILTER_VALIDATE_URL)`, close enough: a scheme and a host.
fn is_valid_url(url: &str) -> bool {
    url::Url::parse(url).is_ok_and(|parsed| parsed.host_str().is_some_and(|host| !host.is_empty()))
}

/// 9router appends an SSE `data: [DONE]` frame even to non-streamed replies, so fall back to the
/// first `{` through the last `}`.
fn parse_chat_response(body: &str) -> Option<Value> {
    static OBJECT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)\{.*\}").expect("valid regex"));

    let is_array = |value: &Value| value.is_object() || value.is_array();
    if let Ok(data) = serde_json::from_str::<Value>(body)
        && is_array(&data)
    {
        return Some(data);
    }

    let object = OBJECT.find(body)?;
    serde_json::from_str::<Value>(object.as_str()).ok().filter(is_array)
}

/// Splits text into overlapping chunks of at most `CHUNK_SIZE` characters, cutting at a sentence
/// end, a blank line or a newline in the 500 characters before each cut when there is one.
pub fn chunk_content(content: &str) -> Vec<String> {
    let chars: Vec<char> = content.chars().collect();
    let mut chunks = Vec::new();
    let mut position = 0;

    while position < chars.len() {
        let mut end = position + CHUNK_SIZE;
        if end < chars.len()
            && let Some(at) = find_break_point(&chars, end)
        {
            end = at;
        }
        let end = end.min(chars.len());
        chunks.push(chars[position..end].iter().collect());

        // soul looped once more here and sent the last overlap alone as an extra chunk.
        if end == chars.len() {
            break;
        }
        position = end.saturating_sub(CHUNK_OVERLAP);
    }

    chunks
}

fn find_break_point(chars: &[char], target: usize) -> Option<usize> {
    let start = target.saturating_sub(BREAK_LOOKBEHIND);
    let window = &chars[start..target.min(chars.len())];

    sentence_end(window)
        .or_else(|| window.windows(2).position(|pair| pair == ['\n', '\n']).map(|at| at + 2))
        .or_else(|| window.iter().position(|c| *c == '\n').map(|at| at + 1))
        .map(|offset| start + offset)
}

/// soul's `[.!?]\s+(?=[A-Z]|$)`: punctuation, whitespace, then a capital letter or the end.
fn sentence_end(window: &[char]) -> Option<usize> {
    window.iter().enumerate().find_map(|(at, c)| {
        if !matches!(c, '.' | '!' | '?') {
            return None;
        }
        let spaces = window[at + 1..].iter().take_while(|c| c.is_whitespace()).count();
        let after = at + 1 + spaces;
        (spaces > 0 && window.get(after).is_none_or(char::is_ascii_uppercase)).then_some(after)
    })
}
