//! soul's `tests/Feature/TagManagerTest.php` and the tag case of `RegressionTest.php`.

use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{Note, Tag, User};

fn url(path: &str) -> String {
    format!("{}{path}", laravel::config().app.url)
}

#[laravel::test]
async fn opening_a_tag_shows_its_notes_in_the_notebook(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let tag = create!(Tag { tag: "reading" }).await?;

    app.get("/tags/reading")
        .acting_as(&user)
        .await
        .assert_redirect_to(url(&format!("/notes?tag={}", tag.id)));
    Ok(())
}

#[laravel::test]
async fn the_create_and_edit_pages_open_the_tag_modal_on_the_manager(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Tag { tag: "reading" }).await?;

    app.get("/tags/create")
        .acting_as(&user)
        .await
        .assert_redirect_to(url("/tags?new=1"));
    app.get("/tags/reading/edit")
        .acting_as(&user)
        .await
        .assert_redirect_to(url("/tags?edit=reading"));
    Ok(())
}

#[laravel::test]
async fn tags_can_be_sorted_by_how_many_notes_use_them(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let busy = create!(Tag::factory() { name: "Busy", created_at: laravel::now().minus(1.day()) }).await?;
    let quiet = create!(Tag::factory() { name: "Quiet" }).await?;
    for note in Note::factory().count(3).create().await? {
        note.tags().attach(&busy).await?;
    }
    Note::factory().create().await?.tags().attach(&quiet).await?;

    app.get("/tags?order_by=notes_count&order_direction=desc")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("tags/index")
        .equals("tags.0.id", busy.id.to_string())
        .equals("tags.0.notes_count", 3)
        .equals("tags.1.id", quiet.id.to_string());
    Ok(())
}

#[laravel::test]
async fn the_manager_lists_the_most_used_tags_first_by_default(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let busy = create!(Tag::factory() { created_at: laravel::now().minus(1.day()) }).await?;
    Tag::factory().create().await?;
    for note in Note::factory().count(2).create().await? {
        note.tags().attach(&busy).await?;
    }

    app.get("/tags")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("tags", 2)
        .equals("tags.0.id", busy.id.to_string())
        .equals("filters.search", "")
        .equals("filters.order_by", "notes_count")
        .equals("filters.order_direction", "desc");
    Ok(())
}

#[laravel::test]
async fn an_invalid_sort_direction_falls_back_instead_of_failing(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/tags?order_by=name&order_direction=sideways")
        .acting_as(&user)
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn the_manager_requires_login(app: Application) -> laravel::Result<()> {
    app.get("/tags").await.assert_redirect_to(url("/login"));
    Ok(())
}

#[laravel::test]
async fn tags_can_be_created_from_the_manager(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/tags")
        .acting_as(&user)
        .form([("tag", "reading"), ("name", "Reading"), ("color", "#1e90ff")])
        .await
        .assert_redirect_to(url("/tags"))
        .assert_session_has("success", "Tag created successfully.");

    app.assert_database_has(
        "tags",
        json!({ "tag": "reading", "name": "Reading", "color": "#1e90ff" }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn the_manager_form_requires_every_field_and_a_six_digit_color(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Tag { tag: "taken" }).await?;

    app.post("/tags")
        .acting_as(&user)
        .form([("tag", "taken"), ("color", "#fff")])
        .await
        .assert_invalid(&["tag", "name", "color"]);
    Ok(())
}

#[laravel::test]
async fn tags_can_be_updated_from_the_manager(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let tag = create!(Tag {
        tag: "old",
        name: "Old",
        color: "#000000"
    })
    .await?;

    app.put("/tags/old")
        .acting_as(&user)
        .form([("name", "New")])
        .await
        .assert_redirect_to(url("/tags"))
        .assert_session_has("success", "Tag updated successfully.");

    let tag = Tag::find_or_fail(tag.id).await?;
    assert_eq!(tag.tag, "old");
    assert_eq!(tag.name.as_deref(), Some("New"));
    assert_eq!(tag.color.as_deref(), Some("#000000"));
    Ok(())
}

#[laravel::test]
async fn deleting_a_tag_from_the_web_app_soft_deletes_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let tag = create!(Tag { tag: "web-delete" }).await?;

    app.delete("/tags/web-delete")
        .acting_as(&user)
        .await
        .assert_redirect_to(url("/tags"))
        .assert_session_has("success", "Tag deleted successfully.");

    assert!(Tag::find_or_fail(tag.id).await?.deleted_at.is_some());
    Ok(())
}
