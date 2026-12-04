//! soul's `tests/Feature/PaletteSearchTest.php`: `GET /search` for the command palette
//! (inventory §9).

use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{Note, Tag, Transaction, User};
use app::rules::parse_php_date;

async fn note(name: &str, description: &str) -> laravel::Result<Note> {
    create!(Note::factory() { name: name, description: description }).await
}

async fn expense(description: &str, amount: i64, date: &str) -> laravel::Result<Transaction> {
    create!(Transaction {
        kind: "expense",
        amount: amount,
        description: description,
        transaction_date: parse_php_date(date).expect("a test date"),
    })
    .await
}

#[laravel::test]
async fn guests_cannot_search(app: Application) {
    app.get("/search?q=x")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn search_finds_private_notes_tags_and_transactions_with_preview_data(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let tag = create!(Tag::factory() { name: "Coffee", color: "#ff0000" }).await?;
    let coffee = create!(Note::factory() {
        name: "Coffee beans",
        description: "<p>Try the <b>Gayo</b> roast</p>",
        is_public: false,
    })
    .await?;
    coffee.tags().attach(&tag).await?;
    note("Unrelated", "nothing").await?;
    expense("Coffee at Kopi Kenangan", 25_000, "2026-10-30").await?;

    app.get("/search?q=coffee")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("notes", 1)
        .assert_json_path("notes.0.id", coffee.id.to_string())
        .assert_json_path("notes.0.excerpt", "Try the Gayo roast")
        .assert_json_path("notes.0.is_public", false)
        .assert_json_path("notes.0.is_pinned", false)
        .assert_json_path("notes.0.tags.0.name", "Coffee")
        .assert_json_path("notes.0.tags.0.color", "#ff0000")
        .assert_json_path("tags.0.id", tag.id.to_string())
        .assert_json_path("tags.0.notes_count", 1)
        .assert_json_path("transactions.0.amount", 25_000)
        .assert_json_path("transactions.0.type", "expense")
        .assert_json_path("transactions.0.date", "2026-10-30")
        .assert_json_structure(json!({
            "notes": { "*": ["id", "name", "link", "excerpt", "is_public", "is_pinned", "updated", "tags"] },
            "tags": { "*": ["id", "name", "color", "notes_count"] },
            "transactions": { "*": ["id", "type", "amount", "description", "date"] },
        }));
    Ok(())
}

#[laravel::test]
async fn a_scope_limits_the_result_kinds_and_an_empty_query_lists_popular_tags_only(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Tag::factory() { name: "Coffee" }).await?;
    note("Coffee beans", "").await?;

    app.get("/search?q=coffee&scope=tags")
        .acting_as(&user)
        .await
        .assert_json_count_at("notes", 0)
        .assert_json_count_at("tags", 1)
        .assert_json_count_at("transactions", 0);
    app.get("/search?q=&scope=tags")
        .acting_as(&user)
        .await
        .assert_json_count_at("tags", 1)
        .assert_json_count_at("notes", 0);
    app.get("/search?q=coffee&scope=unknown")
        .acting_as(&user)
        .await
        .assert_json_count_at("notes", 1)
        .assert_json_count_at("tags", 1);
    Ok(())
}

#[laravel::test]
async fn like_wildcards_in_the_query_are_matched_literally(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    note("Budget 100% done", "").await?;
    note("Something else", "").await?;
    note("snake_case", "").await?;
    note("snakeXcase", "").await?;
    note("back\\slash", "").await?;

    for (query, count) in [("%", 1), ("_", 1), ("\\", 1)] {
        app.get(format!("/search?q={}", urlencode(query)))
            .acting_as(&user)
            .await
            .assert_json_count_at("notes", count);
    }
    Ok(())
}

#[laravel::test]
async fn name_matches_rank_first_then_the_latest_and_trash_is_hidden(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let by_link = create!(Note::factory() { name: "Reading list", link: "https://kopi.example" }).await?;
    let by_name = note("Kopi notes", "").await?;
    let mut trashed = note("Kopi trashed", "").await?;
    trashed.soft_delete().await?;
    Note::query()
        .filter(Note::id.eq(by_name.id))
        .update()
        .updated_at(laravel::now().minus(1.day()))
        .await?;

    app.get("/search?q=kopi&scope=notes")
        .acting_as(&user)
        .await
        .assert_json_count_at("notes", 2)
        .assert_json_path("notes.0.id", by_name.id.to_string())
        .assert_json_path("notes.1.id", by_link.id.to_string())
        .assert_json_path("notes.1.link", "https://kopi.example");
    Ok(())
}

#[laravel::test]
async fn results_are_capped_per_scope(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    for i in 0..13 {
        note(&format!("Kopi {i}"), "").await?;
        expense(&format!("Kopi {i}"), 1_000, "2026-10-01").await?;
    }

    app.get("/search?q=kopi")
        .acting_as(&user)
        .await
        .assert_json_count_at("notes", 6)
        .assert_json_count_at("transactions", 4);
    app.get("/search?q=kopi&scope=notes")
        .acting_as(&user)
        .await
        .assert_json_count_at("notes", 12)
        .assert_json_count_at("transactions", 0);
    app.get("/search?q=kopi&scope=money")
        .acting_as(&user)
        .await
        .assert_json_count_at("transactions", 12)
        .assert_json_count_at("notes", 0)
        .assert_json_count_at("tags", 0);
    Ok(())
}

#[laravel::test]
async fn excerpts_are_plain_text_of_at_most_220_characters(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let long = format!("<p>Kopi &amp; tea</p><p>{}</p>", "word ".repeat(80));
    note("Kopi", &long).await?;

    let response = app.get("/search?q=kopi").acting_as(&user).await;
    let excerpt = response.json()["notes"][0]["excerpt"].as_str().unwrap().to_owned();
    assert!(excerpt.starts_with("Kopi & tea word word"), "{excerpt}");
    assert!(excerpt.ends_with("..."), "{excerpt}");
    assert_eq!(excerpt.chars().count(), 223);
    Ok(())
}

#[laravel::test]
async fn a_query_over_200_characters_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(format!("/search?q={}", "a".repeat(201)))
        .acting_as(&user)
        .header("Accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid(&["q"]);
    Ok(())
}

fn urlencode(value: &str) -> String {
    url::form_urlencoded::byte_serialize(value.as_bytes()).collect()
}
