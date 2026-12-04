//! `GET /api/finance/transactions/deleted`: no filters, most recently deleted first.

use laravel::prelude::*;
use serde_json::json;

use crate::actions::finance::Listing;
use crate::models::Transaction;
use crate::support::listing::per_page;

#[laravel::query]
pub struct TrashQuery {
    pub limit: Option<String>,
}

pub async fn index(Query(query): Query<TrashQuery>) -> laravel::Result<Json<serde_json::Value>> {
    let page = Transaction::only_trashed()
        .with(Transaction::tags)
        .order_by(Transaction::deleted_at.desc())
        .order_by(Transaction::id.desc())
        .paginate(per_page(query.limit.as_deref()))
        .await?;

    Ok(Json(json!({ "success": true, "data": Listing::from(page) })))
}
