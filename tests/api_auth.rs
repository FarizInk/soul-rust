use laravel::db;
use laravel::http::Method;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

use app::models::{ApiKey, User};
use app::support::sanctum::{hash_token, issue_token};

/// A plain Sanctum token as soul stored it: 40 alphanumerics + 8 hex checksum.
const FIXTURE_PLAIN_TOKEN: &str = "FixturePlainToken0000000000000000000000000abcd1234";
// Two literals so secret scanners don't mistake it for a Stripe live key.
const FIXTURE_API_KEY: &str = concat!("sk_live_", "FixtureApiKey00000000000000000000000000000");

async fn fariz() -> laravel::Result<User> {
    create!(User::factory() { email: "fariz@example.com", password: "password1234" }).await
}

async fn login(app: &Application) -> String {
    let response = app
        .post("/api/login")
        .json(json!({ "email": "fariz@example.com", "password": "password1234" }))
        .await;
    response.assert_ok();
    response.json()["token"].as_str().expect("token").to_owned()
}

fn is_sanctum_token(token: &str) -> bool {
    let Some((id, plain)) = token.split_once('|') else {
        return false;
    };
    let (random, checksum) = plain.split_at(plain.len().min(40));
    !id.is_empty()
        && id.bytes().all(|b| b.is_ascii_digit())
        && random.len() == 40
        && random.bytes().all(|b| b.is_ascii_alphanumeric())
        && checksum.len() == 8
        && checksum.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

async fn me_status(app: &Application, authorization: &str) -> u16 {
    app.get("/api/me")
        .header("Authorization", authorization)
        .await
        .status()
        .as_u16()
}

async fn create_api_key(user: &User) -> laravel::Result<ApiKey> {
    create!(ApiKey {
        user_id: user.id,
        name: "cli",
        key: hash_token(FIXTURE_API_KEY),
        key_prefix: &FIXTURE_API_KEY[..12],
    })
    .await
}

#[laravel::test]
async fn login_returns_sanctum_format_token(app: Application) -> laravel::Result<()> {
    let user = fariz().await?;

    let response = app
        .post("/api/login")
        .json(json!({ "email": "fariz@example.com", "password": "password1234" }))
        .await;

    response
        .assert_ok()
        .assert_json_path("token_type", "Bearer")
        .assert_json_path("expires_in", 43200)
        .assert_json_path(
            "user",
            json!({ "id": user.id, "name": user.name, "email": user.email, "is_admin": false }),
        );
    let token = response.json()["token"].as_str().unwrap_or_default().to_owned();
    assert!(is_sanctum_token(&token), "`{token}` is not `<id>|<40 alnum><8 hex>`");

    Ok(())
}

#[laravel::test]
async fn issued_token_authenticates_me(app: Application) -> laravel::Result<()> {
    fariz().await?;
    let token = login(&app).await;

    app.get("/api/me")
        .header("Authorization", format!("Bearer {token}"))
        .await
        .assert_ok()
        .assert_json_path("email", "fariz@example.com")
        .assert_json_missing_path("password")
        .assert_json_missing_path("remember_token");

    Ok(())
}

#[laravel::test]
async fn issue_token_stores_only_the_hash(_app: Application) -> laravel::Result<()> {
    let user = fariz().await?;

    let token = issue_token(&user, "api-token").await?;

    let (id, plain) = token.split_once('|').expect("id|plain");
    let id: i64 = id.parse()?;
    let stored = db::query!("SELECT token FROM personal_access_tokens WHERE id = {id}")
        .scalar::<String>()
        .await?;
    assert_eq!(stored.as_deref(), Some(hash_token(plain).as_str()));
    let morph = db::query!("SELECT tokenable_type FROM personal_access_tokens WHERE id = {id}")
        .scalar::<String>()
        .await?;
    assert_eq!(morph.as_deref(), Some("App\\Models\\User"));

    Ok(())
}

#[laravel::test]
async fn old_sanctum_token_authenticates(app: Application) -> laravel::Result<()> {
    let user = fariz().await?;
    let (user_id, hash) = (user.id, hash_token(FIXTURE_PLAIN_TOKEN));
    db::query!(
        "INSERT INTO personal_access_tokens (tokenable_type, tokenable_id, name, token, abilities, created_at, updated_at)
         VALUES ('App\\Models\\User', {user_id}, 'api-token', {hash}, '[\"*\"]', '2026-01-01T00:00:00+00:00', '2026-01-01T00:00:00+00:00')"
    )
    .insert()
    .await?;
    let id = db::query!("SELECT id FROM personal_access_tokens")
        .scalar::<i64>()
        .await?
        .expect("row");

    let status = me_status(&app, &format!("Bearer {id}|{FIXTURE_PLAIN_TOKEN}")).await;

    assert_eq!(status, 200);
    let last_used = db::query!("SELECT last_used_at FROM personal_access_tokens WHERE id = {id}")
        .scalar::<Option<String>>()
        .await?
        .flatten();
    assert!(last_used.is_some(), "last_used_at was not set");

    Ok(())
}

#[laravel::test]
async fn api_key_authenticates_and_revoked_key_does_not(app: Application) -> laravel::Result<()> {
    let user = fariz().await?;
    let key = create_api_key(&user).await?;

    assert_eq!(me_status(&app, &format!("Bearer {FIXTURE_API_KEY}")).await, 200);
    let key_id = key.id;
    let last_used = db::query!("SELECT last_used_at FROM api_keys WHERE id = {key_id}")
        .scalar::<Option<String>>()
        .await?
        .flatten();
    assert!(last_used.is_some(), "api key last_used_at was not set");

    db::query!("UPDATE api_keys SET revoked_at = '2026-01-01T00:00:00+00:00'")
        .update()
        .await?;
    app.get("/api/me")
        .header("Authorization", format!("Bearer {FIXTURE_API_KEY}"))
        .await
        .assert_unauthorized()
        .assert_json(json!({ "message": "Invalid API key." }));

    Ok(())
}

#[laravel::test]
async fn missing_token_is_401_authentication_required(app: Application) {
    // fariz.dev doesn't always send `Accept: application/json`; soul answered JSON anyway.
    app.get("/api/me")
        .await
        .assert_unauthorized()
        .assert_json(json!({ "message": "Authentication required." }));
}

#[laravel::test]
async fn malformed_tokens_are_rejected_not_errors(app: Application) -> laravel::Result<()> {
    fariz().await?;
    let token = login(&app).await;

    for bad in [
        "",
        "|",
        "abc|xyz",
        "123|",
        "bearer-without-scheme",
        "999999|whatever",
        "9223372036854775808|x",
        "18446744073709551615|x",
    ] {
        let status = me_status(&app, &format!("Bearer {bad}")).await;
        assert_eq!(status, 401, "`Bearer {bad}`");
    }
    assert_eq!(me_status(&app, "bearer-without-scheme").await, 401);
    let (id, _) = token.split_once('|').expect("id|plain");
    assert_eq!(me_status(&app, &format!("Bearer {id}|wrong-plain")).await, 401);
    assert_eq!(me_status(&app, &format!("bearer {token}")).await, 200);

    Ok(())
}

#[laravel::test]
async fn expired_token_is_rejected(app: Application) -> laravel::Result<()> {
    fariz().await?;
    let token = login(&app).await;
    db::query!("UPDATE personal_access_tokens SET expires_at = '2020-01-01T00:00:00+00:00'")
        .update()
        .await?;

    assert_eq!(me_status(&app, &format!("Bearer {token}")).await, 401);

    Ok(())
}

#[laravel::test]
async fn logout_deletes_only_current_token(app: Application) -> laravel::Result<()> {
    fariz().await?;
    let first = login(&app).await;
    let second = login(&app).await;

    app.post("/api/logout")
        .header("Authorization", format!("Bearer {first}"))
        .await
        .assert_ok()
        .assert_json(json!({ "message": "Logged out successfully" }));

    assert_eq!(me_status(&app, &format!("Bearer {first}")).await, 401);
    assert_eq!(me_status(&app, &format!("Bearer {second}")).await, 200);
    let tokens = db::query!("SELECT COUNT(*) FROM personal_access_tokens")
        .scalar::<i64>()
        .await?;
    assert_eq!(tokens, Some(1));

    Ok(())
}

#[laravel::test]
async fn logout_with_api_key_keeps_key(app: Application) -> laravel::Result<()> {
    let user = fariz().await?;
    create_api_key(&user).await?;
    let token = login(&app).await;

    app.post("/api/logout")
        .header("Authorization", format!("Bearer {FIXTURE_API_KEY}"))
        .await
        .assert_ok();

    assert_eq!(me_status(&app, &format!("Bearer {FIXTURE_API_KEY}")).await, 200);
    assert_eq!(me_status(&app, &format!("Bearer {token}")).await, 200);

    Ok(())
}

#[laravel::test]
async fn wrong_password_is_401_invalid_credentials(app: Application) -> laravel::Result<()> {
    fariz().await?;

    for email in ["fariz@example.com", "nobody@example.com"] {
        app.post("/api/login")
            .json(json!({ "email": email, "password": "wrong-password" }))
            .await
            .assert_unauthorized()
            .assert_json(json!({ "message": "Invalid credentials" }));
    }

    Ok(())
}

#[laravel::test]
async fn login_validation_errors_are_422_json(app: Application) {
    let response = app
        .post("/api/login")
        .header("Accept", "application/json")
        .json(json!({ "email": "not-an-email", "password": "short" }))
        .await;

    response.assert_unprocessable();
    let body = response.json();
    assert!(body["message"].is_string(), "{body}");
    for field in ["email", "password"] {
        assert!(
            matches!(&body["errors"][field], Value::Array(messages) if !messages.is_empty()),
            "errors.{field} missing in {body}"
        );
    }
}

#[laravel::test]
async fn login_is_case_insensitive_on_email(app: Application) -> laravel::Result<()> {
    fariz().await?;

    app.post("/api/login")
        .json(json!({ "email": "Fariz@Example.COM", "password": "password1234" }))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn failed_logins_are_throttled(app: Application) -> laravel::Result<()> {
    fariz().await?;
    let attempt = json!({ "email": "fariz@example.com", "password": "wrong-password" });

    for _ in 0..5 {
        app.post("/api/login").json(attempt.clone()).await.assert_unauthorized();
    }

    app.post("/api/login").json(attempt).await.assert_too_many_requests();
    app.post("/api/login")
        .json(json!({ "email": "fariz@example.com", "password": "password1234" }))
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn cors_allows_any_origin_on_api(app: Application) {
    app.request(Method::OPTIONS, "/api/me")
        .header("Origin", "https://fariz.dev")
        .header("Access-Control-Request-Method", "GET")
        .header("Access-Control-Request-Headers", "authorization")
        .await
        .assert_header_present("access-control-allow-origin");
}
