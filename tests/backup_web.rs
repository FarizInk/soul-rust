//! The admin `/backups` page (spec §4.15, inventory §13, D9). soul's backup Pest tests only cover
//! its SQL-dump `db:restore`; these pin the page, the list, downloads, deletes and the settings.
//! Creating and restoring need a database outside the test transaction: `tests/backup_restore.rs`.

use std::io::{Read, Write};

use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::Value;

use app::config::backups::Backups;
use app::models::{Metadata, User};

fn url(path: &str) -> String {
    format!("{}{path}", laravel::config().app.url)
}

fn folder() -> String {
    laravel::config().section::<Backups>().name()
}

async fn put(name: &str, contents: &str) -> laravel::Result<()> {
    storage::disk("backup")?
        .put(&format!("{}/{name}", folder()), contents.to_owned())
        .await
}

async fn stored_settings() -> laravel::Result<Option<Value>> {
    Ok(Metadata::query()
        .filter(Metadata::name.eq("auto-backup-setting"))
        .first()
        .await?
        .map(|row| row.data))
}

#[laravel::test]
async fn the_backup_pages_are_for_admins_only(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("backup")?;
    let user = User::factory().create().await?;

    app.get("/backups").await.assert_redirect_to(url("/login"));
    app.get("/backups").acting_as(&user).await.assert_forbidden();
    app.get("/backups/list").acting_as(&user).await.assert_forbidden();
    app.post("/backups").acting_as(&user).await.assert_forbidden();
    app.post("/backups/settings").acting_as(&user).await.assert_forbidden();
    app.get("/backups/x.sqlite.gz/download")
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.post("/backups/x.sqlite.gz/restore")
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.delete("/backups/x.sqlite.gz")
        .acting_as(&user)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn the_page_shows_the_disk_the_default_settings_and_the_schedule_zone(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    app.travel_to("2026-12-04T17:30:00Z".parse::<laravel::time::Timestamp>().unwrap());

    app.get("/backups")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("backups/index")
        .equals("disk", "local")
        .equals(
            "settings",
            json!({ "enabled": true, "schedule": "daily", "schedule_time": "00:00", "max_backups": 3 }),
        )
        .equals("server_time", "2026-12-05 00:30:00 WIB")
        .equals("auto_backup_disabled_reason", Value::Null);
    Ok(())
}

#[laravel::test]
async fn the_list_is_newest_first_and_marks_spatie_zips_as_legacy(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("backup")?;
    let admin = User::factory().admin().create().await?;
    let name = folder();
    put(&format!("{name}-2026-12-01-10-00-00.sqlite.gz"), "manual").await?;
    put(&format!("auto-{name}-2026-12-03-17-00-00.sqlite.gz"), "auto").await?;
    put("2026-11-30-00-00-01.zip", "spatie").await?;
    put("notes.txt", "not a backup").await?;
    storage::disk("backup")?
        .put("elsewhere/2026-12-04-00-00-00.sqlite.gz", "x".to_owned())
        .await?;

    app.get("/backups/list")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json(json!({
            "backups": [
                {
                    "name": format!("auto-{name}-2026-12-03-17-00-00.sqlite.gz"),
                    "path": format!("{name}/auto-{name}-2026-12-03-17-00-00.sqlite.gz"),
                    "size": 4,
                    "date": "2026-12-03T17:00:00Z",
                    "size_formatted": "4 B",
                    "legacy": false,
                },
                {
                    "name": format!("{name}-2026-12-01-10-00-00.sqlite.gz"),
                    "path": format!("{name}/{name}-2026-12-01-10-00-00.sqlite.gz"),
                    "size": 6,
                    "date": "2026-12-01T10:00:00Z",
                    "size_formatted": "6 B",
                    "legacy": false,
                },
                {
                    "name": "2026-11-30-00-00-01.zip",
                    "path": format!("{name}/2026-11-30-00-00-01.zip"),
                    "size": 6,
                    "date": "2026-11-30T00:00:01Z",
                    "size_formatted": "6 B",
                    "legacy": true,
                },
            ],
        }));
    Ok(())
}

/// An S3 bucket that lists one backup but refuses every `HeadObject`, like the intermittent 403s
/// the production bucket gives (a HEAD error has no body, so the SDK can't say more).
fn on_a_bucket_refusing_heads() -> Application {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut request = Vec::new();
            let mut buffer = [0; 4096];
            while !request.windows(4).any(|window| window == b"\r\n\r\n") {
                match stream.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(count) => request.extend_from_slice(&buffer[..count]),
                }
            }
            let response = if request.starts_with(b"HEAD ") {
                "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_owned()
            } else {
                let body = "<ListBucketResult><Name>backup</Name><IsTruncated>false</IsTruncated>\
                    <Contents><Key>Soul/auto-Soul-2026-12-06-17-00-01.sqlite.gz</Key><Size>1833119</Size></Contents>\
                    </ListBucketResult>";
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
            };
            let _ = stream.write_all(response.as_bytes());
        }
    });

    app::testing::configure()
        .with_envs([
            ("BACKUP_DISK", "s3"),
            ("AWS_BACKUP_BUCKET", "backup"),
            ("AWS_BACKUP_ENDPOINT", endpoint.as_str()),
            ("AWS_BACKUP_ACCESS_KEY_ID", "backup-key"),
            ("AWS_BACKUP_SECRET_ACCESS_KEY", "backup-secret"),
            ("AWS_BACKUP_USE_PATH_STYLE_ENDPOINT", "true"),
        ])
        .create()
}

#[laravel::test(app = on_a_bucket_refusing_heads)]
async fn a_backup_whose_size_cannot_be_read_is_still_listed(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/backups/list")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json(json!({
            "backups": [{
                "name": "auto-Soul-2026-12-06-17-00-01.sqlite.gz",
                "path": "Soul/auto-Soul-2026-12-06-17-00-01.sqlite.gz",
                "size": null,
                "date": "2026-12-06T17:00:01Z",
                "size_formatted": "—",
                "legacy": false,
            }],
        }));
    Ok(())
}

#[laravel::test]
async fn an_empty_disk_lists_nothing(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("backup")?;
    let admin = User::factory().admin().create().await?;

    app.get("/backups/list")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json(json!({ "backups": [] }));
    Ok(())
}

#[laravel::test]
async fn a_backup_downloads_as_an_attachment(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("backup")?;
    let admin = User::factory().admin().create().await?;
    let name = format!("{}-2026-12-01-10-00-00.sqlite.gz", folder());
    put(&name, "gzipped bytes").await?;

    let response = app.get(format!("/backups/{name}/download")).acting_as(&admin).await;
    response
        .assert_ok()
        .assert_download(&name)
        .assert_header("content-type", "application/gzip");
    assert_eq!(response.text(), "gzipped bytes");
    Ok(())
}

#[laravel::test]
async fn a_missing_backup_goes_back_with_an_error(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("backup")?;
    let admin = User::factory().admin().create().await?;

    for request in [
        app.get("/backups/nope.sqlite.gz/download"),
        app.delete("/backups/nope.sqlite.gz"),
        app.post("/backups/nope.sqlite.gz/restore"),
        app.get("/backups/..%2F.env/download"),
    ] {
        request
            .acting_as(&admin)
            .await
            .assert_redirect_to(url("/backups"))
            .assert_session_has("error", "Backup file not found.");
    }
    Ok(())
}

#[laravel::test]
async fn deleting_a_backup_removes_the_file(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("backup")?;
    let admin = User::factory().admin().create().await?;
    let name = format!("{}-2026-12-01-10-00-00.sqlite.gz", folder());
    put(&name, "x").await?;

    app.delete(format!("/backups/{name}"))
        .acting_as(&admin)
        .await
        .assert_redirect_to(url("/backups"))
        .assert_session_has("result", "Backup deleted successfully.");

    disk.assert_missing(&format!("{}/{name}", folder())).await;
    Ok(())
}

#[laravel::test]
async fn spatie_zips_cannot_be_restored(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("backup")?;
    let admin = User::factory().admin().create().await?;
    put("2026-11-30-00-00-01.zip", "spatie").await?;

    app.post("/backups/2026-11-30-00-00-01.zip/restore")
        .acting_as(&admin)
        .await
        .assert_redirect_to(url("/backups"))
        .assert_session_has(
            "error",
            "This backup is in the old format (.zip) and can't be restored here.",
        );

    disk.assert_exists(&format!("{}/2026-11-30-00-00-01.zip", folder()))
        .await;
    Ok(())
}

#[laravel::test]
async fn settings_are_validated_and_saved_in_souls_shape(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/backups/settings")
        .acting_as(&admin)
        .from(&url("/backups"))
        .json(json!({ "enabled": false, "schedule": "weekly", "schedule_time": "03:15", "max_backups": 7 }))
        .await
        .assert_redirect_to(url("/backups"))
        .assert_session_has("result", "Auto backup settings updated.");

    assert_eq!(
        stored_settings().await?,
        Some(json!({ "enabled": false, "schedule": "weekly", "schedule_time": "03:15", "max_backups": 7 }))
    );

    app.post("/backups/settings")
        .acting_as(&admin)
        .from(&url("/backups"))
        .json(json!({ "enabled": true, "schedule": "monthly", "schedule_time": "23:59", "max_backups": 100 }))
        .await
        .assert_session_has("result", "Auto backup settings updated.");
    assert_eq!(stored_settings().await?.unwrap()["schedule"], "monthly");
    app.assert_database_count("metadata", 1).await;
    Ok(())
}

#[laravel::test]
async fn invalid_settings_are_rejected(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    for (body, field) in [
        (
            json!({ "enabled": true, "schedule": "hourly", "schedule_time": "00:00", "max_backups": 3 }),
            "schedule",
        ),
        (
            json!({ "enabled": true, "schedule": "daily", "schedule_time": "24:00", "max_backups": 3 }),
            "schedule_time",
        ),
        (
            json!({ "enabled": true, "schedule": "daily", "schedule_time": "7am", "max_backups": 3 }),
            "schedule_time",
        ),
        (
            json!({ "enabled": true, "schedule": "daily", "schedule_time": "00:00", "max_backups": 0 }),
            "max_backups",
        ),
        (
            json!({ "enabled": true, "schedule": "daily", "schedule_time": "00:00", "max_backups": 101 }),
            "max_backups",
        ),
        (
            json!({ "enabled": "maybe", "schedule": "daily", "schedule_time": "00:00", "max_backups": 3 }),
            "enabled",
        ),
        (
            json!({ "schedule": "daily", "schedule_time": "00:00", "max_backups": 3 }),
            "enabled",
        ),
    ] {
        app.post("/backups/settings")
            .acting_as(&admin)
            .from(&url("/backups"))
            .json(body)
            .header("X-Inertia", "true")
            .header("Accept", "text/html, application/xhtml+xml")
            .await
            .assert_redirect_back_with_errors(&[field]);
    }
    assert_eq!(stored_settings().await?, None);
    Ok(())
}

#[laravel::test]
async fn stored_settings_from_soul_are_read_leniently(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    create!(Metadata {
        name: "auto-backup-setting",
        data: json!({ "enabled": "0", "schedule": "weekly", "schedule_time": "7:05", "max_backups": "5" }),
    })
    .await?;

    app.get("/backups").acting_as(&admin).await.assert_inertia().equals(
        "settings",
        json!({ "enabled": false, "schedule": "weekly", "schedule_time": "07:05", "max_backups": 5 }),
    );
    Ok(())
}
