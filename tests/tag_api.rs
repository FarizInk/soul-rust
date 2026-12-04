//! soul's `tests/Feature/TagApiTest.php`, plus the JSON contract of `/api/tags`.

use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{Note, Tag, Transaction, User};
use app::support::sanctum::issue_token;

async fn token() -> laravel::Result<String> {
    let user = User::factory().create().await?;

    issue_token(&user, "api-token").await
}

#[laravel::test]
async fn can_list_tags(app: Application) -> laravel::Result<()> {
    Tag::factory().count(3).create().await?;

    app.get("/api/tags")
        .token(&token().await?)
        .await
        .assert_ok()
        .assert_json_count_at("data", 3);
    Ok(())
}

#[laravel::test]
async fn the_list_is_the_raw_paginator_with_note_counts(app: Application) -> laravel::Result<()> {
    let tag = Tag::factory().create().await?;
    let note = Note::factory().create().await?;
    let mut trashed = Note::factory().create().await?;
    note.tags().attach(&tag).await?;
    trashed.tags().attach(&tag).await?;
    trashed.soft_delete().await?;

    app.get("/api/tags")
        .token(&token().await?)
        .await
        .assert_ok()
        .assert_json_structure(json!([
            "current_page",
            "data",
            "first_page_url",
            "from",
            "last_page",
            "last_page_url",
            "links",
            "next_page_url",
            "path",
            "per_page",
            "prev_page_url",
            "to",
            "total",
        ]))
        .assert_json_path("per_page", 10)
        .assert_json_path("data.0.id", tag.id.to_string())
        .assert_json_path("data.0.notes_count", 1)
        .assert_json_structure(json!({
            "data": { "*": ["id", "tag", "name", "color", "created_at", "updated_at", "deleted_at", "notes_count"] },
        }));
    Ok(())
}

#[laravel::test]
async fn the_list_searches_orders_and_limits(app: Application) -> laravel::Result<()> {
    create!(Tag {
        tag: "rust",
        name: "Rust",
        created_at: laravel::now().minus(2.days())
    })
    .await?;
    create!(Tag {
        tag: "php",
        name: "Laravel PHP",
        created_at: laravel::now().minus(1.day())
    })
    .await?;
    create!(Tag { tag: "go", name: "Go" }).await?;
    let mut gone = create!(Tag {
        tag: "rusty-old",
        name: "Old"
    })
    .await?;
    gone.soft_delete().await?;
    let token = token().await?;

    app.get("/api/tags?search=rust")
        .token(&token)
        .await
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.tag", "rust");
    app.get("/api/tags?search=laravel")
        .token(&token)
        .await
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.tag", "php");
    app.get("/api/tags")
        .token(&token)
        .await
        .assert_json_path("data.0.tag", "go")
        .assert_json_path("data.2.tag", "rust")
        .assert_json_count_at("data", 3);
    app.get("/api/tags?order_by=name&order_direction=asc")
        .token(&token)
        .await
        .assert_json_path("data.0.tag", "go")
        .assert_json_path("data.1.tag", "php");
    app.get("/api/tags?order_by=bogus&order_direction=asc")
        .token(&token)
        .await
        .assert_json_path("data.0.tag", "go");
    app.get("/api/tags?limit=2&page=2")
        .token(&token)
        .await
        .assert_json_path("per_page", 2)
        .assert_json_path("current_page", 2)
        .assert_json_count_at("data", 1);
    Ok(())
}

#[laravel::test]
async fn can_create_tag(app: Application) -> laravel::Result<()> {
    app.post("/api/tags")
        .token(&token().await?)
        .json(json!({ "tag": "important", "name": "Important Items", "color": "#ff0000" }))
        .await
        .assert_created()
        .assert_json_path("tag", "important")
        .assert_json_path("name", "Important Items")
        .assert_json_path("color", "#ff0000")
        .assert_json_structure(json!(["id", "tag", "name", "color", "created_at", "updated_at"]));

    app.assert_database_has("tags", json!({ "tag": "important", "name": "Important Items" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn can_create_tag_with_minimal_data(app: Application) -> laravel::Result<()> {
    app.post("/api/tags")
        .token(&token().await?)
        .json(json!({ "tag": "work" }))
        .await
        .assert_created()
        .assert_json_path("tag", "work")
        .assert_json_path("name", serde_json::Value::Null);
    Ok(())
}

#[laravel::test]
async fn can_update_tag_column(app: Application) -> laravel::Result<()> {
    let tag = create!(Tag {
        tag: "old-tag",
        name: "Old Name"
    })
    .await?;

    app.put("/api/tags/old-tag")
        .token(&token().await?)
        .json(json!({ "tag": "new-tag" }))
        .await
        .assert_ok()
        .assert_json_path("tag", "new-tag");

    let tag = Tag::find_or_fail(tag.id).await?;
    assert_eq!(tag.tag, "new-tag");
    assert_eq!(tag.name.as_deref(), Some("Old Name"));
    Ok(())
}

#[laravel::test]
async fn can_show_single_tag(app: Application) -> laravel::Result<()> {
    create!(Tag {
        tag: "showme",
        name: "Show Me Tag"
    })
    .await?;

    app.get("/api/tags/showme")
        .token(&token().await?)
        .await
        .assert_ok()
        .assert_json_path("tag", "showme")
        .assert_json_path("name", "Show Me Tag")
        .assert_json_missing_path("notes");
    Ok(())
}

#[laravel::test]
async fn trashed_and_unknown_tags_are_not_found(app: Application) -> laravel::Result<()> {
    let mut tag = create!(Tag { tag: "gone" }).await?;
    tag.soft_delete().await?;
    let token = token().await?;

    app.get("/api/tags/gone").token(&token).await.assert_not_found();
    app.get("/api/tags/missing").token(&token).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn can_update_tag_properties(app: Application) -> laravel::Result<()> {
    let tag = create!(Tag {
        tag: "props",
        name: "Old Name",
        color: "#000000"
    })
    .await?;

    app.patch("/api/tags/props")
        .token(&token().await?)
        .json(json!({ "name": "Updated Name", "color": "#ffffff", "tag": null }))
        .await
        .assert_ok()
        .assert_json_path("name", "Updated Name")
        .assert_json_path("color", "#ffffff")
        .assert_json_path("tag", "props");

    let tag = Tag::find_or_fail(tag.id).await?;
    assert_eq!(tag.name.as_deref(), Some("Updated Name"));
    assert_eq!(tag.color.as_deref(), Some("#ffffff"));
    Ok(())
}

#[laravel::test]
async fn can_delete_tag(app: Application) -> laravel::Result<()> {
    let tag = create!(Tag { tag: "deleteme" }).await?;
    let note = Note::factory().create().await?;
    note.tags().attach(&tag).await?;
    let transaction = create!(Transaction {
        kind: "expense",
        amount: 1000,
        transaction_date: laravel::now(),
    })
    .await?;
    transaction.tags().attach(&tag).await?;

    app.delete("/api/tags/deleteme")
        .token(&token().await?)
        .await
        .assert_no_content();

    assert!(Tag::find_or_fail(tag.id).await?.deleted_at.is_some());
    // soul's `notes()->detach()` ignores the relation's type filter and clears every link.
    app.assert_database_count("taggable_relations", 0).await;
    Ok(())
}

#[laravel::test]
async fn requires_authentication(app: Application) -> laravel::Result<()> {
    create!(Tag { tag: "test" }).await?;

    app.get("/api/tags").await.assert_unauthorized();
    app.post("/api/tags")
        .json(json!({ "tag": "test" }))
        .await
        .assert_unauthorized()
        .assert_json_path("message", "Authentication required.");
    app.get("/api/tags/test").await.assert_unauthorized();
    app.put("/api/tags/test")
        .json(json!({ "name": "Updated" }))
        .await
        .assert_unauthorized();
    app.delete("/api/tags/test").await.assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn validates_required_field_on_store(app: Application) -> laravel::Result<()> {
    app.post("/api/tags")
        .token(&token().await?)
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["tag"]);
    Ok(())
}

#[laravel::test]
async fn validates_tag_is_unique_even_against_trashed_tags(app: Application) -> laravel::Result<()> {
    create!(Tag { tag: "taken" }).await?;
    let mut trashed = create!(Tag { tag: "trashed" }).await?;
    trashed.soft_delete().await?;
    let token = token().await?;

    app.post("/api/tags")
        .token(&token)
        .json(json!({ "tag": "taken", "name": "Some Name" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["tag"]);
    app.post("/api/tags")
        .token(&token)
        .json(json!({ "tag": "trashed" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["tag"]);
    Ok(())
}

#[laravel::test]
async fn validates_tag_is_unique_except_self_on_update(app: Application) -> laravel::Result<()> {
    create!(Tag { tag: "tag1" }).await?;
    create!(Tag { tag: "tag2" }).await?;
    let token = token().await?;

    app.put("/api/tags/tag1")
        .token(&token)
        .json(json!({ "tag": "tag2" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["tag"]);
    app.put("/api/tags/tag1")
        .token(&token)
        .json(json!({ "tag": "tag1" }))
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn validates_max_length_on_store(app: Application) -> laravel::Result<()> {
    app.post("/api/tags")
        .token(&token().await?)
        .json(json!({ "tag": "a".repeat(51), "name": "b".repeat(256), "color": "#12345678" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["tag", "name", "color"]);
    Ok(())
}

#[laravel::test]
async fn validates_hex_color_format(app: Application) -> laravel::Result<()> {
    app.post("/api/tags")
        .token(&token().await?)
        .json(json!({ "tag": "test", "color": "invalid-color" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["color"]);
    Ok(())
}
