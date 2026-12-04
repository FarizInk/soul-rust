//! The JSON contract of every `/api/finance*` route (inventory §4), and the stored summary that
//! every write recalculates.

use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

use app::actions::finance;
use app::jobs::RecalculateFinanceSummaryJob;
use app::models::{Metadata, Tag, Transaction};
use app::rules::parse_php_date;

mod support;

use support::token;

const TRANSACTION_KEYS: [&str; 9] = [
    "id",
    "type",
    "amount",
    "description",
    "transaction_date",
    "created_at",
    "updated_at",
    "deleted_at",
    "tags",
];

fn day(date: &str) -> Timestamp {
    parse_php_date(date).expect("a test date")
}

async fn tx(kind: &str, amount: i64, date: &str) -> laravel::Result<Transaction> {
    create!(Transaction {
        kind: kind,
        amount: amount,
        description: format!("{kind} {amount}"),
        transaction_date: day(date),
    })
    .await
}

async fn stored_summary() -> laravel::Result<serde_json::Value> {
    Ok(Metadata::query()
        .filter(Metadata::name.eq("finance_summary"))
        .first()
        .await?
        .expect("a finance_summary row")
        .data)
}

fn list_structure() -> serde_json::Value {
    json!({
        "success": null,
        "data": {
            "transactions": { "*": TRANSACTION_KEYS },
            "pagination": ["page", "limit", "total", "totalPages"],
        },
    })
}

#[laravel::test]
async fn lists_transactions_with_tags_and_pagination(app: Application) -> laravel::Result<()> {
    let tagged = tx("income", 300_000, "2026-10-02").await?;
    tx("expense", 50_000, "2026-10-20").await?;
    let tag = Tag::factory().create().await?;
    tagged.tags().attach(&tag).await?;

    app.get("/api/finance/transactions")
        .token(&token().await?)
        .await
        .assert_ok()
        .assert_json_path("success", true)
        .assert_json_structure(list_structure())
        .assert_json_count_at("data.transactions", 2)
        .assert_json_path("data.transactions.0.type", "expense")
        .assert_json_path("data.transactions.0.amount", 50_000)
        .assert_json_path("data.transactions.0.transaction_date", "2026-10-20T00:00:00Z")
        .assert_json_path("data.transactions.1.tags.0.id", tag.id.to_string())
        .assert_json_path("data.transactions.1.tags.0.pivot.related_id", tagged.id.to_string())
        .assert_json_path("data.transactions.1.tags.0.pivot.tag_id", tag.id.to_string())
        .assert_json_path("data.pagination.page", 1)
        .assert_json_path("data.pagination.limit", 10)
        .assert_json_path("data.pagination.total", 2)
        .assert_json_path("data.pagination.totalPages", 1);
    Ok(())
}

#[laravel::test]
async fn the_list_filters_by_type_search_tag_and_inclusive_dates(app: Application) -> laravel::Result<()> {
    let token = token().await?;
    let salary = tx("income", 300_000, "2026-10-02").await?;
    tx("expense", 50_000, "2026-10-31").await?;
    tx("expense", 999, "2026-09-30").await?;
    let tag = Tag::factory().create().await?;
    salary.tags().attach(&tag).await?;

    let count = async |query: &str| {
        app.get(format!("/api/finance/transactions?{query}"))
            .token(&token)
            .await
            .assert_ok()
            .json()["data"]["pagination"]["total"]
            .clone()
    };

    assert_eq!(count("type=income").await, 1);
    assert_eq!(count("type=bogus").await, 3);
    assert_eq!(count("search=EXPENSE").await, 2);
    assert_eq!(count(&format!("tag={}", tag.id)).await, 1);
    assert_eq!(count("tag=not-a-uuid").await, 0);
    assert_eq!(count("from=2026-10-01&to=2026-10-31").await, 2);
    assert_eq!(count("from=2026-10-31").await, 1);
    assert_eq!(count("to=2026-09-30").await, 1);
    Ok(())
}

#[laravel::test]
async fn the_list_sorts_and_limits(app: Application) -> laravel::Result<()> {
    let token = token().await?;
    tx("expense", 3_000, "2026-10-01").await?;
    tx("expense", 1_000, "2026-10-03").await?;
    tx("expense", 2_000, "2026-10-02").await?;

    let amounts = async |query: &str| {
        let response = app
            .get(format!("/api/finance/transactions?{query}"))
            .token(&token)
            .await;
        response.json()["data"]["transactions"]
            .as_array()
            .expect("transactions")
            .iter()
            .map(|transaction| transaction["amount"].as_i64().expect("amount"))
            .collect::<Vec<_>>()
    };

    assert_eq!(amounts("").await, [1_000, 2_000, 3_000]);
    assert_eq!(amounts("sort_order=asc").await, [3_000, 2_000, 1_000]);
    assert_eq!(amounts("sort_by=amount&sort_order=ASC").await, [1_000, 2_000, 3_000]);
    assert_eq!(amounts("sort_by=amount").await, [3_000, 2_000, 1_000]);
    assert_eq!(
        amounts("sort_by=description&sort_order=asc").await,
        [1_000, 2_000, 3_000]
    );
    assert_eq!(amounts("limit=2&page=2").await, [3_000]);
    Ok(())
}

#[laravel::test]
async fn can_create_a_transaction_and_the_summary_follows(app: Application) -> laravel::Result<()> {
    let work = Tag::factory().create().await?;
    let food = Tag::factory().create().await?;

    let response = app
        .post("/api/finance/transactions")
        .token(&token().await?)
        .json(json!({
            "type": "expense",
            "amount": 25_000,
            "description": "Lunch",
            "transaction_date": "2026-10-10",
            "tag_ids": [work.id, food.id, work.id],
        }))
        .await;

    response
        .assert_created()
        .assert_json_path("success", true)
        .assert_json_structure(json!({ "data": TRANSACTION_KEYS }))
        .assert_json_path("data.type", "expense")
        .assert_json_path("data.amount", 25_000)
        .assert_json_path("data.description", "Lunch")
        .assert_json_path("data.transaction_date", "2026-10-10T00:00:00Z")
        .assert_json_count_at("data.tags", 2);
    assert_eq!(
        stored_summary().await?,
        json!({ "total_income": 0, "total_expense": 25_000, "balance": -25_000 })
    );
    app.assert_database_has(
        "taggable_relations",
        json!({ "tag_id": work.id, "related_type": "transaction" }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn a_new_transaction_is_dated_now_by_default(app: Application) -> laravel::Result<()> {
    app.freeze_second();

    let response = app
        .post("/api/finance/transactions")
        .token(&token().await?)
        .json(json!({ "type": "income", "amount": "1500" }))
        .await;
    response.assert_created();

    let date: Timestamp = response.json()["data"]["transaction_date"]
        .as_str()
        .expect("a date")
        .parse()?;
    assert_eq!(date, laravel::now().timestamp());
    assert_eq!(response.json()["data"]["amount"], 1500);
    assert_eq!(response.json()["data"]["tags"], json!([]));
    Ok(())
}

#[laravel::test]
async fn creating_validates_like_soul(app: Application) -> laravel::Result<()> {
    let token = token().await?;

    app.post("/api/finance/transactions")
        .token(&token)
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_json_path("errors.type.0", "The type field is required.")
        .assert_json_path("errors.amount.0", "The amount field is required.");
    app.post("/api/finance/transactions")
        .token(&token)
        .json(json!({
            "type": "gift",
            "amount": 0,
            "description": "x".repeat(1001),
            "transaction_date": "someday",
            "tag_ids": [laravel::str::Uuid::max()],
        }))
        .await
        .assert_unprocessable()
        .assert_json_path("errors.type.0", "The selected type is invalid.")
        .assert_json_path("errors.amount.0", "The amount field must be at least 1.")
        .assert_json_path(
            "errors.description.0",
            "The description field must not be greater than 1000 characters.",
        )
        .assert_json_path(
            "errors.transaction_date.0",
            "The transaction date field must be a valid date.",
        )
        .assert_invalid(&["tag_ids.0"]);
    app.post("/api/finance/transactions")
        .token(&token)
        .json(json!({ "type": "income", "amount": 1.5 }))
        .await
        .assert_unprocessable()
        .assert_json_path("errors.amount.0", "The amount field must be an integer.");
    app.assert_database_count("transactions", 0).await;
    Ok(())
}

#[laravel::test]
async fn can_show_a_transaction(app: Application) -> laravel::Result<()> {
    let token = token().await?;
    let transaction = tx("income", 5_000, "2026-10-05").await?;
    let tag = Tag::factory().create().await?;
    transaction.tags().attach(&tag).await?;

    app.get(format!("/api/finance/transactions/{}", transaction.id))
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("success", true)
        .assert_json_structure(json!({ "data": TRANSACTION_KEYS }))
        .assert_json_path("data.id", transaction.id.to_string())
        .assert_json_path("data.tags.0.pivot.tag_id", tag.id.to_string());
    app.get(format!("/api/finance/transactions/{}", laravel::str::Uuid::max()))
        .token(&token)
        .header("Accept", "application/json")
        .await
        .assert_not_found()
        .assert_json_path("message", "Not Found");
    Ok(())
}

#[laravel::test]
async fn a_trashed_transaction_is_not_found(app: Application) -> laravel::Result<()> {
    let token = token().await?;
    let mut transaction = tx("income", 5_000, "2026-10-05").await?;
    transaction.soft_delete().await?;
    let path = format!("/api/finance/transactions/{}", transaction.id);

    app.get(&path).token(&token).await.assert_not_found();
    app.put(&path)
        .token(&token)
        .json(json!({ "amount": 1 }))
        .await
        .assert_not_found();
    app.delete(&path).token(&token).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn updating_keeps_missing_and_null_fields(app: Application) -> laravel::Result<()> {
    let token = token().await?;
    let transaction = tx("expense", 12_000, "2026-10-05").await?;
    let tag = Tag::factory().create().await?;
    transaction.tags().attach(&tag).await?;

    app.put(format!("/api/finance/transactions/{}", transaction.id))
        .token(&token)
        .json(json!({ "amount": 15_000, "description": null, "type": null, "tag_ids": null }))
        .await
        .assert_ok()
        .assert_json_path("success", true)
        .assert_json_structure(json!({ "data": TRANSACTION_KEYS }))
        .assert_json_path("data.amount", 15_000)
        .assert_json_path("data.type", "expense")
        .assert_json_path("data.description", "expense 12000")
        .assert_json_path("data.transaction_date", "2026-10-05T00:00:00Z")
        .assert_json_count_at("data.tags", 1);
    assert_eq!(stored_summary().await?["total_expense"], 15_000);

    app.patch(format!("/api/finance/transactions/{}", transaction.id))
        .token(&token)
        .json(json!({ "type": "income", "transaction_date": "2026-11-01T08:30:00Z" }))
        .await
        .assert_ok()
        .assert_json_path("data.type", "income")
        .assert_json_path("data.amount", 15_000)
        .assert_json_path("data.transaction_date", "2026-11-01T08:30:00Z");
    assert_eq!(
        stored_summary().await?,
        json!({ "total_income": 15_000, "total_expense": 0, "balance": 15_000 })
    );
    Ok(())
}

#[laravel::test]
async fn tag_ids_replace_the_transaction_tags(app: Application) -> laravel::Result<()> {
    let token = token().await?;
    let transaction = tx("expense", 12_000, "2026-10-05").await?;
    let old = Tag::factory().create().await?;
    let new = Tag::factory().create().await?;
    transaction.tags().attach(&old).await?;
    let note = app::models::Note::factory().create().await?;
    note.tags().attach(&old).await?;

    app.put(format!("/api/finance/transactions/{}", transaction.id))
        .token(&token)
        .json(json!({ "tag_ids": [new.id] }))
        .await
        .assert_ok()
        .assert_json_count_at("data.tags", 1)
        .assert_json_path("data.tags.0.id", new.id.to_string());

    app.put(format!("/api/finance/transactions/{}", transaction.id))
        .token(&token)
        .json(json!({ "tag_ids": [] }))
        .await
        .assert_ok()
        .assert_json_count_at("data.tags", 0);
    // Only the transaction's own links go; the note keeps its tag.
    app.assert_database_count("taggable_relations", 1).await;
    Ok(())
}

#[laravel::test]
async fn an_update_that_changes_nothing_keeps_updated_at(app: Application) -> laravel::Result<()> {
    let transaction = tx("expense", 12_000, "2026-10-05").await?;
    app.travel(1.minutes());

    app.put(format!("/api/finance/transactions/{}", transaction.id))
        .token(&token().await?)
        .json(json!({ "amount": 12_000, "type": "expense" }))
        .await
        .assert_ok();

    assert_eq!(
        Transaction::find_or_fail(transaction.id).await?.updated_at,
        transaction.updated_at
    );
    Ok(())
}

#[laravel::test]
async fn deleting_soft_deletes_and_updates_the_summary(app: Application) -> laravel::Result<()> {
    let token = token().await?;
    tx("income", 10_000, "2026-10-01").await?;
    let transaction = tx("expense", 4_000, "2026-10-02").await?;
    let tag = Tag::factory().create().await?;
    transaction.tags().attach(&tag).await?;
    finance::recalculate_summary().await?;

    app.delete(format!("/api/finance/transactions/{}", transaction.id))
        .token(&token)
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "success": true,
            "data": { "id": transaction.id, "deleted": true },
        }));

    assert!(Transaction::find_or_fail(transaction.id).await?.is_trashed());
    assert_eq!(
        stored_summary().await?,
        json!({ "total_income": 10_000, "total_expense": 0, "balance": 10_000 })
    );
    app.assert_database_count("taggable_relations", 1).await;
    Ok(())
}

#[laravel::test]
async fn lists_deleted_transactions_most_recent_first(app: Application) -> laravel::Result<()> {
    let token = token().await?;
    tx("income", 1, "2026-10-01").await?;
    let mut first = tx("expense", 2, "2026-10-02").await?;
    let mut second = tx("expense", 3, "2026-10-03").await?;
    first.soft_delete().await?;
    app.travel(1.minutes());
    second.soft_delete().await?;

    app.get("/api/finance/transactions/deleted?type=income")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("success", true)
        .assert_json_structure(list_structure())
        .assert_json_count_at("data.transactions", 2)
        .assert_json_path("data.transactions.0.id", second.id.to_string())
        .assert_json_path("data.transactions.1.id", first.id.to_string())
        .assert_json_path("data.pagination.limit", 10)
        .assert_json_path("data.pagination.total", 2);
    app.get("/api/finance/transactions/deleted?limit=1")
        .token(&token)
        .await
        .assert_json_count_at("data.transactions", 1)
        .assert_json_path("data.pagination.totalPages", 2);
    Ok(())
}

#[laravel::test]
async fn can_restore_only_a_trashed_transaction(app: Application) -> laravel::Result<()> {
    let token = token().await?;
    let mut transaction = tx("income", 7_000, "2026-10-01").await?;
    let tag = Tag::factory().create().await?;
    transaction.tags().attach(&tag).await?;
    transaction.soft_delete().await?;
    finance::recalculate_summary().await?;
    let path = format!("/api/finance/transactions/{}/restore", transaction.id);

    app.post(&path)
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("success", true)
        .assert_json_structure(json!({ "data": TRANSACTION_KEYS }))
        .assert_json_path("data.deleted_at", serde_json::Value::Null)
        .assert_json_count_at("data.tags", 1);
    assert_eq!(stored_summary().await?["total_income"], 7_000);

    app.post(&path).token(&token).await.assert_not_found();
    app.post("/api/finance/transactions/not-a-uuid/restore")
        .token(&token)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn the_summary_reads_the_stored_totals(app: Application) -> laravel::Result<()> {
    tx("income", 10_000, "2026-10-01").await?;
    create!(Metadata {
        name: "finance_summary",
        data: json!({ "total_income": "123", "total_expense": 45, "balance": 78.9 }),
    })
    .await?;

    app.get("/api/finance/summary")
        .token(&token().await?)
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "success": true,
            "data": { "total_income": 123, "total_expense": 45, "balance": 78 },
        }));
    Ok(())
}

#[laravel::test]
async fn a_missing_summary_is_recalculated_and_stored(app: Application) -> laravel::Result<()> {
    tx("income", 10_000, "2026-10-01").await?;
    tx("expense", 2_500, "2026-10-02").await?;
    let mut trashed = tx("expense", 99_000, "2026-10-03").await?;
    trashed.soft_delete().await?;

    app.get("/api/finance/summary")
        .token(&token().await?)
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "success": true,
            "data": { "total_income": 10_000, "total_expense": 2_500, "balance": 7_500 },
        }));
    assert_eq!(stored_summary().await?["balance"], 7_500);
    Ok(())
}

#[laravel::test]
async fn recalculate_queues_the_job_on_the_default_queue(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();

    app.post("/api/finance/recalculate")
        .token(&token().await?)
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "success": true,
            "message": "Recalculate job dispatched. Summary will be updated shortly.",
        }));

    queue.assert_pushed_times::<RecalculateFinanceSummaryJob>(1);
    queue.assert_pushed_where::<RecalculateFinanceSummaryJob>(|job| job.queue() == "default");
    Ok(())
}

#[laravel::test]
async fn the_job_recalculates_the_stored_summary(app: Application) -> laravel::Result<()> {
    create!(Metadata {
        name: "finance_summary",
        data: json!({ "total_income": 1, "total_expense": 1, "balance": 0 }),
    })
    .await?;
    tx("income", 8_000, "2026-10-01").await?;

    app.job(RecalculateFinanceSummaryJob {}).await.assert_succeeded();

    assert_eq!(
        stored_summary().await?,
        json!({ "total_income": 8_000, "total_expense": 0, "balance": 8_000 })
    );
    app.assert_database_count("metadata", 1).await;
    Ok(())
}

#[laravel::test]
async fn every_finance_route_requires_authentication(app: Application) -> laravel::Result<()> {
    let transaction = tx("income", 1, "2026-10-01").await?;
    let item = format!("/api/finance/transactions/{}", transaction.id);

    app.get("/api/finance/transactions")
        .await
        .assert_unauthorized()
        .assert_json_path("message", "Authentication required.");
    app.post("/api/finance/transactions")
        .json(json!({ "type": "income", "amount": 1 }))
        .await
        .assert_unauthorized();
    app.get("/api/finance/transactions/deleted").await.assert_unauthorized();
    app.get(&item).await.assert_unauthorized();
    app.put(&item).json(json!({ "amount": 2 })).await.assert_unauthorized();
    app.patch(&item)
        .json(json!({ "amount": 2 }))
        .await
        .assert_unauthorized();
    app.delete(&item).await.assert_unauthorized();
    app.post(format!("{item}/restore")).await.assert_unauthorized();
    app.get("/api/finance/summary").await.assert_unauthorized();
    app.post("/api/finance/recalculate").await.assert_unauthorized();
    app.get("/api/finance/summary")
        .token("1|not-a-real-token")
        .await
        .assert_unauthorized()
        .assert_json_path("message", "Invalid API key.");
    Ok(())
}
