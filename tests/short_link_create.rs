//! soul's `tests/Feature/ShortLink/CreateShortLinkTest.php`. The validator cases go
//! through `POST /api/links`, which validates with the same input struct.

use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::validation::Sometimes;

use app::actions::short_links::{self, SLUG_ALPHABET, StoreShortLink};
use app::models::{ShortLink, ShortLinkClick, User};
use app::support::sanctum::issue_token;

async fn admin_token() -> laravel::Result<String> {
    let admin = User::factory().admin().create().await?;

    issue_token(&admin, "api-token").await
}

fn input(destination_url: &str, slug: Option<&str>) -> StoreShortLink {
    StoreShortLink {
        destination_url: destination_url.to_owned(),
        slug: slug.map(str::to_owned),
        title: None,
        expires_at: None,
        is_active: Sometimes::Missing,
    }
}

#[laravel::test]
async fn creates_a_link_with_a_custom_slug_lowercased(_app: Application) -> laravel::Result<()> {
    let link = short_links::create(input("https://example.com", Some("My-Link"))).await?;

    assert_eq!(link.slug, "my-link");
    assert!(link.is_active);
    Ok(())
}

#[laravel::test]
async fn generates_a_6_char_unambiguous_slug_when_none_is_given(_app: Application) -> laravel::Result<()> {
    let link = short_links::create(input("https://example.com", None)).await?;

    assert_eq!(link.slug.len(), 6);
    assert!(link.slug.chars().all(|c| SLUG_ALPHABET.contains(c)), "{}", link.slug);
    Ok(())
}

fn app_with_fariz_base() -> Application {
    app::testing::configure()
        .with_env("SHORTLINK_BASE_URL", "https://fariz.dev/s/")
        .create()
}

#[laravel::test(app = app_with_fariz_base)]
async fn short_url_uses_the_configured_base_url(_app: Application) -> laravel::Result<()> {
    let link = create!(ShortLink::factory() { slug: "abc" }).await?;

    assert_eq!(link.short_url(), "https://fariz.dev/s/abc");
    Ok(())
}

#[laravel::test]
async fn short_url_defaults_to_app_url(_app: Application) -> laravel::Result<()> {
    let link = create!(ShortLink::factory() { slug: "abc" }).await?;

    assert_eq!(link.short_url(), format!("{}/s/abc", laravel::config().app.url));
    Ok(())
}

async fn store_status(app: &Application, admin: &str, body: serde_json::Value) -> TestResponse {
    app.post("/api/links").token(admin).json(body).await
}

#[laravel::test]
async fn destination_must_be_http_or_https(app: Application) -> laravel::Result<()> {
    let admin = admin_token().await?;

    for url in ["javascript:alert(1)", "ftp://example.com/x", "not a url"] {
        store_status(&app, &admin, json!({ "destination_url": url }))
            .await
            .assert_unprocessable()
            .assert_invalid_messages(&[("destination_url", "The destination url field must be a valid URL.")]);
    }
    store_status(&app, &admin, json!({}))
        .await
        .assert_invalid_messages(&[("destination_url", "The destination url field is required.")]);
    store_status(
        &app,
        &admin,
        json!({ "destination_url": format!("https://x.test/{}", "a".repeat(2040)) }),
    )
    .await
    .assert_invalid_messages(&[(
        "destination_url",
        "The destination url field must not be greater than 2048 characters.",
    )]);
    Ok(())
}

#[laravel::test]
async fn a_valid_http_destination_passes_validation(app: Application) -> laravel::Result<()> {
    let admin = admin_token().await?;

    store_status(&app, &admin, json!({ "destination_url": "https://example.com/a?b=c" }))
        .await
        .assert_created();
    Ok(())
}

#[laravel::test]
async fn slug_must_be_unique_and_match_the_allowed_pattern(app: Application) -> laravel::Result<()> {
    let admin = admin_token().await?;
    create!(ShortLink::factory() { slug: "taken" }).await?;

    store_status(
        &app,
        &admin,
        json!({ "destination_url": "https://x.test", "slug": "TAKEN" }),
    )
    .await
    .assert_invalid_messages(&[("slug", "The slug has already been taken.")]);
    for slug in ["has space".to_owned(), "UPPER_".to_owned(), "a".repeat(65)] {
        store_status(
            &app,
            &admin,
            json!({ "destination_url": "https://x.test", "slug": slug }),
        )
        .await
        .assert_invalid_messages(&[("slug", "The slug field format is invalid.")]);
    }
    Ok(())
}

#[laravel::test]
async fn a_blank_slug_gets_a_random_one_and_a_padded_one_is_trimmed(app: Application) -> laravel::Result<()> {
    let admin = admin_token().await?;

    let response = store_status(
        &app,
        &admin,
        json!({ "destination_url": "https://x.test", "slug": "  " }),
    )
    .await;
    response.assert_created();
    assert_eq!(response.json()["slug"].as_str().map(str::len), Some(6));

    store_status(
        &app,
        &admin,
        json!({ "destination_url": "https://x.test", "slug": "  Padded-Slug " }),
    )
    .await
    .assert_created()
    .assert_json_path("slug", "padded-slug");
    Ok(())
}

#[laravel::test]
async fn title_expiry_and_active_flag_are_validated(app: Application) -> laravel::Result<()> {
    let admin = admin_token().await?;

    store_status(
        &app,
        &admin,
        json!({
            "destination_url": "https://x.test",
            "title": "t".repeat(256),
            "expires_at": "not a date",
            "is_active": "maybe",
        }),
    )
    .await
    .assert_invalid_messages(&[
        ("title", "The title field must not be greater than 255 characters."),
        ("expires_at", "The expires at field must be a valid date."),
        ("is_active", "is active"),
    ]);
    store_status(
        &app,
        &admin,
        json!({ "destination_url": "https://x.test", "expires_at": "2020-01-01 00:00:00" }),
    )
    .await
    .assert_invalid_messages(&[("expires_at", "The expires at field must be a date after now.")]);
    Ok(())
}

#[laravel::test]
async fn expiry_accepts_the_formats_clients_send(app: Application) -> laravel::Result<()> {
    let admin = admin_token().await?;

    for (expires_at, stored) in [
        ("2099-12-31T10:00:00.000Z", "2099-12-31T10:00:00Z"),
        ("2099-12-31T17:00:00+07:00", "2099-12-31T10:00:00Z"),
        ("2099-12-31 10:00:00", "2099-12-31T10:00:00Z"),
        ("2099-12-31T10:00", "2099-12-31T10:00:00Z"),
        ("2099-12-31", "2099-12-31T00:00:00Z"),
    ] {
        store_status(
            &app,
            &admin,
            json!({ "destination_url": "https://x.test", "expires_at": expires_at }),
        )
        .await
        .assert_created()
        .assert_json_path("expires_at", stored)
        .assert_json_path("is_active", true);
    }

    store_status(
        &app,
        &admin,
        json!({ "destination_url": "https://x.test", "is_active": false }),
    )
    .await
    .assert_created()
    .assert_json_path("is_active", false);
    Ok(())
}

#[laravel::test]
async fn deleting_a_link_deletes_its_clicks(_app: Application) -> laravel::Result<()> {
    let link = ShortLink::factory().create().await?;
    create!(ShortLinkClick {
        short_link_id: link.id,
        clicked_at: laravel::now(),
        is_bot: false,
        visitor_hash: "h",
        device_type: "desktop",
    })
    .await?;

    short_links::delete(link).await?;

    assert_eq!(ShortLinkClick::query().count().await?, 0);
    Ok(())
}
