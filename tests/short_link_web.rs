//! soul's `tests/Feature/ShortLink/ShortLinkWebTest.php`.

use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{ShortLink, User};

async fn admin() -> laravel::Result<User> {
    User::factory().admin().create().await
}

fn links_url(query: &str) -> String {
    format!("{}/links{query}", laravel::config().app.url)
}

#[laravel::test]
async fn index_shows_links_with_the_selected_link_stats(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let old = create!(ShortLink::factory() { created_at: laravel::now().minus(1.day()) }).await?;
    let new = ShortLink::factory().create().await?;

    app.get(format!("/links?link={}&range=7d", old.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("links/index")
        .has_count("links", 2)
        .equals("links.0.id", new.id.to_string())
        .equals("links.0.short_url", new.short_url())
        .equals("selected.id", old.id.to_string())
        .equals("stats.range", "7d")
        .has_count("stats.daily", 7)
        .equals("filters.range", "7d")
        .equals("filters.search", "")
        .equals("shortBase", format!("{}/s", laravel::config().app.url));
    Ok(())
}

#[laravel::test]
async fn index_selects_the_newest_link_by_default_and_filters_by_search(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    create!(ShortLink::factory() { slug: "alpha", created_at: laravel::now().minus(1.day()) }).await?;
    let beta = create!(ShortLink::factory() { slug: "beta" }).await?;

    app.get("/links")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("selected.id", beta.id.to_string())
        .equals("stats.range", "30d");
    app.get("/links?search=%20alp%20&range=bogus")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("links", 1)
        .equals("links.0.slug", "alpha")
        .equals("filters.search", "alp")
        .equals("filters.range", "30d");
    Ok(())
}

#[laravel::test]
async fn index_with_no_links_has_no_selection(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    app.get("/links")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("links", 0)
        .equals("selected", serde_json::Value::Null)
        .equals("stats", serde_json::Value::Null);
    Ok(())
}

#[laravel::test]
async fn an_unknown_selected_link_shows_no_stats(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    ShortLink::factory().create().await?;

    for link in ["not-a-uuid", "00000000-0000-0000-0000-000000000000"] {
        app.get(format!("/links?link={link}"))
            .acting_as(&admin)
            .await
            .assert_inertia()
            .has_count("links", 1)
            .equals("selected", serde_json::Value::Null)
            .equals("stats", serde_json::Value::Null);
    }
    Ok(())
}

#[laravel::test]
async fn store_creates_a_link_and_selects_it(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    let response = app
        .post("/links")
        .acting_as(&admin)
        .form([
            ("destination_url", "https://example.com"),
            ("slug", "hi"),
            ("title", ""),
            ("expires_at", ""),
        ])
        .await;

    let link = ShortLink::first_where(ShortLink::slug.eq("hi")).await?.or_abort(404)?;
    response
        .assert_redirect_to(links_url(&format!("?link={}", link.id)))
        .assert_session_has("success", "Short link created.");
    assert_eq!(link.title, None);
    Ok(())
}

#[laravel::test]
async fn store_with_an_invalid_destination_returns_errors(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    app.post("/links")
        .acting_as(&admin)
        .from("/links")
        .form([("destination_url", "javascript:alert(1)")])
        .await
        .assert_redirect_back_with_errors(&["destination_url"]);
    Ok(())
}

#[laravel::test]
async fn update_changes_the_link_and_keeps_it_selected(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let link = create!(ShortLink::factory() { slug: "a" }).await?;

    app.put(format!("/links/{}", link.id))
        .acting_as(&admin)
        .form([("slug", "b"), ("title", "Bee")])
        .await
        .assert_redirect_to(links_url(&format!("?link={}", link.id)))
        .assert_session_has("success", "Short link updated.");

    let link = ShortLink::find_or_fail(link.id).await?;
    assert_eq!(link.slug, "b");
    assert_eq!(link.title.as_deref(), Some("Bee"));
    Ok(())
}

#[laravel::test]
async fn toggle_and_destroy_work_from_the_page(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let link = ShortLink::factory().create().await?;

    app.patch(format!("/links/{}/toggle", link.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to(links_url(&format!("?link={}", link.id)))
        .assert_session_has("success", "Link turned off.");
    assert!(!ShortLink::find_or_fail(link.id).await?.is_active);
    app.patch(format!("/links/{}/toggle", link.id))
        .acting_as(&admin)
        .await
        .assert_session_has("success", "Link is live again.");

    app.delete(format!("/links/{}", link.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to(links_url(""))
        .assert_session_has("success", "Short link deleted.");
    assert_eq!(ShortLink::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn non_admins_cannot_open_the_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/links").acting_as(&user).await.assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get("/links").await.assert_redirect_to("/login");
}
