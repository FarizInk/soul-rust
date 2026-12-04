//! The admin `/temp-upload` page and the public `/files/{code}` share page (inventory §6), with
//! soul's `tests/Feature/FileShareTest.php`.

use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::Value;

use app::models::User;

mod support;

use support::{temp_file, temp_shortlink, url};

#[laravel::test]
async fn an_unknown_or_expired_share_link_shows_the_expired_page_with_a_404(app: Application) -> laravel::Result<()> {
    app.get("/files/does-not-exist")
        .await
        .assert_not_found()
        .assert_inertia()
        .component("file-share/index")
        .has_count("files", 0)
        .equals("shortlinkCode", "does-not-exist")
        .equals("expiresAt", Value::Null);
    Ok(())
}

#[laravel::test]
async fn an_expired_share_link_is_not_found_before_cleanup_runs(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let (_, file) = temp_file("a.txt", laravel::now().timestamp() + 1.hour()).await?;
    temp_shortlink("gone1234", &[file.id], laravel::now().timestamp() - 1.minutes()).await?;

    app.get("/files/gone1234")
        .await
        .assert_not_found()
        .assert_inertia()
        .component("file-share/index")
        .has_count("files", 0)
        .equals("shortlinkCode", "gone1234")
        .equals("expiresAt", Value::Null);
    Ok(())
}

#[laravel::test]
async fn a_share_link_shows_its_files_to_anyone(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let (_, file) = temp_file("report.pdf", laravel::now().timestamp() + 1.hour()).await?;
    let link = temp_shortlink("abcd1234", &[file.id], laravel::now().timestamp() + 2.hours()).await?;

    let page = app.get("/files/abcd1234").await;

    page.assert_ok()
        .assert_inertia()
        .component("file-share/index")
        .equals("shortlinkCode", "abcd1234")
        .equals("expiresAt", link.data["expires_at"].clone())
        .has_count("files", 1)
        .equals("files.0.id", file.id.to_string())
        .equals("files.0.original_name", "report.pdf")
        .equals("files.0.mime_type", "text/plain")
        .equals("files.0.size", 5)
        .has("files.0.presigned_url")
        .missing("files.0.s3_key");
    Ok(())
}

#[laravel::test]
async fn the_temp_upload_page_lists_recent_uploads_and_share_links(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let admin = User::factory().admin().create().await?;
    let (upload, file) = temp_file("a.txt", laravel::now().timestamp() + 1.hour()).await?;
    let link = temp_shortlink("abcd1234", &[file.id], laravel::now().timestamp() + 2.hours()).await?;

    app.get("/temp-upload")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("temp-upload/index")
        .has_count("recentUploads", 1)
        .equals("recentUploads.0.id", upload.id.to_string())
        .equals("recentUploads.0.data", upload.data.clone())
        .equals("recentUploads.0.expires_at", upload.data["expires_at"].clone())
        .equals(
            "recentUploads.0.created_at",
            upload.created_at.strftime("%Y-%m-%dT%H:%M:%S+00:00").to_string(),
        )
        .has_count("recentShortlinks", 1)
        .equals("recentShortlinks.0.id", link.id.to_string())
        .equals("recentShortlinks.0.shortlink_code", "abcd1234")
        .equals("recentShortlinks.0.file_ids", json!([file.id]))
        .equals("recentShortlinks.0.shortlink_url", url("/files/abcd1234"))
        .equals("recentShortlinks.0.expires_at", link.data["expires_at"].clone())
        .has("recentShortlinks.0.created_at");
    Ok(())
}

#[laravel::test]
async fn the_temp_upload_page_keeps_the_latest_twenty_of_each(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let admin = User::factory().admin().create().await?;
    for index in 0..21 {
        app.travel(1.seconds());
        let (_, file) = temp_file(&format!("{index}.txt"), laravel::now().timestamp() + 1.hour()).await?;
        temp_shortlink(
            &format!("code{index:04}"),
            &[file.id],
            laravel::now().timestamp() + 1.hour(),
        )
        .await?;
    }

    app.get("/temp-upload")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("recentUploads", 20)
        .has_count("recentShortlinks", 20)
        .equals("recentShortlinks.0.shortlink_code", "code0020")
        .equals("recentShortlinks.19.shortlink_code", "code0001");
    Ok(())
}

#[laravel::test]
async fn the_temp_upload_page_is_for_admins_only(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/temp-upload").await.assert_redirect_to(url("/login"));
    app.get("/temp-upload").acting_as(&user).await.assert_forbidden();
    Ok(())
}
