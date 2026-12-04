//! soul's `App\Services\SummarizerService` (spec §4.13, inventory §11), trimmed to two providers:
//! page text from Ollama web fetch (or a direct HTML fetch of public hosts), then a summary from
//! one OpenAI-compatible chat endpoint, chunking long pages.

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

use crate::config::services::{Ai, Ollama};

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
    /// Base of the OpenAI-compatible API, e.g. `https://ollama.com/v1`.
    pub ai_base_url: String,
    pub ai_api_key: String,
    pub ai_model: String,
    pub ollama_url: String,
    pub ollama_api_key: Option<String>,
}

impl Summarizer {
    pub fn from_config() -> Self {
        let config = laravel::config();
        let ai = config.section::<Ai>();
        let ollama = config.section::<Ollama>();

        Self {
            ai_base_url: ai.base_url.trim_end_matches('/').to_owned(),
            ai_api_key: ai.api_key.clone().unwrap_or_default(),
            ai_model: ai.model.clone(),
            ollama_url: ollama.api_url.trim_end_matches('/').to_owned(),
            ollama_api_key: ollama.api_key.clone().filter(|key| !key.trim().is_empty()),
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
        let response = client::post(format!("{}/chat/completions", self.ai_base_url))
            .timeout(300.seconds())
            .token(&self.ai_api_key)
            .json(json!({
                "model": self.ai_model,
                "messages": [
                    { "role": "system", "content": prompt },
                    { "role": "user", "content": format!("--- CONTENT START ---\n\n{content}\n\n--- CONTENT END ---") },
                ],
                "temperature": 0.7,
                "max_tokens": 8192,
                // Some gateways (9router) stream unless told otherwise.
                "stream": false,
            }))
            .await;

        let response = match response {
            Ok(response) => response,
            Err(error) => {
                tracing::error!(%error, "AI chat exception");
                return None;
            }
        };
        if !response.successful() {
            tracing::error!(status = %response.status(), body = %response.text(), "AI chat error");
            return None;
        }

        let data = parse_chat_response(&response.text())?;
        let message = &data["choices"][0]["message"];
        // Reasoning models that run out of tokens leave `content` empty and answer in
        // `reasoning_content` (OpenAI style) or `reasoning` (Ollama).
        let text = ["content", "reasoning_content", "reasoning"]
            .into_iter()
            .find_map(|field| message[field].as_str().filter(|text| !text.is_empty()));
        match text {
            Some(text) if !text.is_empty() && text != "0" => Some(clean_summary(text)),
            _ => {
                tracing::error!(%data, "AI chat: no text in response");
                None
            }
        }
    }
}

/// PHP's `filter_var($url, FILTER_VALIDATE_URL)`, close enough: a scheme and a host.
fn is_valid_url(url: &str) -> bool {
    url::Url::parse(url).is_ok_and(|parsed| parsed.host_str().is_some_and(|host| !host.is_empty()))
}

/// Some gateways (9router) append an SSE `data: [DONE]` frame even to non-streamed replies, so fall
/// back to the first `{` through the last `}`.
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
