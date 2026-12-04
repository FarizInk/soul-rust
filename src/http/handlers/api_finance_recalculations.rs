//! `POST /api/finance/recalculate`: queues a recalculation of the stored totals.

use laravel::prelude::*;
use serde_json::json;

use crate::jobs::RecalculateFinanceSummaryJob;

pub async fn store() -> laravel::Result<Json<serde_json::Value>> {
    RecalculateFinanceSummaryJob {}.dispatch().await?;

    Ok(Json(json!({
        "success": true,
        "message": "Recalculate job dispatched. Summary will be updated shortly.",
    })))
}
