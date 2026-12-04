//! The public temp upload API (inventory §6) that fariz.dev's Temp Upload tool calls from another
//! origin: uploads, share links and the share link lookup, with decisions D4, D5 and D7.

use laravel::http::Method;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

use app::models::{File, Metadata, Note};

mod support;

use support::{temp_file, temp_shortlink, url};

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

fn is_carbon_json(value: &serde_json::Value) -> bool {
    value.as_str().is_some_and(|text| {
        text.len() == 27 && text.ends_with('Z') && text.as_bytes()[19] == b'.' && text.parse::<Timestamp>().is_ok()
    })
}

#[laravel::test]
async fn files_can_be_uploaded_by_anyone(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("s3")?;

    let response = app
        .post("/api/temp-upload/upload")
        .header("Accept", "application/json")
        .attach("files[]", Attachment::fake("Holiday Photo.png", 10))
        .attach("files[]", Attachment::fake("notes.txt", 1))
        .await;

    response
        .assert_created()
        .assert_json_path("success", true)
        .assert_json_path("data.name", "temp-file")
        .assert_json_path("data.data.file_count", 2)
        .assert_json_path("data.data.files.0.original_name", "Holiday Photo.png")
        .assert_json_path("data.files.0.original_name", "Holiday Photo.png")
        .assert_json_path("data.files.0.upload_source", "temp-upload")
        .assert_json_path("data.files.0.related_type", "metadata")
        .assert_json_path("data.files.1.original_name", "notes.txt")
        .assert_exact_json_structure(json!({
            "success": null,
            "data": {
                "id": null,
                "name": null,
                "data": {
                    "expires_at": null,
                    "file_count": null,
                    "files": { "*": ["id", "original_name", "filename", "mime_type", "size"] },
                    "uploaded_at": null,
                },
                "files": { "*": FILE_KEYS },
            },
        }));

    let body = response.json();
    let metadata_id = body["data"]["id"].as_str().unwrap().parse::<Uuid>().unwrap();
    assert!(
        is_carbon_json(&body["data"]["data"]["expires_at"]),
        "{}",
        body["data"]["data"]["expires_at"]
    );
    assert!(body["data"]["files"][0]["presigned_url"].is_string());
    assert_eq!(body["data"]["files"][0]["related_id"], metadata_id.to_string());

    let file = File::query()
        .filter(File::original_name.eq("Holiday Photo.png"))
        .first()
        .await?
        .unwrap();
    assert_eq!(file.related_id, metadata_id);
    assert!(file.s3_key.starts_with("temp/"), "{}", file.s3_key);
    assert!(
        file.filename.starts_with("holiday-photo-") && file.filename.ends_with(".png"),
        "{}",
        file.filename
    );
    disk.assert_exists(&file.s3_key).await;

    let metadata = Metadata::find(metadata_id).await?.unwrap();
    let expires_at = metadata.data["expires_at"]
        .as_str()
        .unwrap()
        .parse::<Timestamp>()
        .unwrap();
    let seconds_left = expires_at.as_second() - laravel::now().timestamp().as_second();
    assert!((24 * 3600 - 60..=24 * 3600).contains(&seconds_left), "{seconds_left}");
    Ok(())
}

#[laravel::test]
async fn uploads_bigger_than_the_default_form_limit_are_accepted(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;

    app.post("/api/temp-upload/upload")
        .attach("files[]", Attachment::fake("video.mp4", 17 * 1024))
        .await
        .assert_created()
        .assert_json_path("data.files.0.size", 17 * 1024 * 1024);
    Ok(())
}

#[laravel::test]
async fn uploads_are_validated(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;

    app.post("/api/temp-upload/upload")
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["files"]);

    let mut eleven = app.post("/api/temp-upload/upload");
    for index in 0..11 {
        eleven = eleven.attach("files[]", Attachment::fake(format!("{index}.txt"), 1));
    }
    eleven.await.assert_unprocessable().assert_invalid(&["files"]);
    assert_eq!(File::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn uploads_are_rate_limited_per_ip(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;

    for _ in 0..10 {
        app.post("/api/temp-upload/upload")
            .json(json!({}))
            .await
            .assert_unprocessable();
    }

    app.post("/api/temp-upload/upload")
        .header("Origin", "https://fariz.dev")
        .attach("files[]", Attachment::fake("late.txt", 1))
        .await
        .assert_too_many_requests()
        .assert_header_present("retry-after")
        .assert_header("access-control-allow-origin", "*")
        .assert_json_path("message", "Too Many Attempts.");

    app.post("/api/temp-upload/upload")
        .with_ip([203, 0, 113, 7])
        .attach("files[]", Attachment::fake("other.txt", 1))
        .await
        .assert_created();

    app.travel(1.minutes());
    app.post("/api/temp-upload/upload")
        .attach("files[]", Attachment::fake("later.txt", 1))
        .await
        .assert_created();
    Ok(())
}

#[laravel::test]
async fn fariz_dev_may_call_the_api_from_another_origin(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;

    for (path, method) in [
        ("/api/temp-upload/upload", "POST"),
        ("/api/temp-upload/shortlink", "POST"),
    ] {
        app.request(Method::OPTIONS, path)
            .header("Origin", "https://fariz.dev")
            .header("Access-Control-Request-Method", method)
            .header("Access-Control-Request-Headers", "accept, content-type")
            .await
            .assert_header("access-control-allow-origin", "*")
            .assert_header_present("access-control-allow-methods");
    }

    app.post("/api/temp-upload/upload")
        .header("Origin", "https://fariz.dev")
        .header("Accept", "application/json")
        .attach("files[]", Attachment::fake("cv.pdf", 2))
        .await
        .assert_created()
        .assert_header("access-control-allow-origin", "*");
    Ok(())
}

#[laravel::test]
async fn a_share_link_can_be_created_for_uploaded_files(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let (_, first) = temp_file("a.txt", laravel::now().timestamp() + 1.hour()).await?;
    let (_, second) = temp_file("b.txt", laravel::now().timestamp() + 1.hour()).await?;

    let response = app
        .post("/api/temp-upload/shortlink")
        .header("Origin", "https://fariz.dev")
        .json(json!({ "file_ids": [second.id, first.id] }))
        .await;

    response
        .assert_created()
        .assert_header("access-control-allow-origin", "*")
        .assert_json_path("success", true)
        .assert_json_path("data.file_ids", json!([second.id, first.id]))
        .assert_exact_json_structure(json!({
            "success": null,
            "data": ["id", "shortlink_code", "shortlink_url", "file_ids", "expires_at"],
        }));

    let body = response.json();
    let code = body["data"]["shortlink_code"].as_str().unwrap();
    assert_eq!(code.len(), 8);
    assert!(
        code.bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit()),
        "{code}"
    );
    assert_eq!(body["data"]["shortlink_url"], url(&format!("/files/{code}")));
    assert!(is_carbon_json(&body["data"]["expires_at"]));

    let metadata = Metadata::find(body["data"]["id"].as_str().unwrap().parse::<Uuid>().unwrap())
        .await?
        .unwrap();
    assert_eq!(metadata.name, "temp-shortlink");
    assert_eq!(metadata.data["shortlink_code"], code);
    assert!(is_carbon_json(&metadata.data["created_at"]));
    Ok(())
}

#[laravel::test]
async fn share_links_only_accept_temp_uploads(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let (_, upload) = temp_file("a.txt", laravel::now().timestamp() + 1.hour()).await?;
    let note = Note::factory().create().await?;
    let attachment = create!(File {
        original_name: "private.pdf",
        filename: "private.pdf",
        mime_type: "application/pdf",
        size: 5,
        s3_key: "note/2026/12/04/private.pdf",
        s3_location: "bucket",
        s3_bucket: "bucket",
        s3_region: "us-east-1",
        related_type: "note",
        related_id: note.id,
        upload_source: "api",
    })
    .await?;

    app.post("/api/temp-upload/shortlink")
        .json(json!({ "file_ids": [upload.id, attachment.id] }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["file_ids.1"]);
    app.post("/api/temp-upload/shortlink")
        .json(json!({ "file_ids": [laravel::str::uuid()] }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["file_ids.0"]);
    assert_eq!(
        Metadata::query()
            .filter(Metadata::name.eq("temp-shortlink"))
            .count()
            .await?,
        0
    );
    Ok(())
}

#[laravel::test]
async fn share_links_are_validated(app: Application) -> laravel::Result<()> {
    app.post("/api/temp-upload/shortlink")
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["file_ids"]);
    app.post("/api/temp-upload/shortlink")
        .json(json!({ "file_ids": [] }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["file_ids"]);
    let too_many: Vec<Uuid> = (0..51).map(|_| laravel::str::uuid()).collect();
    app.post("/api/temp-upload/shortlink")
        .json(json!({ "file_ids": too_many }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["file_ids"]);
    Ok(())
}

#[laravel::test]
async fn a_share_link_lists_its_files_with_fresh_urls(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let (_, first) = temp_file("a.txt", laravel::now().timestamp() + 1.hour()).await?;
    let (_, second) = temp_file("b.txt", laravel::now().timestamp() + 1.hour()).await?;
    let link = temp_shortlink(
        "abcd1234",
        &[second.id, first.id],
        laravel::now().timestamp() + 1.hour(),
    )
    .await?;

    let response = app
        .get("/api/temp-upload/shortlink/abcd1234")
        .header("Origin", "https://fariz.dev")
        .await;

    response
        .assert_ok()
        .assert_header("access-control-allow-origin", "*")
        .assert_json_path("success", true)
        .assert_json_path("data.shortlink_code", "abcd1234")
        .assert_json_path("data.expires_at", link.data["expires_at"].clone())
        .assert_json_path("data.files.0.id", second.id.to_string())
        .assert_json_path("data.files.1.id", first.id.to_string())
        .assert_exact_json_structure(json!({
            "success": null,
            "data": { "shortlink_code": null, "expires_at": null, "files": { "*": FILE_KEYS } },
        }));
    assert!(
        response.json()["data"]["files"][0]["presigned_url"]
            .as_str()
            .is_some_and(|url| url.contains("temp/2026/12/04/b.txt"))
    );
    Ok(())
}

#[laravel::test]
async fn unknown_and_expired_share_links_are_not_found(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let (_, file) = temp_file("a.txt", laravel::now().timestamp() + 1.hour()).await?;
    temp_shortlink("expired1", &[file.id], laravel::now().timestamp() - 1.minutes()).await?;
    let not_found = json!({
        "success": false,
        "error": { "code": "NOT_FOUND", "message": "Shortlink not found or expired" },
    });

    for code in ["missing1", "expired1"] {
        app.get(format!("/api/temp-upload/shortlink/{code}"))
            .await
            .assert_not_found()
            .assert_exact_json(not_found.clone());
    }
    Ok(())
}
