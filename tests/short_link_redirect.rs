//! soul's `tests/Feature/ShortLink/RedirectTest.php`.

use laravel::db;
use laravel::http::Method;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{ShortLink, ShortLinkClick};

const SAFARI_MAC: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Safari/605.1.15";

async fn link(slug: &str, destination: &str) -> laravel::Result<ShortLink> {
    create!(ShortLink::factory() { slug: slug, destination_url: destination }).await
}

async fn clicks() -> laravel::Result<Vec<ShortLinkClick>> {
    ShortLinkClick::query().get().await
}

#[laravel::test]
async fn redirects_with_302_and_no_store(app: Application) -> laravel::Result<()> {
    link("abc", "https://example.com/page").await?;

    app.get("/s/abc")
        .await
        .assert_found()
        .assert_redirect_to("https://example.com/page")
        .assert_header("cache-control", "no-store, max-age=0");

    Ok(())
}

#[laravel::test]
async fn slug_lookup_is_case_insensitive(app: Application) -> laravel::Result<()> {
    link("mylink", "https://example.com").await?;

    app.get("/s/MyLink").await.assert_redirect_to("https://example.com");

    Ok(())
}

#[laravel::test]
async fn missing_inactive_and_expired_links_return_404(app: Application) -> laravel::Result<()> {
    create!(ShortLink::factory() { slug: "off", is_active: false }).await?;
    create!(ShortLink::factory() { slug: "old", expires_at: laravel::now().minus(1.minute()) }).await?;

    for slug in ["nope", "off", "old", "bad_slug", &"a".repeat(65)] {
        app.get(format!("/s/{slug}")).await.assert_not_found();
    }

    assert!(clicks().await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn a_link_expiring_in_the_future_still_redirects(app: Application) -> laravel::Result<()> {
    create!(ShortLink::factory() {
        slug: "soon",
        destination_url: "https://example.com",
        expires_at: laravel::now().plus(1.hour()),
    })
    .await?;

    app.get("/s/soon").await.assert_redirect_to("https://example.com");

    Ok(())
}

#[laravel::test]
async fn incoming_query_merges_into_destination_and_keeps_fragment(app: Application) -> laravel::Result<()> {
    link("q", "https://example.com/a?ref=x&utm_source=old#top").await?;

    app.get("/s/q?utm_source=wa")
        .await
        .assert_redirect_to("https://example.com/a?ref=x&utm_source=wa#top");

    assert_eq!(clicks().await?[0].query_string.as_deref(), Some("utm_source=wa"));
    Ok(())
}

#[laravel::test]
async fn destination_is_untouched_when_there_is_no_incoming_query(app: Application) -> laravel::Result<()> {
    link("plain", "https://example.com/a?ref=x#top").await?;

    app.get("/s/plain")
        .await
        .assert_redirect_to("https://example.com/a?ref=x#top");

    assert_eq!(clicks().await?[0].query_string, None);
    Ok(())
}

#[laravel::test]
async fn human_click_is_recorded_and_counted(app: Application) -> laravel::Result<()> {
    let link = link("h", "https://example.com").await?;

    app.get("/s/h")
        .header("User-Agent", SAFARI_MAC)
        .header("CF-IPCountry", "SG")
        .header("Referer", "https://www.Twitter.com/x/status/1")
        .await
        .assert_found();

    let link = ShortLink::find_or_fail(link.id).await?;
    assert_eq!(link.clicks_count, 1);
    assert!(link.last_clicked_at.is_some());
    let click = &clicks().await?[0];
    assert_eq!(click.short_link_id, link.id);
    assert_eq!(click.country.as_deref(), Some("SG"));
    assert!(!click.is_bot);
    assert_eq!(click.browser.as_deref(), Some("Safari"));
    assert_eq!(click.os.as_deref(), Some("macOS"));
    assert_eq!(click.device_type, "desktop");
    assert_eq!(click.referrer_host.as_deref(), Some("twitter.com"));
    assert_eq!(
        click.referrer_url.as_deref(),
        Some("https://www.Twitter.com/x/status/1")
    );
    assert_eq!(click.visitor_hash.len(), 32);
    Ok(())
}

#[laravel::test]
async fn preview_bots_are_redirected_but_not_counted(app: Application) -> laravel::Result<()> {
    let link = link("b", "https://example.com").await?;

    app.get("/s/b")
        .header("User-Agent", "WhatsApp/2.23.20.0 A")
        .await
        .assert_redirect_to("https://example.com");

    let link = ShortLink::find_or_fail(link.id).await?;
    assert_eq!(link.clicks_count, 0);
    assert_eq!(link.last_clicked_at, None);
    let click = &clicks().await?[0];
    assert!(click.is_bot);
    assert_eq!(click.device_type, "bot");
    assert_eq!(click.browser, None);
    Ok(())
}

#[laravel::test]
async fn a_recording_failure_still_redirects(app: Application) -> laravel::Result<()> {
    let link = link("f", "https://example.com").await?;
    db::default_connection()?
        .query(
            "CREATE TRIGGER clicks_fail BEFORE INSERT ON short_link_clicks BEGIN SELECT RAISE(ABORT, 'db locked'); END",
        )
        .unprepared()
        .await?;

    app.get("/s/f")
        .header("User-Agent", SAFARI_MAC)
        .await
        .assert_redirect_to("https://example.com");

    assert_eq!(ShortLink::find_or_fail(link.id).await?.clicks_count, 0);
    Ok(())
}

#[laravel::test]
async fn the_redirect_does_not_start_a_session(app: Application) -> laravel::Result<()> {
    link("ns", "https://example.com").await?;

    app.get("/s/ns")
        .await
        .assert_found()
        .assert_header_missing("set-cookie");

    Ok(())
}

#[laravel::test]
async fn a_facebook_click_keeps_a_plus_encoded_destination_query_intact(app: Application) -> laravel::Result<()> {
    link("maps", "https://maps.example.com/?q=Monas+Jakarta").await?;

    app.get("/s/maps?fbclid=IwAR0abc")
        .await
        .assert_redirect_to("https://maps.example.com/?q=Monas+Jakarta&fbclid=IwAR0abc");

    Ok(())
}

#[laravel::test]
async fn head_requests_redirect_without_recording_a_click(app: Application) -> laravel::Result<()> {
    let link = link("head", "https://example.com").await?;

    app.request(Method::HEAD, "/s/head")
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0) Chrome/130.0 Safari/537.36")
        .await
        .assert_redirect_to("https://example.com");

    assert!(clicks().await?.is_empty());
    assert_eq!(ShortLink::find_or_fail(link.id).await?.clicks_count, 0);
    Ok(())
}

#[laravel::test]
async fn cloudflare_connecting_ip_wins_over_the_request_ip(app: Application) -> laravel::Result<()> {
    let visits = [
        ("ip1", [10, 0, 0, 1], None),
        ("ip2", [10, 0, 0, 2], None),
        ("ip3", [10, 0, 0, 1], Some("203.0.113.9")),
        ("ip4", [10, 0, 0, 2], Some("203.0.113.9")),
    ];
    let mut hashes = Vec::new();
    for (slug, ip, cloudflare_ip) in visits {
        let link = link(slug, "https://example.com").await?;
        let mut request = app.get(format!("/s/{slug}")).with_ip(ip).header("User-Agent", "X");
        if let Some(cloudflare_ip) = cloudflare_ip {
            request = request.header("CF-Connecting-IP", cloudflare_ip);
        }
        request.await.assert_found();

        let click = ShortLinkClick::first_where(ShortLinkClick::short_link_id.eq(link.id)).await?;
        hashes.push(click.map(|click| click.visitor_hash).unwrap_or_default());
    }

    assert_ne!(hashes[0], hashes[1]);
    assert_eq!(hashes[2], hashes[3]);
    assert_ne!(hashes[0], hashes[2]);
    Ok(())
}

#[laravel::test]
async fn a_destination_with_raw_utf8_still_redirects(app: Application) -> laravel::Result<()> {
    link("utf", "https://example.com/caf\u{e9}?q=M\u{fc}nchen").await?;

    app.get("/s/utf").await.assert_found().assert_header_present("location");

    Ok(())
}
