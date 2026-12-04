//! `/api/finance/transactions` (inventory §4).

use laravel::prelude::*;
use serde_json::json;

use crate::actions::finance::{
    self, Listing, StoreTransaction, TransactionFilters, TransactionJson, UpdateTransaction,
};
use crate::models::Transaction;
use crate::support::listing::per_page;

#[laravel::query]
pub struct TransactionQuery {
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub search: Option<String>,
    pub tag: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub sort_by: Option<String>,
    pub sort_order: Option<String>,
    pub limit: Option<String>,
}

pub async fn index(Query(query): Query<TransactionQuery>) -> laravel::Result<Json<serde_json::Value>> {
    let limit = per_page(query.limit.as_deref());
    let filters = TransactionFilters {
        kind: query.kind,
        search: query.search,
        tag: query.tag,
        from: query.from,
        to: query.to,
        sort_by: query.sort_by,
        sort_order: query.sort_order,
    };
    let page = finance::query(&filters).paginate(limit).await?;

    Ok(Json(json!({ "success": true, "data": Listing::from(page) })))
}

pub async fn store(Valid(input): Valid<StoreTransaction>) -> laravel::Result<(StatusCode, Json<serde_json::Value>)> {
    let transaction = finance::create(input).await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "success": true, "data": TransactionJson::from(transaction) })),
    ))
}

pub async fn show(transaction: Transaction) -> laravel::Result<Json<serde_json::Value>> {
    let transaction = finance::fresh(transaction.untrashed()?.id).await?;

    Ok(Json(
        json!({ "success": true, "data": TransactionJson::from(transaction) }),
    ))
}

pub async fn update(
    transaction: Transaction,
    Valid(input): Valid<UpdateTransaction>,
) -> laravel::Result<Json<serde_json::Value>> {
    let transaction = finance::update(transaction.untrashed()?, input).await?;

    Ok(Json(
        json!({ "success": true, "data": TransactionJson::from(transaction) }),
    ))
}

pub async fn destroy(transaction: Transaction) -> laravel::Result<Json<serde_json::Value>> {
    let transaction = transaction.untrashed()?;
    let id = transaction.id;
    finance::delete(transaction).await?;

    Ok(Json(json!({ "success": true, "data": { "id": id, "deleted": true } })))
}
