//! The numbers on soul's dashboard (`Web\DashboardController`, inventory §10). Months are UTC
//! calendar months, soul's app timezone.

use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::{Timestamp, ZonedDateTime};
use serde::Serialize;

use crate::models::{ApiKey, File, Note, Transaction};

#[derive(Debug, Serialize)]
pub struct NotesData {
    /// Notes created per day, oldest first, ending today.
    pub chart: Vec<u64>,
    pub public: u64,
    pub favorite: u64,
    pub deleted: u64,
    pub total: u64,
}

#[derive(Debug, Serialize)]
pub struct ThisMonth {
    pub transactions: u64,
    pub income: i64,
    pub expense: i64,
    /// Percent change from last month, `None` when last month had nothing to compare with.
    pub income_change: Option<i64>,
    pub expense_change: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct Storage {
    pub files: u64,
    pub bytes: i64,
}

#[derive(Debug, Serialize)]
pub struct ApiKeyCounts {
    pub active: u64,
    pub revoked: u64,
}

#[derive(Debug, Serialize)]
pub struct RecentNote {
    pub id: Uuid,
    pub name: Option<String>,
    pub description: Option<String>,
    pub is_pinned: bool,
    pub is_public: bool,
    pub updated_at: Timestamp,
    pub tags: Vec<NoteTag>,
}

#[derive(Debug, Serialize)]
pub struct NoteTag {
    pub id: Uuid,
    pub name: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RecentTransaction {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub kind: String,
    pub amount: i64,
    pub description: Option<String>,
    pub transaction_date: Timestamp,
}

pub async fn notes() -> laravel::Result<NotesData> {
    let today = laravel::time::today();
    let mut chart = Vec::with_capacity(7);
    for days_ago in (0..7).rev() {
        let day = today.checked_sub(days_ago.days())?.strftime("%Y-%m-%d").to_string();
        chart.push(Note::active().filter(Note::created_at.date().eq(day)).count().await?);
    }

    Ok(NotesData {
        chart,
        public: Note::active().filter(Note::is_public.eq(true)).count().await?,
        favorite: Note::active().filter(Note::is_favorite.eq(true)).count().await?,
        deleted: Note::only_trashed().count().await?,
        total: Note::active().count().await?,
    })
}

pub async fn this_month() -> laravel::Result<ThisMonth> {
    let start = laravel::now().first_of_month()?;
    let day = |at: &ZonedDateTime| at.strftime("%Y-%m-%d").to_string();
    let this_month = (day(&start), day(&start.plus(1.month())));
    let last_month = (day(&start.minus(1.month())), day(&start));
    let income = month_total("income", &this_month).await?;
    let expense = month_total("expense", &this_month).await?;

    Ok(ThisMonth {
        transactions: in_month(&this_month).count().await?,
        income,
        expense,
        income_change: change(income, month_total("income", &last_month).await?),
        expense_change: change(expense, month_total("expense", &last_month).await?),
    })
}

pub async fn storage() -> laravel::Result<Storage> {
    Ok(Storage {
        files: File::query().count().await?,
        bytes: File::query().sum(File::size).await?.unwrap_or(0),
    })
}

/// Across every user, like soul.
pub async fn api_keys() -> laravel::Result<ApiKeyCounts> {
    Ok(ApiKeyCounts {
        active: ApiKey::query().filter(ApiKey::revoked_at.is_null()).count().await?,
        revoked: ApiKey::query().filter(ApiKey::revoked_at.is_not_null()).count().await?,
    })
}

pub async fn recent_notes() -> laravel::Result<Vec<RecentNote>> {
    let notes = Note::active()
        .with(Note::tags)
        .order_by(Note::updated_at.desc())
        .order_by(Note::id.desc())
        .limit(5)
        .get()
        .await?;

    Ok(notes
        .into_iter()
        .map(|note| RecentNote {
            tags: note
                .tags
                .try_loaded()
                .map(|tags| {
                    tags.iter()
                        .map(|tag| NoteTag {
                            id: tag.id,
                            name: tag.name.clone(),
                            color: tag.color.clone(),
                        })
                        .collect()
                })
                .unwrap_or_default(),
            id: note.id,
            name: note.name,
            description: note.description,
            is_pinned: note.is_pinned,
            is_public: note.is_public,
            updated_at: note.updated_at,
        })
        .collect())
}

pub async fn recent_transactions() -> laravel::Result<Vec<RecentTransaction>> {
    let transactions = Transaction::active()
        .order_by(Transaction::transaction_date.desc())
        .order_by(Transaction::created_at.desc())
        .order_by(Transaction::id.desc())
        .limit(5)
        .get()
        .await?;

    Ok(transactions
        .into_iter()
        .map(|transaction| RecentTransaction {
            id: transaction.id,
            kind: transaction.kind,
            amount: transaction.amount,
            description: transaction.description,
            transaction_date: transaction.transaction_date,
        })
        .collect())
}

/// `[first day, first day of the next month)` as `Y-m-d`.
type Month = (String, String);

fn in_month((start, end): &Month) -> laravel::db::Builder<Transaction> {
    Transaction::active()
        .filter(Transaction::transaction_date.date().ge(start.as_str()))
        .filter(Transaction::transaction_date.date().lt(end.as_str()))
}

async fn month_total(kind: &str, month: &Month) -> laravel::Result<i64> {
    Ok(in_month(month)
        .filter(Transaction::kind.eq(kind))
        .sum(Transaction::amount)
        .await?
        .unwrap_or(0))
}

/// soul's `round((this - last) / last * 100)`.
fn change(this: i64, last: i64) -> Option<i64> {
    (last > 0).then(|| ((this - last) as f64 / last as f64 * 100.0).round() as i64)
}

#[cfg(test)]
mod tests {
    use super::change;

    #[test]
    fn change_rounds_half_away_from_zero_like_php() {
        assert_eq!(change(300, 200), Some(50));
        assert_eq!(change(0, 3), Some(-100));
        assert_eq!(change(1, 8), Some(-88));
        assert_eq!(change(5, 0), None);
    }
}
