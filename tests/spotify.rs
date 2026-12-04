//! soul's Spotify connection (inventory §12, spec §4.14 + D8): the admin page, the OAuth round
//! trip and the public `GET /api/spotify/token` fariz.dev reads. soul has no Pest test for it.

use laravel::http::client::{self, Request};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::Value;

use app::models::{Metadata, User};
use app::rules::parse_php_date;

const TOKEN_URL: &str = "https://accounts.spotify.com/api/token";
const ACCESS: &str = concat!("BQ", "FixtureAccessToken");
const REFRESH: &str = concat!("AQ", "FixtureRefreshToken");

fn url(path: &str) -> String {
    format!("{}{path}", laravel::config().app.url)
}

async fn token_row(data: Value) -> laravel::Result<Metadata> {
    create!(Metadata {
        name: "spotify-token",
        data: data,
    })
    .await
}

async fn stored() -> laravel::Result<Value> {
    let rows = Metadata::query()
        .filter(Metadata::name.eq("spotify-token"))
        .get()
        .await?;
    assert_eq!(rows.len(), 1, "exactly one spotify-token row");
    Ok(rows.into_iter().next().unwrap().data)
}

fn expires_at(data: &Value) -> Timestamp {
    parse_php_date(data["expires_at"].as_str().expect("expires_at")).expect("an ISO date")
}

/// A token as soul's callback stored it (Carbon's JSON format).
fn php_token(expires_at: Timestamp) -> Value {
    json!({
        "access_token": ACCESS,
        "token_type": "Bearer",
        "expires_in": 3600,
        "refresh_token": REFRESH,
        "scope": "user-read-private user-read-currently-playing",
        "expires_at": expires_at.strftime("%Y-%m-%dT%H:%M:%S.%6fZ").to_string(),
    })
}

#[laravel::test]
async fn the_page_is_for_admins_only(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/spotify").await.assert_redirect_to(url("/login"));
    app.get("/spotify").acting_as(&user).await.assert_forbidden();
    app.post("/spotify/generate").acting_as(&user).await.assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn the_page_shows_the_scopes_and_creates_the_empty_token_row(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/spotify")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Spotify")
        .equals("scopes", json!(["user-read-private", "user-read-currently-playing"]))
        .equals("spotify.connected", false)
        .equals("spotify.token_type", "")
        .equals("spotify.scope", "")
        .satisfies("spotify.updated_at", |at: String| !at.is_empty());

    assert_eq!(stored().await?["access_token"], "");
    Ok(())
}

#[laravel::test]
async fn the_page_reports_a_connected_account(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    token_row(php_token(laravel::now().timestamp())).await?;

    app.get("/spotify")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("spotify.connected", true)
        .equals("spotify.token_type", "Bearer")
        .equals("spotify.scope", "user-read-private user-read-currently-playing");
    Ok(())
}

#[laravel::test]
async fn generate_sends_inertia_to_spotify_and_remembers_the_state(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let state = std::sync::Mutex::new(String::new());

    let response = app
        .post("/spotify/generate")
        .acting_as(&admin)
        .header("X-Inertia", "true")
        .json(json!({ "scopes": ["user-top-read", "user-read-private"] }))
        .await;
    response
        .assert_status(409)
        .assert_session_where("spotify_oauth_state", |value: String| {
            *state.lock().unwrap() = value;
            true
        });
    let location = response
        .headers()
        .get("x-inertia-location")
        .and_then(|value| value.to_str().ok())
        .expect("X-Inertia-Location")
        .to_owned();

    let location = url::Url::parse(&location).expect("a URL");
    assert_eq!(location.host_str(), Some("accounts.spotify.com"));
    assert_eq!(location.path(), "/authorize");
    let query: std::collections::HashMap<_, _> = location.query_pairs().into_owned().collect();
    assert_eq!(query["response_type"], "code");
    assert_eq!(query["client_id"], "spotify-client");
    assert_eq!(query["scope"], "user-top-read user-read-private");
    assert_eq!(query["redirect_uri"], "https://soul.test/spotify/callback");
    let state = state.into_inner().unwrap();
    assert!(state.len() >= 32);
    assert_eq!(query["state"], state);
    Ok(())
}

#[laravel::test]
async fn generate_falls_back_to_the_configured_scopes(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/spotify/generate")
        .acting_as(&admin)
        .header("X-Inertia", "true")
        .json(json!({ "scopes": [] }))
        .await
        .assert_status(409)
        .assert_header_contains(
            "x-inertia-location",
            "scope=user-read-private+user-read-currently-playing",
        );
    Ok(())
}

#[laravel::test]
async fn the_callback_stores_the_token_and_creates_the_row(app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "accounts.spotify.com/api/token",
            json!({
                "access_token": ACCESS,
                "token_type": "Bearer",
                "expires_in": 3600,
                "refresh_token": REFRESH,
                "scope": "user-read-private",
            }),
        )
        .prevent_stray_requests();

    app.get("/spotify/callback?code=auth-code&state=expected-state")
        .with_session(json!({ "spotify_oauth_state": "expected-state" }))
        .await
        .assert_redirect_to(url("/spotify"))
        .assert_session_has("success", "Spotify connected successfully!")
        .assert_session_missing("spotify_oauth_state");

    http.assert_sent(|request: &Request| {
        request.url() == TOKEN_URL
            && request.data()["code"] == "auth-code"
            && request.data()["grant_type"] == "authorization_code"
            && request.data()["redirect_uri"] == "https://soul.test/spotify/callback"
            && request.data()["client_id"] == "spotify-client"
            && request.data()["client_secret"] == "spotify-secret"
    });
    let data = stored().await?;
    assert_eq!(data["access_token"], ACCESS);
    assert_eq!(data["refresh_token"], REFRESH);
    assert_eq!(data["expires_in"], 3600);
    let expires = data["expires_at"].as_str().unwrap();
    assert!(expires.ends_with("+00:00"), "ISO 8601 with offset: {expires}");
    let in_an_hour = laravel::now().timestamp() + 3600.seconds();
    assert!((expires_at(&data).as_second() - in_an_hour.as_second()).abs() <= 5);
    Ok(())
}

#[laravel::test]
async fn the_callback_rejects_a_missing_or_wrong_state(app: Application) -> laravel::Result<()> {
    let http = client::fake().prevent_stray_requests();

    app.get("/spotify/callback?code=auth-code&state=forged")
        .with_session(json!({ "spotify_oauth_state": "expected-state" }))
        .await
        .assert_redirect_to(url("/spotify"))
        .assert_session_has("error", "Invalid OAuth state");
    app.get("/spotify/callback?code=auth-code")
        .await
        .assert_redirect_to(url("/spotify"))
        .assert_session_has("error", "Invalid OAuth state");

    http.assert_nothing_sent();
    app.assert_database_count("metadata", 0).await;
    Ok(())
}

#[laravel::test]
async fn the_callback_reports_spotify_errors(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("accounts.spotify.com/api/token", 400);
    let session = json!({ "spotify_oauth_state": "s" });

    app.get("/spotify/callback?error=access_denied&state=s")
        .with_session(session.clone())
        .await
        .assert_redirect_to(url("/spotify"))
        .assert_session_has("error", "OAuth error: access_denied");
    app.get("/spotify/callback?state=s")
        .with_session(session.clone())
        .await
        .assert_session_has("error", "Authorization code is required");
    app.get("/spotify/callback?code=bad&state=s")
        .with_session(session)
        .await
        .assert_session_has("error", "Failed to exchange code for token");
    Ok(())
}

#[laravel::test]
async fn token_without_a_connection_is_a_404(app: Application) -> laravel::Result<()> {
    app.get("/api/spotify/token")
        .await
        .assert_not_found()
        .assert_json(json!({
            "success": false,
            "error": {
                "code": "NO_TOKEN",
                "message": "No Spotify token available. Please connect Spotify first.",
            },
        }));
    assert_eq!(stored().await?["access_token"], "");

    app.get("/api/spotify/token").await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_fresh_token_is_returned_as_stored(app: Application) -> laravel::Result<()> {
    let http = client::fake().prevent_stray_requests();
    let token = php_token(laravel::now().timestamp() + 30.minutes());
    token_row(token.clone()).await?;

    app.get("/api/spotify/token")
        .header("Origin", "https://fariz.dev")
        .await
        .assert_ok()
        .assert_header("access-control-allow-origin", "*")
        .assert_json(json!({
            "success": true,
            "data": {
                "access_token": ACCESS,
                "token_type": "Bearer",
                "expires_at": token["expires_at"],
            },
        }));
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn an_expiring_token_is_refreshed_and_the_new_expiry_returned(app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "accounts.spotify.com/api/token",
            json!({
                "access_token": "new-access",
                "token_type": "Bearer",
                "expires_in": 3600,
                "scope": "user-read-private",
            }),
        )
        .prevent_stray_requests();
    // Inside the 60 second margin.
    token_row(php_token(laravel::now().timestamp() + 30.seconds())).await?;

    let response = app.get("/api/spotify/token").await;
    response
        .assert_ok()
        .assert_json_path("data.access_token", "new-access")
        .assert_json_path("data.token_type", "Bearer");

    http.assert_sent(|request: &Request| {
        request.url() == TOKEN_URL
            && request.data()["grant_type"] == "refresh_token"
            && request.data()["refresh_token"] == REFRESH
            && request.data()["client_id"] == "spotify-client"
            && request.data()["client_secret"] == "spotify-secret"
    });
    let data = stored().await?;
    assert_eq!(data["access_token"], "new-access");
    assert_eq!(data["refresh_token"], REFRESH, "Spotify sent no new refresh token");
    assert_eq!(response.json()["data"]["expires_at"], data["expires_at"]);
    assert!(expires_at(&data) > laravel::now().timestamp() + 50.minutes());
    Ok(())
}

#[laravel::test]
async fn a_failed_refresh_is_a_500(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("accounts.spotify.com/api/token", 400);
    token_row(php_token(laravel::now().timestamp() - 1.hour())).await?;

    app.get("/api/spotify/token")
        .await
        .assert_status(500)
        .assert_json(json!({
            "success": false,
            "error": { "code": "REFRESH_FAILED", "message": "Failed to refresh token" },
        }));
    assert_eq!(stored().await?["access_token"], ACCESS);
    Ok(())
}
