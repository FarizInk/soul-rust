//! `GET /api/finance/summary`: the stored all-time totals.

use laravel::prelude::*;
use serde_json::json;

use crate::actions::finance;

pub async fn show() -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(json!({ "success": true, "data": finance::summary().await? })))
}
