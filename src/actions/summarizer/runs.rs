//! A `/summarizer` run: one URL summarized in the background, kept in the cache for an hour
//! while the page polls it (spec §4.13 point 5).

use laravel::cache;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use super::{SummarizeError, Summary};
use crate::jobs::SummarizeUrlJob;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RunStatus {
    Pending,
    Done,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Run {
    /// The cache key carries it; the polled JSON is soul's summary shape without it.
    #[serde(skip_serializing, default)]
    pub id: String,
    pub status: RunStatus,
    pub summary: Option<String>,
    pub content_length: Option<usize>,
    pub url: String,
    pub error: Option<String>,
}

/// Records a pending run and queues its summary.
pub async fn start(url: &str) -> laravel::Result<Run> {
    let run = Run {
        id: laravel::str::random(32),
        status: RunStatus::Pending,
        summary: None,
        content_length: None,
        url: url.to_owned(),
        error: None,
    };
    save(&run).await?;
    SummarizeUrlJob {
        run_id: run.id.clone(),
        url: run.url.clone(),
    }
    .dispatch()
    .await?;

    Ok(run)
}

/// `None` for an unknown id or a run older than an hour.
pub async fn find(id: &str) -> laravel::Result<Option<Run>> {
    if !id.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        return Ok(None);
    }
    let run: Option<Run> = cache::get(&key(id)).await?;

    Ok(run.map(|run| Run {
        id: id.to_owned(),
        ..run
    }))
}

pub async fn finish(id: &str, url: &str, result: Result<Summary, SummarizeError>) -> laravel::Result<()> {
    let run = match result {
        Ok(summary) => Run {
            id: id.to_owned(),
            status: RunStatus::Done,
            summary: Some(summary.summary),
            content_length: Some(summary.content_length),
            url: url.to_owned(),
            error: None,
        },
        Err(error) => Run {
            id: id.to_owned(),
            status: RunStatus::Failed,
            summary: None,
            content_length: None,
            url: url.to_owned(),
            error: Some(error.to_string()),
        },
    };

    save(&run).await
}

async fn save(run: &Run) -> laravel::Result<()> {
    cache::put(&key(&run.id), run, 1.hours()).await
}

fn key(id: &str) -> String {
    format!("summarizer:runs:{id}")
}
