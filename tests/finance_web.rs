//! soul's `LedgerTest.php` and the finance case of `RegressionTest.php`: the Inertia ledger.

use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

use app::models::{Metadata, Tag, Transaction, User};
use app::rules::parse_php_date;

mod support;

use support::url;

async fn tx(kind: &str, amount: i64, date: &str) -> laravel::Result<Transaction> {
    create!(Transaction {
        kind: kind,
        amount: amount,
        description: format!("{kind} {amount}"),
        transaction_date: parse_php_date(date).expect("a test date"),
    })
    .await
}

fn utc(at: &str) -> Timestamp {
    format!("{at}Z").parse().expect("a test timestamp")
}

#[laravel::test]
async fn the_ledger_totals_the_selected_period(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    tx("income", 300_000, "2026-10-02").await?;
    tx("expense", 50_000, "2026-10-20").await?;
    tx("expense", 999, "2026-09-30").await?;
    create!(Tag { tag: "b", name: "Beta" }).await?;
    create!(Tag {
        tag: "a",
        name: "Alpha"
    })
    .await?;

    app.get("/finance?from=2026-10-01&to=2026-10-31")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("finance/index")
        .has_count("transactions", 2)
        .equals("period.income", 300_000)
        .equals("period.expense", 50_000)
        .equals("period.count", 2)
        .equals("summary.balance", 300_000 - 50_000 - 999)
        .equals("pagination.limit", 50)
        .equals("pagination.total", 2)
        .equals("filters", json!({ "from": "2026-10-01", "to": "2026-10-31" }))
        .equals("editing", serde_json::Value::Null)
        .has_count("allTags", 2)
        .equals("allTags.0.name", "Alpha");
    Ok(())
}

#[laravel::test]
async fn the_period_totals_ignore_the_type_tab(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    tx("income", 300_000, "2026-10-02").await?;
    tx("expense", 50_000, "2026-10-20").await?;

    app.get("/finance?from=2026-10-01&to=2026-10-31&type=expense&search=EXPENSE")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("transactions", 1)
        .equals("transactions.0.type", "expense")
        .equals("period.income", 0)
        .equals("period.expense", 50_000)
        .equals("period.count", 1)
        .equals("filters.type", "expense")
        .equals("filters.search", "EXPENSE");
    Ok(())
}

#[laravel::test]
async fn the_ledger_opens_a_transaction_for_editing_from_the_query(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let transaction = tx("expense", 12_000, "2026-10-05").await?;
    let tag = Tag::factory().create().await?;
    transaction.tags().attach(&tag).await?;

    app.get(format!("/finance?edit={}", transaction.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("editing.id", transaction.id.to_string())
        .equals("editing.type", "expense")
        .has_count("editing.tags", 1)
        .equals("editing.tags.0.id", tag.id.to_string());
    app.get("/finance?edit=not-a-uuid")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("editing", serde_json::Value::Null);
    Ok(())
}

#[laravel::test]
async fn the_old_create_show_and_edit_pages_open_the_ledger_modal(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let transaction = tx("income", 1_000, "2026-10-05").await?;

    app.get("/finance/create")
        .acting_as(&user)
        .await
        .assert_redirect_to(url("/finance?new=1"));
    app.get(format!("/finance/{}", transaction.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(url(&format!("/finance?edit={}", transaction.id)));
    app.get(format!("/finance/{}/edit", transaction.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(url(&format!("/finance?edit={}", transaction.id)));
    Ok(())
}

/// RegressionTest: `finance show opens the transaction in the ledger edit modal`.
#[laravel::test]
async fn finance_show_opens_the_transaction_in_the_ledger_edit_modal(app: Application) -> laravel::Result<()> {
    let transaction = create!(Transaction {
        kind: "income",
        amount: 5_000,
        transaction_date: laravel::now(),
    })
    .await?;

    app.get(format!("/finance/{}", transaction.id))
        .acting_as(&User::factory().create().await?)
        .await
        .assert_redirect_to(url(&format!("/finance?edit={}", transaction.id)));
    Ok(())
}

#[laravel::test]
async fn a_trashed_transaction_is_not_found_on_the_ledger_routes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut transaction = tx("income", 1_000, "2026-10-05").await?;
    transaction.soft_delete().await?;

    app.get(format!("/finance/{}", transaction.id))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.get(format!("/finance?edit={}", transaction.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("editing", serde_json::Value::Null);
    Ok(())
}

#[laravel::test]
async fn saving_a_transaction_returns_to_the_ledger_view_it_came_from(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let back = url("/finance?from=2026-10-01&to=2026-10-31");

    app.post("/finance")
        .acting_as(&user)
        .from(&back)
        .json(json!({ "type": "expense", "amount": 25_000, "transaction_date": "2026-10-10" }))
        .await
        .assert_redirect_to(&back)
        .assert_session_has("success", "Transaction added.");

    let transaction = Transaction::query().first().await?.expect("a transaction");
    assert_eq!(transaction.amount, 25_000);
    assert_eq!(transaction.transaction_date, utc("2026-10-10T00:00:00"));
    let summary = Metadata::query().first().await?.expect("a summary");
    assert_eq!(summary.data["total_expense"], 25_000);
    Ok(())
}

#[laravel::test]
async fn the_ledger_modal_updates_and_deletes_transactions(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let transaction = tx("expense", 12_000, "2026-10-05").await?;
    let tag = Tag::factory().create().await?;
    transaction.tags().attach(&tag).await?;
    let back = url("/finance");

    app.put(format!("/finance/{}", transaction.id))
        .acting_as(&user)
        .from(&back)
        .json(json!({
            "type": "income",
            "amount": 15_000,
            "description": "",
            "transaction_date": "2026-10-06",
            "tag_ids": [],
        }))
        .await
        .assert_redirect_to(&back)
        .assert_session_has("success", "Transaction saved.");
    let saved = Transaction::find_or_fail(transaction.id).await?;
    assert_eq!((saved.kind.as_str(), saved.amount), ("income", 15_000));
    // A blank description reads as null, which keeps the old one in soul.
    assert_eq!(saved.description.as_deref(), Some("expense 12000"));
    app.assert_database_count("taggable_relations", 0).await;

    app.delete(format!("/finance/{}", transaction.id))
        .acting_as(&user)
        .from(&back)
        .await
        .assert_redirect_to(&back)
        .assert_session_has("success", "Transaction deleted.");
    assert!(Transaction::find_or_fail(transaction.id).await?.is_trashed());
    let summary = Metadata::query().first().await?.expect("a summary");
    assert_eq!(summary.data["total_income"], 0);
    Ok(())
}

#[laravel::test]
async fn an_invalid_transaction_goes_back_with_errors(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/finance")
        .acting_as(&user)
        .from(&url("/finance"))
        .form([("type", "expense"), ("amount", "0")])
        .await
        .assert_redirect_back_with_errors(&["amount"]);
    app.put(format!("/finance/{}", tx("income", 1, "2026-10-01").await?.id))
        .acting_as(&user)
        .from(&url("/finance"))
        .json(json!({ "type": "gift", "amount": 1.5 }))
        .header("X-Inertia", "true")
        .header("Accept", "text/html, application/xhtml+xml")
        .await
        .assert_redirect_back_with_errors(&["type", "amount"]);
    app.assert_database_count("transactions", 1).await;
    Ok(())
}

#[laravel::test]
async fn the_ledger_opens_on_the_current_month_unless_all_time_is_asked_for(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.travel_to(utc("2026-10-15T10:00:00"));
    tx("income", 1_000, "2026-10-02").await?;
    tx("income", 7_000, "2026-08-02").await?;

    app.get("/finance")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("filters.from", "2026-10-01")
        .equals("filters.to", "2026-10-31")
        .has_count("transactions", 1);

    app.get("/finance?all=1")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("transactions", 2)
        .equals("filters", json!({ "all": "1" }));
    Ok(())
}

#[laravel::test]
async fn the_current_month_is_the_utc_month(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    // 06:00 on 1 November in Jakarta is still October in UTC, soul's app timezone.
    app.travel_to(utc("2026-10-31T23:00:00"));

    app.get("/finance")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("filters.from", "2026-10-01")
        .equals("filters.to", "2026-10-31");
    Ok(())
}

#[laravel::test]
async fn the_ledger_includes_transactions_on_the_last_day_of_the_period(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Transaction {
        kind: "expense",
        amount: 4_200,
        description: "late",
        transaction_date: utc("2026-10-31T23:59:59"),
    })
    .await?;

    app.get("/finance?from=2026-10-01&to=2026-10-31")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("transactions", 1)
        .equals("period.expense", 4_200)
        .equals("period.count", 1);
    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) -> laravel::Result<()> {
    app.get("/finance").await.assert_redirect_to(url("/login"));
    Ok(())
}
