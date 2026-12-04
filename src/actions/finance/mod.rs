//! soul's `App\Actions\Finance\*` and the validation its two finance controllers share
//! (inventory §4). Every write recalculates `metadata.finance_summary` before it returns.

use std::collections::BTreeSet;

use laravel::db::Builder;
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::str::Uuid;
use serde::Serialize;
use serde_json::Value;

use crate::actions::tags::PivotedTag;
use crate::models::{Metadata, Tag, Transaction};
use crate::rules::{PhpDate, parse_php_date};
use crate::support::listing::Pagination;

const SUMMARY: &str = "finance_summary";

#[laravel::input]
#[validate(anyone)]
pub struct StoreTransaction {
    #[serde(rename = "type")]
    #[validate(required, one_of("income", "expense"))]
    pub kind: String,
    #[validate(required, min_value(1))]
    pub amount: i64,
    #[validate(max_length(1000))]
    pub description: Option<String>,
    #[validate(PhpDate)]
    pub transaction_date: Option<String>,
    #[validate(each(exists(Tag::id)))]
    pub tag_ids: Option<Vec<Uuid>>,
}

/// Every field is nullable: null or missing keeps the current value, and `tag_ids` (even
/// an empty list) replaces the transaction's tags.
#[laravel::input]
#[validate(anyone)]
pub struct UpdateTransaction {
    #[serde(rename = "type")]
    #[validate(one_of("income", "expense"))]
    pub kind: Option<String>,
    #[validate(min_value(1))]
    pub amount: Option<i64>,
    #[validate(max_length(1000))]
    pub description: Option<String>,
    #[validate(PhpDate)]
    pub transaction_date: Option<String>,
    #[validate(each(exists(Tag::id)))]
    pub tag_ids: Option<Vec<Uuid>>,
}

/// soul's `GetTransactions` query string.
#[derive(Debug, Default)]
pub struct TransactionFilters {
    pub kind: Option<String>,
    pub search: Option<String>,
    pub tag: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub sort_by: Option<String>,
    pub sort_order: Option<String>,
}

/// A transaction's columns and its tags, as soul's `$transaction->load('tags')->toArray()`.
#[derive(Debug, Serialize)]
pub struct TransactionJson {
    #[serde(flatten)]
    pub transaction: Transaction,
    pub tags: Vec<PivotedTag>,
}

impl From<Transaction> for TransactionJson {
    fn from(transaction: Transaction) -> Self {
        let tags = transaction
            .tags
            .try_loaded()
            .map(|tags| {
                tags.iter()
                    .map(|tag| PivotedTag::new(tag.model.clone(), transaction.id))
                    .collect()
            })
            .unwrap_or_default();

        Self {
            transaction: transaction.without_relations(),
            tags,
        }
    }
}

/// `data` of soul's list responses.
#[derive(Debug, Serialize)]
pub struct Listing {
    pub transactions: Vec<TransactionJson>,
    pub pagination: Pagination,
}

impl From<Paginator<Transaction>> for Listing {
    fn from(page: Paginator<Transaction>) -> Self {
        let pagination = Pagination::from(&page);
        let transactions = page.into_items().into_iter().map(TransactionJson::from).collect();

        Self {
            transactions,
            pagination,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Summary {
    pub total_income: i64,
    pub total_expense: i64,
    pub balance: i64,
}

/// Income and expense of the filtered period, whatever the `type` tab says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PeriodTotals {
    pub income: i64,
    pub expense: i64,
    pub count: u64,
}

/// soul's `GetTransactions`: live transactions with their tags.
pub fn query(filters: &TransactionFilters) -> Builder<Transaction> {
    let mut query = in_period(Transaction::active().with(Transaction::tags), filters);
    if let Some(kind) = filters
        .kind
        .as_deref()
        .filter(|kind| matches!(*kind, "income" | "expense"))
    {
        query = query.filter(Transaction::kind.eq(kind));
    }
    if let Some(search) = filled(&filters.search) {
        query = query.filter(Transaction::description.like(format!("%{}%", search.to_lowercase())));
    }

    let ascending = filters
        .sort_order
        .as_deref()
        .is_some_and(|order| order.eq_ignore_ascii_case("asc"));
    sorted(
        query,
        filters.sort_by.as_deref().unwrap_or("transaction_date"),
        ascending,
    )
}

/// `sort_by` is one of `transaction_date`, `amount`, `created_at` and `updated_at`; anything
/// else sorts by `transaction_date desc`. Ties keep the sort's direction on `created_at, id`.
fn sorted(query: Builder<Transaction>, sort_by: &str, ascending: bool) -> Builder<Transaction> {
    let query = match (sort_by, ascending) {
        ("transaction_date", true) => query.order_by(Transaction::transaction_date),
        ("amount", true) => query.order_by(Transaction::amount),
        ("amount", false) => query.order_by(Transaction::amount.desc()),
        ("created_at", true) => query.order_by(Transaction::created_at),
        ("created_at", false) => query.order_by(Transaction::created_at.desc()),
        ("updated_at", true) => query.order_by(Transaction::updated_at),
        ("updated_at", false) => query.order_by(Transaction::updated_at.desc()),
        _ => {
            return query
                .order_by(Transaction::transaction_date.desc())
                .order_by(Transaction::created_at.desc())
                .order_by(Transaction::id.desc());
        }
    };

    if ascending {
        query.order_by(Transaction::created_at).order_by(Transaction::id)
    } else {
        query
            .order_by(Transaction::created_at.desc())
            .order_by(Transaction::id.desc())
    }
}

/// `from` and `to` compare whole days (`whereDate`), so `to` includes its own day; `tag`
/// keeps transactions carrying that tag.
fn in_period(mut query: Builder<Transaction>, filters: &TransactionFilters) -> Builder<Transaction> {
    if let Some(from) = filled(&filters.from) {
        query = query.filter(Transaction::transaction_date.date().ge(from.to_owned()));
    }
    if let Some(to) = filled(&filters.to) {
        query = query.filter(Transaction::transaction_date.date().le(to.to_owned()));
    }
    if let Some(tag) = filled(&filters.tag) {
        let tag_id: Vec<Uuid> = tag.parse().into_iter().collect();
        query = query.has_where(Transaction::tags, Tag::id.is_in(tag_id));
    }

    query
}

/// The ledger's period totals. Unlike the list, soul matches `search` as typed here.
pub async fn period_totals(filters: &TransactionFilters) -> laravel::Result<PeriodTotals> {
    let period = || {
        let query = in_period(Transaction::active(), filters);
        match filled(&filters.search) {
            Some(search) => query.filter(Transaction::description.like(format!("%{search}%"))),
            None => query,
        }
    };

    Ok(PeriodTotals {
        income: period()
            .filter(Transaction::kind.eq("income"))
            .sum(Transaction::amount)
            .await?
            .unwrap_or(0),
        expense: period()
            .filter(Transaction::kind.eq("expense"))
            .sum(Transaction::amount)
            .await?
            .unwrap_or(0),
        count: period().count().await?,
    })
}

/// soul's `GetSummary`: the stored all-time totals, recalculated when the row is missing.
pub async fn summary() -> laravel::Result<Summary> {
    let Some(row) = summary_row().await? else {
        return recalculate_summary().await;
    };
    let total = |key: &str| php_int(row.data.get(key));

    Ok(Summary {
        total_income: total("total_income"),
        total_expense: total("total_expense"),
        balance: total("balance"),
    })
}

/// soul's `RecalculateFinanceSummary`: sums the live transactions into `metadata.finance_summary`.
pub async fn recalculate_summary() -> laravel::Result<Summary> {
    let total = |kind: &'static str| {
        Transaction::active()
            .filter(Transaction::kind.eq(kind))
            .sum(Transaction::amount)
    };
    let total_income: i64 = total("income").await?.unwrap_or(0);
    let total_expense: i64 = total("expense").await?.unwrap_or(0);
    let summary = Summary {
        total_income,
        total_expense,
        balance: total_income - total_expense,
    };

    let data = serde_json::to_value(summary)?;
    match summary_row().await? {
        Some(mut row) => update!(row { data: data }).await?,
        None => {
            create!(Metadata {
                name: SUMMARY,
                data: data,
            })
            .await?;
        }
    }

    Ok(summary)
}

async fn summary_row() -> laravel::Result<Option<Metadata>> {
    Metadata::query().filter(Metadata::name.eq(SUMMARY)).first().await
}

/// A transaction with its tags, trashed or not.
pub async fn fresh(transaction_id: Uuid) -> laravel::Result<Transaction> {
    Transaction::query()
        .with(Transaction::tags)
        .find_or_fail(transaction_id)
        .await
}

/// soul's `CreateTransaction`: `transaction_date` defaults to now.
pub async fn create(input: StoreTransaction) -> laravel::Result<Transaction> {
    let transaction_date = input
        .transaction_date
        .as_deref()
        .and_then(parse_php_date)
        .unwrap_or_else(|| laravel::now().timestamp());

    let transaction = create!(Transaction {
        kind: input.kind,
        amount: input.amount,
        description: input.description,
        transaction_date: transaction_date,
    })
    .await?;
    if let Some(tag_ids) = input.tag_ids {
        sync_tags(&transaction, tag_ids).await?;
    }

    recalculate_summary().await?;
    fresh(transaction.id).await
}

/// soul's `UpdateTransaction`. Like Eloquent, the model update skips the query (and keeps
/// `updated_at`) when no value changes.
pub async fn update(mut transaction: Transaction, input: UpdateTransaction) -> laravel::Result<Transaction> {
    let mut changes = transaction.update();
    if let Some(kind) = input.kind {
        changes = changes.kind(kind);
    }
    if let Some(amount) = input.amount {
        changes = changes.amount(amount);
    }
    if let Some(description) = input.description {
        changes = changes.description(Some(description));
    }
    if let Some(transaction_date) = input.transaction_date.as_deref().and_then(parse_php_date) {
        changes = changes.transaction_date(transaction_date);
    }
    changes.await?;
    if let Some(tag_ids) = input.tag_ids {
        sync_tags(&transaction, tag_ids).await?;
    }

    recalculate_summary().await?;
    fresh(transaction.id).await
}

/// soul's `DeleteTransaction`: a soft delete; tags stay for a restore.
pub async fn delete(mut transaction: Transaction) -> laravel::Result<()> {
    transaction.soft_delete().await?;
    recalculate_summary().await?;

    Ok(())
}

/// soul's `RestoreTransaction`: only a trashed transaction can be restored, anything else is a 404.
pub async fn restore(transaction_id: &str) -> laravel::Result<Transaction> {
    let Ok(id) = transaction_id.parse::<Uuid>() else {
        return Err(laravel::abort(404));
    };
    let mut transaction = Transaction::only_trashed()
        .filter(Transaction::id.eq(id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    transaction.restore().await?;
    recalculate_summary().await?;
    fresh(id).await
}

async fn sync_tags(transaction: &Transaction, tag_ids: Vec<Uuid>) -> laravel::Result<()> {
    let tag_ids: BTreeSet<Uuid> = tag_ids.into_iter().collect();
    transaction.tags().sync(tag_ids.into_iter().collect::<Vec<_>>()).await?;

    Ok(())
}

/// The query string value when it isn't blank, like PHP's `$request->filled()`.
pub fn filled(value: &Option<String>) -> Option<&str> {
    value.as_deref().filter(|value| !value.trim().is_empty())
}

/// PHP's `(int)` cast of a decoded JSON value.
fn php_int(value: Option<&Value>) -> i64 {
    match value {
        Some(Value::Number(number)) => number
            .as_i64()
            .or_else(|| number.as_f64().map(|float| float as i64))
            .unwrap_or(0),
        Some(Value::String(text)) => text.trim().parse::<f64>().map_or(0, |float| float as i64),
        Some(Value::Bool(true)) => 1,
        _ => 0,
    }
}
