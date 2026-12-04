//! The ledger (Inertia `finance/index`, inventory §4). Create, show and edit are redirects: the
//! ledger opens its modal from `?new=1` / `?edit={id}`.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{Map, Value};

use crate::actions::finance::{
    self, Listing, StoreTransaction, TransactionFilters, TransactionJson, UpdateTransaction,
};
use crate::actions::tags;
use crate::models::Transaction;
use crate::support::listing::{per_page, php_boolean};

const PER_PAGE: u64 = 50;

#[laravel::query]
pub struct LedgerQuery {
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub search: Option<String>,
    pub tag: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub all: Option<String>,
    pub sort_by: Option<String>,
    pub sort_order: Option<String>,
    pub limit: Option<String>,
    pub edit: Option<String>,
}

/// Opens on the current month (UTC, soul's app timezone) unless `all` or a period is asked for.
pub async fn index(Query(mut query): Query<LedgerQuery>) -> laravel::Result<Page> {
    let all = query.all.as_deref().is_some_and(php_boolean);
    if !all && finance::filled(&query.from).is_none() && finance::filled(&query.to).is_none() {
        let now = laravel::now();
        query.from = Some(now.first_of_month()?.format("%Y-%m-%d"));
        query.to = Some(now.last_of_month()?.format("%Y-%m-%d"));
    }
    let limit = query.limit.as_deref().map_or(PER_PAGE, |limit| per_page(Some(limit)));
    let filters = TransactionFilters {
        kind: query.kind.clone(),
        search: query.search.clone(),
        tag: query.tag.clone(),
        from: query.from.clone(),
        to: query.to.clone(),
        sort_by: query.sort_by.clone(),
        sort_order: query.sort_order.clone(),
    };

    let page = finance::query(&filters).paginate(limit).await?;
    let editing = match finance::filled(&query.edit).and_then(|id| id.parse::<Uuid>().ok()) {
        Some(id) => Transaction::active()
            .with(Transaction::tags)
            .filter(Transaction::id.eq(id))
            .first()
            .await?
            .map(TransactionJson::from),
        None => None,
    };
    let listing = Listing::from(page);

    Ok(inertia::render(
        "finance/index",
        props! {
            transactions => listing.transactions,
            pagination => listing.pagination,
            summary => finance::summary().await?,
            period => finance::period_totals(&filters).await?,
            filters => present_filters(&query),
            allTags => tags::options(true).await?,
            editing => editing,
        },
    ))
}

/// Like `$request->only([...])`: only the filters the request has.
fn present_filters(query: &LedgerQuery) -> Value {
    let present = [
        ("type", &query.kind),
        ("search", &query.search),
        ("tag", &query.tag),
        ("from", &query.from),
        ("to", &query.to),
        ("all", &query.all),
    ];

    Value::Object(
        present
            .into_iter()
            .filter_map(|(key, value)| value.clone().map(|value| (key.to_owned(), Value::String(value))))
            .collect::<Map<_, _>>(),
    )
}

pub async fn create() -> laravel::Result<Redirect> {
    Ok(redirect!(index, new = 1))
}

pub async fn store(Valid(input): Valid<StoreTransaction>) -> laravel::Result<Redirect> {
    finance::create(input).await?;

    Ok(Redirect::back().with("success", "Transaction added."))
}

pub async fn show(transaction: Transaction) -> laravel::Result<Redirect> {
    let transaction = transaction.untrashed()?;

    Ok(redirect!(index, edit = transaction.id.to_string()))
}

pub async fn edit(transaction: Transaction) -> laravel::Result<Redirect> {
    let transaction = transaction.untrashed()?;

    Ok(redirect!(index, edit = transaction.id.to_string()))
}

pub async fn update(transaction: Transaction, Valid(input): Valid<UpdateTransaction>) -> laravel::Result<Redirect> {
    finance::update(transaction.untrashed()?, input).await?;

    Ok(Redirect::back().with("success", "Transaction saved."))
}

pub async fn destroy(transaction: Transaction) -> laravel::Result<Redirect> {
    finance::delete(transaction.untrashed()?).await?;

    Ok(Redirect::back().with("success", "Transaction deleted."))
}
