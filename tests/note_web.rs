//! soul's `NotebookTest.php` and `NoteWebTest.php`: the Inertia notebook.

use laravel::model::create;
use laravel::queue;
use laravel::storage;
use laravel::testing::prelude::*;

use app::jobs::SummarizeLinkJob;
use app::models::{Note, Tag, User};

mod support;

use support::{queued_summary, url};

#[laravel::test]
async fn the_notebook_index_renders_the_list_with_no_note_open(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    Note::factory().count(3).create().await?;
    create!(Tag { tag: "b", name: "Beta" }).await?;
    create!(Tag {
        tag: "a",
        name: "Alpha",
        color: "#ffffff"
    })
    .await?;

    app.get("/notes")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("notes/index")
        .has_count("notes", 3)
        .equals("note", serde_json::Value::Null)
        .equals("summarize_status", serde_json::Value::Null)
        .equals("pagination.limit", 30)
        .equals("pagination.total", 3)
        .equals("filters.search", "")
        .equals("filters.sort_by", "created_at")
        .equals("filters.sort_order", "desc")
        .equals("allTags.0.name", "Alpha")
        .equals("allTags.0.color", "#ffffff")
        .has_count("allTags", 2);
    Ok(())
}

#[laravel::test]
async fn opening_a_note_renders_the_notebook_with_that_note_and_the_list(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let user = User::factory().create().await?;
    let open = create!(Note::factory() { link: "https://example.com" }).await?;
    Note::factory().create().await?;

    app.get(format!("/notes/{}", open.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("notes/index")
        .equals("note.id", open.id.to_string())
        .has_count("note.tags", 0)
        .has_count("note.files", 0)
        .has_count("notes", 2)
        .equals("summarize_status", "idle");
    Ok(())
}

#[laravel::test]
async fn the_list_keeps_the_active_filters_while_a_note_is_open(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let tag = Tag::factory().create().await?;
    let tagged = Note::factory().create().await?;
    tagged.tags().attach(&tag).await?;
    Note::factory().create().await?;

    app.get(format!("/notes/{}?tag={}", tagged.id, tag.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("notes", 1)
        .equals("notes.0.id", tagged.id.to_string())
        .equals("notes.0.tags.0.id", tag.id.to_string())
        .equals("filters.tag", tag.id.to_string());
    Ok(())
}

#[laravel::test]
async fn the_list_filters_and_sorts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Note::factory() { name: "Alpha", is_public: true, is_favorite: true, description: "first" }).await?;
    create!(Note::factory() { name: "Beta", is_public: false, is_favorite: false, link: "https://alpha.test" }).await?;

    app.get("/notes?search=alpha")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("notes", 1);
    app.get("/notes?is_public=false")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("notes", 1)
        .equals("notes.0.name", "Beta")
        .equals("filters.is_public", "false");
    app.get("/notes?is_favorite=true&sort_by=name&sort_order=asc")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("notes", 1)
        .equals("filters.sort_by", "name")
        .equals("filters.sort_order", "asc");
    app.get("/notes?sort_by=bogus&sort_order=asc")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("filters.sort_by", "created_at")
        .equals("filters.sort_order", "desc");
    Ok(())
}

#[laravel::test]
async fn the_create_and_edit_pages_get_the_tag_options(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let user = User::factory().create().await?;
    let note = Note::factory().create().await?;
    Tag::factory().create().await?;

    app.get("/notes/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("notes/create")
        .has_count("allTags", 1);
    app.get(format!("/notes/{}/edit", note.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("notes/edit")
        .equals("note.id", note.id.to_string())
        .has_count("note.files", 0)
        .has_count("allTags", 1);
    Ok(())
}

#[laravel::test]
async fn creating_a_note_opens_it_in_the_notebook(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let tag = Tag::factory().create().await?;
    let tag_id = tag.id.to_string();

    let response = app
        .post("/notes")
        .acting_as(&user)
        .form([
            ("name", "Fresh thought"),
            ("is_favorite", "1"),
            ("tag_ids[]", tag_id.as_str()),
        ])
        .await;

    let note = Note::query()
        .filter(Note::name.eq("Fresh thought"))
        .first()
        .await?
        .unwrap();
    response
        .assert_redirect_to(url(&format!("/notes/{}", note.id)))
        .assert_session_has("success", "Note created.");
    assert!(note.is_favorite);
    app.assert_database_has("taggable_relations", json!({ "tag_id": tag.id, "related_id": note.id }))
        .await;
    Ok(())
}

#[laravel::test]
async fn the_create_form_is_validated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let long = "a".repeat(10_001);

    app.post("/notes")
        .acting_as(&user)
        .form([("link", "nope"), ("description", long.as_str())])
        .await
        .assert_invalid(&["name", "link", "description"]);
    Ok(())
}

#[laravel::test]
async fn saving_a_note_returns_to_it_in_the_notebook(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let note = Note::factory().create().await?;

    app.put(format!("/notes/{}", note.id))
        .acting_as(&user)
        .form([("name", "Renamed")])
        .await
        .assert_redirect_to(url(&format!("/notes/{}", note.id)))
        .assert_session_has("success", "Note saved.");

    assert_eq!(Note::find_or_fail(note.id).await?.name.as_deref(), Some("Renamed"));
    Ok(())
}

#[laravel::test]
async fn pinning_from_the_notebook_goes_back_with_a_message(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let note = create!(Note::factory() { is_pinned: false }).await?;

    app.patch(format!("/notes/{}/toggle-pin", note.id))
        .acting_as(&user)
        .header("referer", url("/notes"))
        .await
        .assert_redirect_to(url("/notes"))
        .assert_session_has("success", "Note pinned.");
    app.patch(format!("/notes/{}/toggle-pin", note.id))
        .acting_as(&user)
        .await
        .assert_session_has("success", "Note unpinned.");
    Ok(())
}

#[laravel::test]
async fn deleting_a_note_soft_deletes_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let note = Note::factory().create().await?;

    app.delete(format!("/notes/{}", note.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(url("/notes"))
        .assert_session_has("success", "Note deleted successfully.");

    assert!(Note::find_or_fail(note.id).await?.deleted_at.is_some());
    app.get(format!("/notes/{}", note.id))
        .acting_as(&user)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn summarize_route_dispatches_the_job(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;
    let note = create!(Note::factory() { link: "https://example.com", is_public: false }).await?;

    app.post(format!("/notes/{}/summarize", note.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(url(&format!("/notes/{}", note.id)))
        .assert_session_has("success", "Summarization started.");

    queue.assert_pushed_where::<SummarizeLinkJob>(|job| job.note_id == note.id);
    Ok(())
}

#[laravel::test]
async fn summarize_route_skips_dispatch_when_already_pending(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;
    let note = create!(Note::factory() { link: "https://example.com" }).await?;
    queued_summary(note.id).await?;

    app.post(format!("/notes/{}/summarize", note.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(url(&format!("/notes/{}", note.id)))
        .assert_session_has("success", "Summarization is already in progress.");

    queue.assert_nothing_pushed();
    Ok(())
}

#[laravel::test]
async fn summarize_route_does_not_dispatch_when_note_has_no_link(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;
    let note = create!(Note::factory() { link: None::<String> }).await?;

    app.post(format!("/notes/{}/summarize", note.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(url(&format!("/notes/{}", note.id)))
        .assert_session_has("error", "This note has no link to summarize.");

    queue.assert_nothing_pushed();
    Ok(())
}

#[laravel::test]
async fn the_notebook_requires_login(app: Application) -> laravel::Result<()> {
    app.get("/notes").await.assert_redirect_to(url("/login"));
    Ok(())
}
