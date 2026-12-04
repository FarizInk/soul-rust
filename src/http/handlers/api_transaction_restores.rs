//! `POST /api/finance/transactions/{transactionId}/restore`.

use laravel::prelude::*;
use serde_json::json;

use crate::actions::finance::{self, TransactionJson};

pub async fn store(Params(transaction_id): Params<String>) -> laravel::Result<Json<serde_json::Value>> {
    let transaction = finance::restore(&transaction_id).await?;

    Ok(Json(
        json!({ "success": true, "data": TransactionJson::from(transaction) }),
    ))
}
