//! `/api/files*` and `GET /api/notes/{note}/files` (inventory §5). soul's versions always 500'd
//! against a real bucket (decision D3), so these pin the shape soul meant to return.

use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

use app::models::{File, Note};

mod support;

use support::token;

const DETAIL_KEYS: [&str; 10] = [
    "id",
    "original_name",
    "filename",
    "mime_type",
    "size",
    "presigned_url",
    "upload_source",
    "metadata",
    "created_at",
    "updated_at",
];

async fn stored_file(note: &Note, name: &str, age_minutes: i64) -> laravel::Result<File> {
    let key = format!("note/2026/12/04/{name}");
    storage::disk("s3")?.put(&key, "bytes").await?;

    create!(File {
        original_name: name,
        filename: name,
        mime_type: "text/plain",
        size: 5,
        s3_key: key,
        s3_location: "bucket",
        s3_bucket: "bucket",
        s3_region: "us-east-1",
        related_type: "note",
        related_id: note.id,
        created_at: laravel::now().minus(age_minutes.minutes()),
    })
    .await
}

#[laravel::test]
async fn files_can_be_uploaded(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("s3")?;
    let note = Note::factory().create().await?;
    let related_id = note.id.to_string();

    let response = app
        .post("/api/files/upload")
        .token(&token().await?)
        .form([
            ("related_type", "event"),
            ("related_id", related_id.as_str()),
            ("metadata[a]", "b"),
        ])
        .attach("files[]", Attachment::fake("Photo One.png", 10))
        .attach("files[]", Attachment::fake("notes.txt", 1))
        .await;

    response
        .assert_created()
        .assert_json_path("success", true)
        .assert_json_path("data.count", 2)
        .assert_json_path("data.files.0.original_name", "Photo One.png")
        .assert_json_path("data.files.0.upload_source", "api")
        .assert_json_path("data.files.0.metadata.a", "b")
        .assert_exact_json_structure(
            json!({ "success": null, "data": { "count": null, "files": { "*": DETAIL_KEYS } } }),
        );
    let file = File::query()
        .filter(File::original_name.eq("Photo One.png"))
        .first()
        .await?
        .unwrap();
    assert_eq!(file.related_type, "event");
    assert!(file.s3_key.starts_with("event/"), "{}", file.s3_key);
    disk.assert_exists(&file.s3_key).await;
    assert!(response.json()["data"]["files"][0]["presigned_url"].is_string());
    Ok(())
}

#[laravel::test]
async fn uploads_are_validated(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let token = token().await?;

    app.post("/api/files/upload")
        .token(&token)
        .json(json!({ "related_type": "invoice", "related_id": "nope" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["files", "related_type", "related_id"]);
    Ok(())
}

#[laravel::test]
async fn a_file_can_be_shown_with_a_presigned_url(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let note = Note::factory().create().await?;
    let file = stored_file(&note, "readme.txt", 0).await?;

    let response = app.get(format!("/api/files/{}", file.id)).token(&token().await?).await;

    response
        .assert_ok()
        .assert_json_path("data.id", file.id.to_string())
        .assert_json_path("data.original_name", "readme.txt")
        .assert_exact_json_structure(json!({ "success": null, "data": DETAIL_KEYS }));
    assert!(
        response.json()["data"]["presigned_url"]
            .as_str()
            .is_some_and(|url| url.contains("note/2026/12/04/readme.txt"))
    );
    Ok(())
}

#[laravel::test]
async fn a_file_can_be_deleted_from_the_bucket_and_the_database(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("s3")?;
    let note = Note::factory().create().await?;
    let file = stored_file(&note, "old.txt", 0).await?;

    app.delete(format!("/api/files/{}", file.id))
        .token(&token().await?)
        .await
        .assert_ok()
        .assert_exact_json(json!({ "success": true, "data": { "id": file.id, "deleted": true } }));

    assert!(File::find(file.id).await?.is_none());
    disk.assert_missing(&file.s3_key).await;
    Ok(())
}

#[laravel::test]
async fn a_notes_files_are_listed_newest_first(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let note = Note::factory().create().await?;
    let older = stored_file(&note, "older.txt", 10).await?;
    let newer = stored_file(&note, "newer.txt", 1).await?;
    stored_file(&Note::factory().create().await?, "other.txt", 0).await?;

    app.get(format!("/api/notes/{}/files", note.id))
        .token(&token().await?)
        .await
        .assert_ok()
        .assert_json_path("data.count", 2)
        .assert_json_path("data.files.0.id", newer.id.to_string())
        .assert_json_path("data.files.1.id", older.id.to_string())
        .assert_exact_json_structure(
            json!({ "success": null, "data": { "count": null, "files": { "*": DETAIL_KEYS } } }),
        );
    Ok(())
}

#[laravel::test]
async fn file_routes_need_a_token_and_an_existing_file(app: Application) -> laravel::Result<()> {
    let missing = laravel::str::Uuid::max();

    app.post("/api/files/upload").await.assert_unauthorized();
    app.get(format!("/api/files/{missing}")).await.assert_unauthorized();
    app.delete(format!("/api/files/{missing}")).await.assert_unauthorized();
    app.get(format!("/api/files/{missing}"))
        .token(&token().await?)
        .await
        .assert_not_found();
    Ok(())
}
