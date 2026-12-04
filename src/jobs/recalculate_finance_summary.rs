use laravel::queue::{Queueable, job};

use crate::actions::finance;

/// soul's `RecalculateFinanceSummaryJob`, queued only by `POST /api/finance/recalculate`;
/// every write already recalculates synchronously.
#[derive(Queueable)]
pub struct RecalculateFinanceSummaryJob {}

#[job(name = "finance.recalculate-summary", queue = "default", tries = 3, backoff = 10.seconds())]
impl RecalculateFinanceSummaryJob {
    async fn handle(self) -> laravel::Result<()> {
        finance::recalculate_summary().await?;

        Ok(())
    }
}
