//! soul's `tests/Feature/NoteApiTest.php`, plus the JSON contract of every `/api/notes*` route.

use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::queue;
use laravel::storage;
use laravel::testing::prelude::*;

use app::models::{File, Note, Tag};

mod support;

use support::token;

const NOTE_KEYS: [&str; 12] = [
    "id",
    "name",
    "link",
    "link_summarize",
    "description",
    "is_public",
    "is_favorite",
    "is_pinned",
    "created_at",
    "updated_at",
    "deleted_at",
    "link_summarize_failures",
];
const FILE_KEYS: [&str; 13] = [
    "id",
    "original_name",
    "filename",
    "mime_type",
    "size",
    "related_type",
    "related_id",
    "upload_source",
    "metadata",
    "created_at",
    "updated_at",
    "deleted_at",
    "presigned_url",
];

fn note_structure() -> serde_json::Value {
    let mut keys: Vec<serde_json::Value> = NOTE_KEYS.iter().map(|key| json!(key)).collect();
    keys.push(json!({ "tags": { "*": ["id", "tag", "name", "color", "pivot"] } }));
    keys.push(json!({ "files": { "*": FILE_KEYS } }));
    serde_json::Value::Array(keys)
}

fn pagination_structure() -> serde_json::Value {
    json!({ "pagination": ["page", "limit", "total", "totalPages"] })
}

/// A note with one attached S3 file.
async fn note_with_file(name: &str) -> laravel::Result<(Note, File)> {
    let note = Note::factory().create().await?;
    storage::disk("s3")?
        .put(&format!("note/2026/12/04/{name}"), "bytes")
        .await?;
    let file = create!(File {
        original_name: name,
        filename: name,
        mime_type: "application/pdf",
        size: 5,
        s3_key: format!("note/2026/12/04/{name}"),
        s3_location: "bucket",
        s3_bucket: "bucket",
        s3_region: "us-east-1",
        related_type: "note",
        related_id: note.id,
    })
    .await?;

    Ok((note, file))
}

#[laravel::test]
async fn can_list_notes(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    Note::factory().count(3).create().await?;

    app.get("/api/notes")
        .token(&token().await?)
        .await
        .assert_ok()
        .assert_json_path("success", true)
        .assert_json_count_at("data.notes", 3)
        .assert_json_structure(json!({ "data": { "notes": { "*": note_structure() } } }))
        .assert_json_structure(json!({ "data": pagination_structure() }))
        .assert_json_path("data.pagination.page", 1)
        .assert_json_path("data.pagination.limit", 10)
        .assert_json_path("data.pagination.total", 3)
        .assert_json_path("data.pagination.totalPages", 1);
    Ok(())
}

#[laravel::test]
async fn the_list_has_tags_with_their_pivot_and_files_with_presigned_urls(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let (note, file) = note_with_file("doc.pdf").await?;
    let tag = Tag::factory().create().await?;
    note.tags().attach(&tag).await?;

    let response = app.get("/api/notes").token(&token().await?).await;

    response
        .assert_json_path("data.notes.0.tags.0.id", tag.id.to_string())
        .assert_json_path("data.notes.0.tags.0.pivot.related_id", note.id.to_string())
        .assert_json_path("data.notes.0.tags.0.pivot.tag_id", tag.id.to_string())
        .assert_json_path("data.notes.0.files.0.id", file.id.to_string())
        .assert_json_missing_path("data.notes.0.files.0.s3_key")
        .assert_json_missing_path("data.notes.0.files.0.s3_bucket");
    let url = response.json()["data"]["notes"][0]["files"][0]["presigned_url"].clone();
    assert!(url.as_str().is_some_and(|url| url.contains("doc.pdf")), "{url}");
    Ok(())
}

#[laravel::test]
async fn can_create_note(app: Application) -> laravel::Result<()> {
    let _queue = queue::fake();
    let work = create!(Tag {
        tag: "work",
        name: "Work Tasks"
    })
    .await?;
    let urgent = create!(Tag {
        tag: "urgent",
        name: "Urgent"
    })
    .await?;

    let response = app
        .post("/api/notes")
        .token(&token().await?)
        .json(json!({
            "name": "Test Note",
            "link": "https://example.com",
            "description": "Test description",
            "is_public": true,
            "is_favorite": false,
            "tag_ids": [work.id, urgent.id],
        }))
        .await;

    response
        .assert_created()
        .assert_json_path("success", true)
        .assert_json_path("data.name", "Test Note")
        .assert_json_path("data.link", "https://example.com")
        .assert_json_path("data.is_public", true)
        .assert_json_path("data.is_favorite", false)
        .assert_json_path("data.is_pinned", false)
        .assert_json_structure(json!({ "data": note_structure() }));
    let mut tags: Vec<String> = response.json()["data"]["tags"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tag| tag["tag"].as_str().unwrap().to_owned())
        .collect();
    tags.sort();
    assert_eq!(tags, ["urgent", "work"]);
    app.assert_database_has(
        "taggable_relations",
        json!({ "tag_id": work.id, "related_type": "note" }),
    )
    .await;
    app.assert_database_has("taggable_relations", json!({ "tag_id": urgent.id }))
        .await;
    Ok(())
}

#[laravel::test]
async fn store_validates_its_fields(app: Application) -> laravel::Result<()> {
    let token = token().await?;

    app.post("/api/notes")
        .token(&token)
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name"]);
    app.post("/api/notes")
        .token(&token)
        .json(json!({
            "name": "a".repeat(256),
            "link": "not a url",
            "tag_ids": ["not-a-uuid"],
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name", "link", "tag_ids.0"]);
    app.post("/api/notes")
        .token(&token)
        .json(json!({ "name": "Unknown tag", "tag_ids": [laravel::str::Uuid::max()] }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["tag_ids.0"]);
    Ok(())
}

#[laravel::test]
async fn can_show_single_note(app: Application) -> laravel::Result<()> {
    let note = create!(Note::factory() { name: "Show Note" }).await?;

    app.get(format!("/api/notes/{}", note.id))
        .token(&token().await?)
        .await
        .assert_ok()
        .assert_json_path("success", true)
        .assert_json_path("data.id", note.id.to_string())
        .assert_json_path("data.name", "Show Note")
        .assert_json_path("data.summarize_status", serde_json::Value::Null)
        .assert_json_path("data.summarize_error", serde_json::Value::Null)
        .assert_json_structure(json!({ "data": note_structure() }));
    Ok(())
}

#[laravel::test]
async fn show_note_includes_summarize_status_field(app: Application) -> laravel::Result<()> {
    let note = create!(Note::factory() { link: "https://example.com" }).await?;

    app.get(format!("/api/notes/{}", note.id))
        .token(&token().await?)
        .await
        .assert_ok()
        .assert_json_path("data.summarize_status", "idle");
    Ok(())
}

#[laravel::test]
async fn guests_see_public_notes_and_get_403_for_private_ones(app: Application) -> laravel::Result<()> {
    let public = create!(Note::factory() { is_public: true }).await?;
    let private = create!(Note::factory() { is_public: false }).await?;

    app.get("/api/notes")
        .await
        .assert_ok()
        .assert_json_count_at("data.notes", 1)
        .assert_json_path("data.notes.0.id", public.id.to_string());
    app.get(format!("/api/notes/{}", public.id)).await.assert_ok();
    app.get(format!("/api/notes/{}", private.id))
        .await
        .assert_status(403)
        .assert_exact_json(json!({
            "success": false,
            "error": { "code": "FORBIDDEN", "message": "This note is not public. Admin access required." },
        }));
    Ok(())
}

#[laravel::test]
async fn an_invalid_token_reads_as_a_guest_instead_of_401(app: Application) -> laravel::Result<()> {
    create!(Note::factory() { is_public: true }).await?;
    let private = create!(Note::factory() { is_public: false }).await?;

    app.get("/api/notes")
        .token("not-a-real-token")
        .await
        .assert_ok()
        .assert_json_count_at("data.notes", 1);
    app.get(format!("/api/notes/{}", private.id))
        .token("not-a-real-token")
        .await
        .assert_status(403);
    Ok(())
}

#[laravel::test]
async fn guests_cannot_use_the_private_filters(app: Application) -> laravel::Result<()> {
    create!(Note::factory() { is_public: true }).await?;
    create!(Note::factory() { is_public: false }).await?;

    app.get("/api/notes?is_public=false")
        .await
        .assert_json_count_at("data.notes", 1)
        .assert_json_path("data.notes.0.is_public", true);
    Ok(())
}

#[laravel::test]
async fn trashed_and_unknown_notes_are_not_found(app: Application) -> laravel::Result<()> {
    let mut note = Note::factory().create().await?;
    note.soft_delete().await?;
    let token = token().await?;

    app.get(format!("/api/notes/{}", note.id))
        .token(&token)
        .await
        .assert_not_found();
    app.get(format!("/api/notes/{}", laravel::str::Uuid::max()))
        .token(&token)
        .await
        .assert_not_found();
    app.get("/api/notes")
        .token(&token)
        .await
        .assert_json_count_at("data.notes", 0);
    Ok(())
}

#[laravel::test]
async fn can_update_note(app: Application) -> laravel::Result<()> {
    let note = create!(Note::factory() {
        name: "Old Name",
        description: "Kept",
        is_public: false,
        is_favorite: true,
    })
    .await?;

    app.put(format!("/api/notes/{}", note.id))
        .token(&token().await?)
        .json(json!({ "name": "Updated Name", "is_public": true, "description": null }))
        .await
        .assert_ok()
        .assert_json_path("success", true)
        .assert_json_path("data.name", "Updated Name")
        .assert_json_path("data.is_public", true)
        .assert_json_path("data.is_favorite", true)
        .assert_json_path("data.description", "Kept")
        .assert_json_structure(json!({ "data": note_structure() }));

    let note = Note::find_or_fail(note.id).await?;
    assert_eq!(note.name.as_deref(), Some("Updated Name"));
    assert!(note.is_public);
    Ok(())
}

#[laravel::test]
async fn patch_updates_too_and_tag_ids_replace_the_tags(app: Application) -> laravel::Result<()> {
    let note = Note::factory().create().await?;
    let old = Tag::factory().create().await?;
    let new = Tag::factory().create().await?;
    note.tags().attach(&old).await?;

    app.patch(format!("/api/notes/{}", note.id))
        .token(&token().await?)
        .json(json!({ "tag_ids": [new.id, new.id] }))
        .await
        .assert_ok()
        .assert_json_count_at("data.tags", 1)
        .assert_json_path("data.tags.0.id", new.id.to_string());
    Ok(())
}

#[laravel::test]
async fn can_delete_note_softly(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let (note, file) = note_with_file("keep.pdf").await?;
    let tag = Tag::factory().create().await?;
    note.tags().attach(&tag).await?;

    app.delete(format!("/api/notes/{}", note.id))
        .token(&token().await?)
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "success": true,
            "data": {
                "id": note.id,
                "deleted": true,
                "message": "Note deleted successfully.",
                "deleted_files_count": 0,
            },
        }));

    assert!(Note::find_or_fail(note.id).await?.deleted_at.is_some());
    assert!(File::find(file.id).await?.is_some());
    app.assert_database_count("taggable_relations", 1).await;
    Ok(())
}

#[laravel::test]
async fn writes_require_authentication(app: Application) -> laravel::Result<()> {
    let note = Note::factory().create().await?;
    let id = note.id;

    app.post("/api/notes")
        .json(json!({ "name": "Test" }))
        .await
        .assert_unauthorized();
    app.put(format!("/api/notes/{id}"))
        .json(json!({ "name": "Updated" }))
        .await
        .assert_unauthorized();
    app.patch(format!("/api/notes/{id}/toggle-pin"))
        .await
        .assert_unauthorized();
    app.delete(format!("/api/notes/{id}")).await.assert_unauthorized();
    app.get("/api/notes/deleted").await.assert_unauthorized();
    app.post(format!("/api/notes/{id}/restore")).await.assert_unauthorized();
    app.delete(format!("/api/notes/{id}/permanent"))
        .await
        .assert_unauthorized();
    app.post(format!("/api/notes/{id}/regenerate-summarize"))
        .await
        .assert_unauthorized();
    app.get(format!("/api/notes/{id}/files")).await.assert_unauthorized();
    app.post("/api/notes/check-link")
        .json(json!({ "url": "https://example.com" }))
        .await
        .assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn can_filter_notes(app: Application) -> laravel::Result<()> {
    create!(Note::factory() { name: "Apple Pie", is_public: true, is_favorite: true, is_pinned: false }).await?;
    create!(Note::factory() { name: "Banana Bread", is_public: false, is_favorite: false, is_pinned: true }).await?;
    create!(Note::factory() { name: "Cherry", description: "apple inside", link: "https://cherry.test", is_public: false }).await?;
    let token = token().await?;

    app.get("/api/notes?search=APPLE")
        .token(&token)
        .await
        .assert_json_count_at("data.notes", 2);
    app.get("/api/notes?search=cherry.test")
        .token(&token)
        .await
        .assert_json_count_at("data.notes", 1);
    app.get("/api/notes?is_public=true")
        .token(&token)
        .await
        .assert_json_path("data.notes.0.name", "Apple Pie");
    app.get("/api/notes?is_public=false&search=bread")
        .token(&token)
        .await
        .assert_json_count_at("data.notes", 1);
    app.get("/api/notes?is_favorite=true")
        .token(&token)
        .await
        .assert_json_count_at("data.notes", 1)
        .assert_json_path("data.notes.0.is_favorite", true);
    app.get("/api/notes?is_pinned=1")
        .token(&token)
        .await
        .assert_json_count_at("data.notes", 1)
        .assert_json_path("data.notes.0.is_pinned", true);
    Ok(())
}

#[laravel::test]
async fn can_filter_notes_by_tags(app: Application) -> laravel::Result<()> {
    let rust = Tag::factory().create().await?;
    let php = Tag::factory().create().await?;
    let both = create!(Note::factory() { name: "Both", is_public: true }).await?;
    let only_rust = create!(Note::factory() { name: "Rust", is_public: true }).await?;
    create!(Note::factory() { name: "None", is_public: true }).await?;
    both.tags().attach([&rust, &php]).await?;
    only_rust.tags().attach(&rust).await?;
    let token = token().await?;

    app.get(format!("/api/notes?tag={}", rust.id))
        .await
        .assert_json_count_at("data.notes", 2);
    app.get(format!(
        "/api/notes?include_tags={},{}",
        php.id,
        laravel::str::Uuid::max()
    ))
    .token(&token)
    .await
    .assert_json_count_at("data.notes", 1)
    .assert_json_path("data.notes.0.name", "Both");
    app.get(format!("/api/notes?exclude_tags={}", php.id))
        .token(&token)
        .await
        .assert_json_count_at("data.notes", 2);
    // Guests can't narrow by include/exclude.
    app.get(format!("/api/notes?include_tags={}", php.id))
        .await
        .assert_json_count_at("data.notes", 3);
    app.get("/api/notes?tag=not-a-uuid")
        .await
        .assert_json_count_at("data.notes", 0);
    Ok(())
}

#[laravel::test]
async fn lists_pinned_notes_first_then_sorts_and_paginates(app: Application) -> laravel::Result<()> {
    create!(Note::factory() { name: "Pinned", is_pinned: true, created_at: laravel::now().minus(1.day()) }).await?;
    create!(Note::factory() { name: "Older", created_at: laravel::now().minus(2.days()) }).await?;
    create!(Note::factory() { name: "Unpinned", created_at: laravel::now() }).await?;
    let token = token().await?;

    app.get("/api/notes")
        .token(&token)
        .await
        .assert_json_path("data.notes.0.name", "Pinned")
        .assert_json_path("data.notes.0.is_pinned", true)
        .assert_json_path("data.notes.1.name", "Unpinned")
        .assert_json_path("data.notes.2.name", "Older");
    app.get("/api/notes?sort_by=name&sort_order=ASC")
        .token(&token)
        .await
        .assert_json_path("data.notes.1.name", "Older")
        .assert_json_path("data.notes.2.name", "Unpinned");
    app.get("/api/notes?sort_by=bogus&sort_order=asc")
        .token(&token)
        .await
        .assert_json_path("data.notes.1.name", "Unpinned");
    app.get("/api/notes?limit=2&page=2")
        .token(&token)
        .await
        .assert_json_count_at("data.notes", 1)
        .assert_json_path("data.pagination.page", 2)
        .assert_json_path("data.pagination.limit", 2)
        .assert_json_path("data.pagination.totalPages", 2);
    app.get("/api/notes?limit=0")
        .token(&token)
        .await
        .assert_json_path("data.pagination.limit", 15);
    Ok(())
}

#[laravel::test]
async fn can_toggle_pin_on_a_note(app: Application) -> laravel::Result<()> {
    let note = create!(Note::factory() { is_pinned: false }).await?;
    let token = token().await?;

    app.patch(format!("/api/notes/{}/toggle-pin", note.id))
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("success", true)
        .assert_json_path("data.is_pinned", true)
        .assert_json_structure(json!({ "data": NOTE_KEYS }))
        .assert_json_missing_path("data.tags");
    assert!(Note::find_or_fail(note.id).await?.is_pinned);

    app.patch(format!("/api/notes/{}/toggle-pin", note.id))
        .token(&token)
        .await
        .assert_json_path("data.is_pinned", false);
    assert!(!Note::find_or_fail(note.id).await?.is_pinned);
    Ok(())
}

#[laravel::test]
async fn can_create_note_with_files(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("s3")?;

    let response = app
        .post("/api/notes")
        .token(&token().await?)
        .form([("name", "Test Note with File"), ("metadata[source]", "phone")])
        .attach("files[]", Attachment::fake("My Document.pdf", 100))
        .await;

    response
        .assert_created()
        .assert_json_path("data.name", "Test Note with File")
        .assert_json_count_at("data.files", 1)
        .assert_json_path("data.files.0.original_name", "My Document.pdf")
        .assert_json_path("data.files.0.related_type", "note")
        .assert_json_path("data.files.0.upload_source", "api")
        .assert_json_path("data.files.0.metadata.source", "phone")
        .assert_json_path("data.files.0.size", 102_400)
        .assert_json_structure(json!({ "data": { "files": { "*": FILE_KEYS } } }));
    let data = response.json()["data"].clone();
    assert!(data["files"][0]["presigned_url"].is_string());
    let filename = data["files"][0]["filename"].as_str().unwrap().to_owned();
    assert!(
        filename.starts_with("my-document-") && filename.ends_with(".pdf"),
        "{filename}"
    );

    let file = File::find_or_fail(data["files"][0]["id"].as_str().unwrap().parse::<laravel::str::Uuid>()?).await?;
    assert!(
        file.s3_key.starts_with("note/") && file.s3_key.ends_with(&filename),
        "{}",
        file.s3_key
    );
    assert_eq!(file.s3_etag.as_deref(), Some(""));
    assert_eq!(file.s3_location, file.s3_bucket);
    disk.assert_exists(&file.s3_key).await;
    Ok(())
}

#[laravel::test]
async fn files_are_limited_to_ten_of_ten_megabytes(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;

    app.post("/api/notes")
        .token(&token().await?)
        .form([("name", "Too big")])
        .attach("files[]", Attachment::fake("huge.pdf", 10_241))
        .await
        .assert_unprocessable()
        .assert_invalid(&["files"]);
    Ok(())
}

#[laravel::test]
async fn can_update_note_with_new_files(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let note = Note::factory().create().await?;

    app.put(format!("/api/notes/{}", note.id))
        .token(&token().await?)
        .form([("name", "Updated Note with Files")])
        .attach("files[]", Attachment::fake("new-document.pdf", 50))
        .await
        .assert_ok()
        .assert_json_count_at("data.files", 1)
        .assert_json_path("data.files.0.original_name", "new-document.pdf");
    Ok(())
}

#[laravel::test]
async fn can_delete_files_from_note_with_an_array(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("s3")?;
    let (note, file) = note_with_file("to-delete.pdf").await?;
    let (_, other_note_file) = note_with_file("not-yours.pdf").await?;

    app.put(format!("/api/notes/{}", note.id))
        .token(&token().await?)
        .json(json!({ "delete_file_ids": [file.id, other_note_file.id] }))
        .await
        .assert_ok()
        .assert_json_count_at("data.files", 0);

    assert!(File::find(file.id).await?.is_none());
    assert!(File::find(other_note_file.id).await?.is_some());
    disk.assert_missing(&file.s3_key).await;
    disk.assert_exists(&other_note_file.s3_key).await;
    Ok(())
}

#[laravel::test]
async fn delete_file_ids_may_be_a_json_string_in_a_multipart_form(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let (note, file) = note_with_file("old.pdf").await?;
    let delete_ids = json!([file.id]).to_string();

    app.put(format!("/api/notes/{}", note.id))
        .token(&token().await?)
        .form([("delete_file_ids", delete_ids.as_str())])
        .attach("files[]", Attachment::fake("new.pdf", 10))
        .await
        .assert_ok()
        .assert_json_count_at("data.files", 1)
        .assert_json_path("data.files.0.original_name", "new.pdf");

    assert!(File::find(file.id).await?.is_none());
    Ok(())
}

#[laravel::test]
async fn delete_file_ids_must_be_a_list(app: Application) -> laravel::Result<()> {
    let note = Note::factory().create().await?;
    let token = token().await?;

    for value in [json!("not json"), json!("{\"a\":1}"), json!(5)] {
        app.put(format!("/api/notes/{}", note.id))
            .token(&token)
            .json(json!({ "delete_file_ids": value }))
            .await
            .assert_unprocessable()
            .assert_invalid_messages(&[("delete_file_ids", "The delete file ids field must be an array.")]);
    }
    Ok(())
}

#[laravel::test]
async fn deleted_notes_are_listed_latest_first_with_tags(app: Application) -> laravel::Result<()> {
    let tag = Tag::factory().create().await?;
    let mut first = create!(Note::factory() { name: "First gone" }).await?;
    let mut second = create!(Note::factory() { name: "Second gone" }).await?;
    Note::factory().create().await?;
    first.tags().attach(&tag).await?;
    first.soft_delete().await?;
    app.travel(1.minutes());
    second.soft_delete().await?;
    let token = token().await?;

    app.get("/api/notes/deleted")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_count_at("data.notes", 2)
        .assert_json_path("data.notes.0.name", "Second gone")
        .assert_json_path("data.notes.1.tags.0.id", tag.id.to_string())
        .assert_json_missing_path("data.notes.0.files")
        .assert_json_structure(json!({ "data": pagination_structure() }));
    app.get(format!("/api/notes/deleted?tag={}", tag.id))
        .token(&token)
        .await
        .assert_json_count_at("data.notes", 1);
    app.get("/api/notes/deleted?search=second")
        .token(&token)
        .await
        .assert_json_count_at("data.notes", 1);
    Ok(())
}

#[laravel::test]
async fn a_deleted_note_can_be_restored(app: Application) -> laravel::Result<()> {
    let mut note = Note::factory().create().await?;
    note.soft_delete().await?;
    let token = token().await?;

    app.post(format!("/api/notes/{}/restore", note.id))
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("success", true)
        .assert_json_path("data.id", note.id.to_string())
        .assert_json_path("data.deleted_at", serde_json::Value::Null)
        .assert_json_structure(json!({ "data": note_structure() }));
    assert!(Note::find_or_fail(note.id).await?.deleted_at.is_none());

    app.post(format!("/api/notes/{}/restore", note.id))
        .token(&token)
        .await
        .assert_ok();
    app.post("/api/notes/nope/restore")
        .token(&token)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_note_can_be_deleted_permanently_with_its_files_and_tags(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("s3")?;
    let (mut note, file) = note_with_file("gone.pdf").await?;
    note.tags().attach(&Tag::factory().create().await?).await?;
    note.soft_delete().await?;
    let token = token().await?;

    app.delete(format!("/api/notes/{}/permanent", note.id))
        .token(&token)
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "success": true,
            "data": {
                "id": note.id,
                "deleted": true,
                "permanent": true,
                "message": "Note permanently deleted",
                "deleted_files_count": 1,
            },
        }));

    assert!(Note::find(note.id).await?.is_none());
    assert!(File::find(file.id).await?.is_none());
    disk.assert_missing(&file.s3_key).await;
    app.assert_database_count("taggable_relations", 0).await;
    app.delete(format!("/api/notes/{}/permanent", note.id))
        .token(&token)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn check_link_finds_exact_then_same_site_matches(app: Application) -> laravel::Result<()> {
    let exact = create!(Note::factory() { name: "Exact", link: "https://blog.example.com/post" }).await?;
    let site = create!(Note::factory() { name: "Site", link: "https://blog.example.com/other" }).await?;
    create!(Note::factory() { name: "Elsewhere", link: "https://other.test/post" }).await?;
    let mut trashed = create!(Note::factory() { link: "https://blog.example.com/post" }).await?;
    trashed.soft_delete().await?;

    app.post("/api/notes/check-link")
        .token(&token().await?)
        .json(json!({ "url": "https://blog.example.com/post" }))
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "success": true,
            "data": {
                "exists": true,
                "matches": [
                    { "id": exact.id, "name": "Exact", "link": "https://blog.example.com/post", "match_type": "exact" },
                    { "id": site.id, "name": "Site", "link": "https://blog.example.com/other", "match_type": "domain" },
                ],
            },
        }));
    Ok(())
}

#[laravel::test]
async fn check_link_without_matches_and_with_a_bad_url(app: Application) -> laravel::Result<()> {
    let token = token().await?;

    app.post("/api/notes/check-link")
        .token(&token)
        .json(json!({ "url": "https://nothing.test" }))
        .await
        .assert_ok()
        .assert_exact_json(json!({ "success": true, "data": { "exists": false, "matches": [] } }));
    app.post("/api/notes/check-link")
        .token(&token)
        .json(json!({ "url": "nope" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["url"]);
    Ok(())
}
