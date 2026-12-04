//! soul's `tests/Feature/DashboardTest.php` plus the rest of the dashboard props (inventory §10).

use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

use app::models::{ApiKey, File, Note, Tag, Transaction, User};

fn at(value: &str) -> Timestamp {
    value.parse().expect("a test timestamp")
}

async fn tx(kind: &str, amount: i64, date: &str) -> laravel::Result<Transaction> {
    create!(Transaction {
        kind: kind,
        amount: amount,
        description: format!("{kind} {amount}"),
        transaction_date: at(date),
    })
    .await
}

async fn file(size: i64) -> laravel::Result<File> {
    create!(File {
        original_name: "a.txt",
        filename: "a.txt",
        mime_type: "text/plain",
        size: size,
        s3_key: "note/a.txt",
        s3_location: "bucket",
        s3_bucket: "bucket",
        s3_region: "us-east-1",
        related_type: "note",
        related_id: laravel::str::Uuid::nil(),
    })
    .await
}

async fn api_key(user: &User, name: &str, revoked: bool) -> laravel::Result<ApiKey> {
    let key = create!(ApiKey {
        user_id: user.id,
        name: name,
        key: name,
        key_prefix: "prefix",
    })
    .await?;
    if revoked {
        ApiKey::query()
            .filter(ApiKey::id.eq(key.id))
            .update()
            .revoked_at(Some(laravel::now()))
            .await?;
    }
    Ok(key)
}

#[laravel::test]
async fn guests_are_redirected_to_the_login_page(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn authenticated_users_can_visit_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard");
    Ok(())
}

#[laravel::test]
async fn the_dashboard_shows_the_latest_notes_and_transactions(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    for _ in 0..7 {
        Note::factory().create().await?;
    }
    let tag = create!(Tag::factory() { name: "Coffee", color: "#ff0000" }).await?;
    let newest = Note::factory().create().await?;
    newest.tags().attach(&tag).await?;
    Note::query()
        .filter(Note::id.eq(newest.id))
        .update()
        .updated_at(laravel::now().plus(1.minute()))
        .await?;
    create!(Transaction {
        kind: "expense",
        amount: 5_000,
        description: "Coffee",
        transaction_date: laravel::now(),
    })
    .await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("recentNotes", 5)
        .has("recentNotes.0.tags")
        .equals("recentNotes.0.id", newest.id.to_string())
        .equals("recentNotes.0.tags.0.name", "Coffee")
        .equals("recentNotes.0.tags.0.color", "#ff0000")
        .first("recentNotes", |note| {
            note.has("id")
                .has("name")
                .has("description")
                .has("is_pinned")
                .has("is_public")
                .has("updated_at")
                .has("tags")
        })
        .has_count("recentTransactions", 1)
        .equals("recentTransactions.0.description", "Coffee")
        .first("recentTransactions", |transaction| {
            transaction
                .has("id")
                .equals("type", "expense")
                .equals("amount", 5_000)
                .has("description")
                .has("transaction_date")
        });
    Ok(())
}

#[laravel::test]
async fn the_dashboard_sums_notes_money_storage_and_keys(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-10-15T12:00:00Z"));
    let user = User::factory().create().await?;

    // Notes: created today, two days ago, and before the 7-day window; one trashed.
    create!(Note::factory() { is_public: true, is_favorite: true }).await?;
    create!(Note::factory() { is_public: false, created_at: at("2026-10-13T08:00:00Z") }).await?;
    create!(Note::factory() { is_public: false, created_at: at("2026-10-01T08:00:00Z") }).await?;
    let mut trashed = create!(Note::factory() { is_public: true }).await?;
    trashed.soft_delete().await?;

    // This month, last month, and a trashed one that never counts.
    tx("income", 300_000, "2026-10-02T00:00:00Z").await?;
    tx("expense", 60_000, "2026-10-14T00:00:00Z").await?;
    tx("expense", 40_000, "2026-10-31T23:00:00Z").await?;
    tx("income", 200_000, "2026-09-10T00:00:00Z").await?;
    tx("expense", 80_000, "2026-09-30T23:59:59Z").await?;
    let mut gone = tx("expense", 999_999, "2026-10-03T00:00:00Z").await?;
    gone.soft_delete().await?;

    file(1_000).await?;
    file(2_500).await?;
    api_key(&user, "a", false).await?;
    api_key(&user, "b", false).await?;
    api_key(&User::factory().create().await?, "c", true).await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("notesData.chart", json!([0, 0, 0, 0, 1, 0, 1]))
        .equals("notesData.public", 1)
        .equals("notesData.favorite", 1)
        .equals("notesData.deleted", 1)
        .equals("notesData.total", 3)
        .equals("thisMonth.transactions", 3)
        .equals("thisMonth.income", 300_000)
        .equals("thisMonth.expense", 100_000)
        .equals("thisMonth.income_change", 50)
        .equals("thisMonth.expense_change", 25)
        .equals("storage", json!({ "files": 2, "bytes": 3_500 }))
        .equals("apiKeys", json!({ "active": 2, "revoked": 1 }))
        .equals("finance.total_income", 500_000)
        .equals("finance.total_expense", 180_000)
        .equals("finance.balance", 320_000);
    Ok(())
}

#[laravel::test]
async fn month_changes_are_null_without_last_month(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-01-15T12:00:00Z"));
    let user = User::factory().create().await?;
    tx("income", 10_000, "2026-01-02T00:00:00Z").await?;
    tx("expense", 3_000, "2025-12-31T10:00:00Z").await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("thisMonth.transactions", 1)
        .equals("thisMonth.income_change", serde_json::Value::Null)
        .equals("thisMonth.expense", 0)
        .equals("thisMonth.expense_change", -100)
        .equals("storage.bytes", 0);
    Ok(())
}
