use laravel::queue::{Queueable, job};

use crate::actions::summarizer::{SummarizeError, Summarizer, runs};

/// One `/summarizer` run. A failed summary is the run's answer, not a reason to retry: the
/// page is waiting for it.
#[derive(Queueable)]
pub struct SummarizeUrlJob {
    pub run_id: String,
    pub url: String,
}

#[job(name = "summarizer.summarize-url", queue = "summarize", tries = 1, timeout = 30.minutes())]
impl SummarizeUrlJob {
    async fn handle(self) -> laravel::Result<()> {
        let result = Summarizer::from_config().summarize_url(&self.url).await;
        if let Err(error) = &result {
            tracing::info!(run_id = %self.run_id, url = %self.url, %error, "SummarizeUrlJob: no summary");
        }

        runs::finish(&self.run_id, &self.url, result).await
    }

    /// The worker gave up (a timeout, say) before `handle` could record the outcome.
    pub async fn failed(self, _error: &laravel::Error) -> laravel::Result<()> {
        runs::finish(&self.run_id, &self.url, Err(SummarizeError::SummaryFailed)).await
    }
}
