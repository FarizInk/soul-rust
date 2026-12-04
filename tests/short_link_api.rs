//! soul's `tests/Feature/ShortLink/ShortLinkApiTest.php`, plus the JSON contract.

use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{ApiKey, ShortLink, User};
use app::support::sanctum::{hash_token, issue_token};

// Two literals so secret scanners don't mistake it for a Stripe live key.
const FIXTURE_API_KEY: &str = concat!("sk_live_", "FixtureLinksKey000000000000000000000000000");

async fn admin_token() -> laravel::Result<String> {
    let admin = User::factory().admin().create().await?;

    issue_token(&admin, "api-token").await
}

async fn plain_api_key_for(user: &User) -> laravel::Result<&'static str> {
    create!(ApiKey {
        user_id: user.id,
        name: "test",
        key: hash_token(FIXTURE_API_KEY),
        key_prefix: &FIXTURE_API_KEY[..12],
    })
    .await?;

    Ok(FIXTURE_API_KEY)
}

#[laravel::test]
async fn admin_can_create_list_update_toggle_and_delete_links(app: Application) -> laravel::Result<()> {
    let admin = admin_token().await?;

    let created = app
        .post("/api/links")
        .token(&admin)
        .json(json!({ "destination_url": "https://example.com", "slug": "CV" }))
        .await;
    created
        .assert_created()
        .assert_json_path("slug", "cv")
        .assert_json_path("short_url", format!("{}/s/cv", laravel::config().app.url));
    let id = created.json()["id"].as_str().unwrap_or_default().to_owned();

    app.get("/api/links?search=cv")
        .token(&admin)
        .await
        .assert_ok()
        .assert_json_matches(|json| json.has_count("data", 1).etc());
    app.get(format!("/api/links/{id}"))
        .token(&admin)
        .await
        .assert_ok()
        .assert_json_path("slug", "cv");
    app.patch(format!("/api/links/{id}"))
        .token(&admin)
        .json(json!({ "title": "My CV" }))
        .await
        .assert_ok()
        .assert_json_path("title", "My CV")
        .assert_json_path("slug", "cv");
    app.put(format!("/api/links/{id}"))
        .token(&admin)
        .json(json!({ "destination_url": "https://example.com/cv" }))
        .await
        .assert_ok()
        .assert_json_path("destination_url", "https://example.com/cv")
        .assert_json_path("title", "My CV");
    app.patch(format!("/api/links/{id}/toggle"))
        .token(&admin)
        .await
        .assert_ok()
        .assert_json_path("is_active", false);
    app.delete(format!("/api/links/{id}"))
        .token(&admin)
        .await
        .assert_no_content();

    assert_eq!(ShortLink::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn links_serialize_every_column_and_the_short_url(app: Application) -> laravel::Result<()> {
    let admin = admin_token().await?;
    let link = create!(ShortLink::factory() { slug: "shape", title: "Shape" }).await?;

    app.get(format!("/api/links/{}", link.id))
        .token(&admin)
        .await
        .assert_ok()
        .assert_json_matches(|json| {
            json.equals("id", link.id.to_string())
                .equals("slug", "shape")
                .has("destination_url")
                .equals("title", "Shape")
                .equals("is_active", true)
                .equals("expires_at", serde_json::Value::Null)
                .equals("clicks_count", 0)
                .equals("last_clicked_at", serde_json::Value::Null)
                .has("created_at")
                .has("updated_at")
                .has("short_url")
        });
    Ok(())
}

#[laravel::test]
async fn index_is_paginated_latest_first_and_searchable(app: Application) -> laravel::Result<()> {
    let admin = admin_token().await?;
    create!(ShortLink::factory() { slug: "older", created_at: laravel::now().minus(1.day()) }).await?;
    create!(ShortLink::factory() { slug: "newer" }).await?;

    app.get("/api/links")
        .token(&admin)
        .await
        .assert_ok()
        .assert_json_path("data.0.slug", "newer")
        .assert_json_path("per_page", 20)
        .assert_json_path("current_page", 1)
        .assert_json_path("total", 2)
        .assert_json_matches(|json| {
            json.has("data")
                .has("first_page_url")
                .has("from")
                .has("last_page")
                .has("last_page_url")
                .has("links")
                .has("next_page_url")
                .has("path")
                .has("prev_page_url")
                .has("to")
                .etc()
        });
    app.get("/api/links?search=old")
        .token(&admin)
        .await
        .assert_json_matches(|json| json.has_count("data", 1).etc());
    Ok(())
}

#[laravel::test]
async fn pagination_keeps_the_search_in_page_urls(app: Application) -> laravel::Result<()> {
    let admin = admin_token().await?;
    ShortLink::factory().count(21).create().await?;

    let response = app.get("/api/links?search=http").token(&admin).await;
    response.assert_ok().assert_json_path("last_page", 2);
    let next = response.json()["next_page_url"].as_str().unwrap_or_default().to_owned();
    assert!(next.contains("search=http") && next.contains("page=2"), "{next}");
    Ok(())
}

#[laravel::test]
async fn stats_endpoint_returns_the_stats_shape(app: Application) -> laravel::Result<()> {
    let admin = admin_token().await?;
    let link = ShortLink::factory().create().await?;

    app.get(format!("/api/links/{}/stats?range=7d", link.id))
        .token(&admin)
        .await
        .assert_ok()
        .assert_json_path("range", "7d")
        .assert_json_path("timezone", "Asia/Jakarta")
        .assert_json_matches(|json| {
            json.has_count("daily", 7)
                .has("totals.clicks")
                .has("totals.unique_visitors")
                .has("totals.bot_clicks")
                .has("referrers")
                .has("countries")
                .has("devices")
                .has("browsers")
                .has("os")
                .etc()
        });
    app.get(format!("/api/links/{}/stats", link.id))
        .token(&admin)
        .await
        .assert_json_path("range", "30d");
    Ok(())
}

#[laravel::test]
async fn an_admin_api_key_works(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/api/links")
        .token(plain_api_key_for(&admin).await?)
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn non_admin_users_and_their_api_keys_are_forbidden(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let user_token = issue_token(&user, "api-token").await?;

    app.get("/api/links")
        .token(&user_token)
        .header("Accept", "application/json")
        .await
        .assert_forbidden();
    app.get("/api/links")
        .token(plain_api_key_for(&user).await?)
        .header("Accept", "application/json")
        .await
        .assert_forbidden()
        .assert_json(json!({
            "success": false,
            "error": { "code": "FORBIDDEN", "message": "Admin access required" },
        }));
    Ok(())
}

#[laravel::test]
async fn guests_get_401(app: Application) {
    app.get("/api/links")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized()
        .assert_json(json!({ "message": "Authentication required." }));
}

#[laravel::test]
async fn updating_to_a_slug_that_is_already_taken_fails_validation(app: Application) -> laravel::Result<()> {
    let admin = admin_token().await?;
    create!(ShortLink::factory() { slug: "taken" }).await?;
    let link = create!(ShortLink::factory() { slug: "mine" }).await?;

    app.patch(format!("/api/links/{}", link.id))
        .token(&admin)
        .json(json!({ "slug": "TAKEN" }))
        .await
        .assert_invalid(&["slug"]);
    app.patch(format!("/api/links/{}", link.id))
        .token(&admin)
        .json(json!({ "slug": "MINE" }))
        .await
        .assert_ok()
        .assert_json_path("slug", "mine");
    app.patch(format!("/api/links/{}", link.id))
        .token(&admin)
        .json(json!({ "slug": "" }))
        .await
        .assert_invalid_messages(&[("slug", "The slug field is required.")]);
    Ok(())
}

#[laravel::test]
async fn update_allows_a_past_expiry_and_clearing_fields(app: Application) -> laravel::Result<()> {
    let admin = admin_token().await?;
    let link = create!(ShortLink::factory() { title: "Old" }).await?;

    app.patch(format!("/api/links/{}", link.id))
        .token(&admin)
        .json(json!({ "expires_at": "2020-01-01 00:00:00", "title": null }))
        .await
        .assert_ok()
        .assert_json_path("expires_at", "2020-01-01T00:00:00Z")
        .assert_json_path("title", serde_json::Value::Null);
    Ok(())
}

#[laravel::test]
async fn creating_with_a_javascript_destination_is_rejected(app: Application) -> laravel::Result<()> {
    let admin = admin_token().await?;

    app.post("/api/links")
        .token(&admin)
        .json(json!({ "destination_url": "javascript:alert(1)" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["destination_url"]);
    Ok(())
}

#[laravel::test]
async fn unknown_links_are_404(app: Application) -> laravel::Result<()> {
    let admin = admin_token().await?;

    for path in [
        "/api/links/00000000-0000-0000-0000-000000000000",
        "/api/links/not-a-uuid/stats",
    ] {
        app.get(path).token(&admin).await.assert_not_found();
    }
    Ok(())
}
