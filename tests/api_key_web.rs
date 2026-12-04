//! soul's `Web\ApiKeyController` (`/api-keys`, inventory §1 "API keys"). soul has no Pest test for
//! it, so these pin the behaviour the page and `ApiTokenGuard` rely on.

use std::sync::Mutex;

use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{ApiKey, User};
use app::support::sanctum::hash_token;

const KEY_PREFIX: &str = concat!("sk_live", "_");

fn url(path: &str) -> String {
    format!("{}{path}", laravel::config().app.url)
}

async fn key_for(user: &User, name: &str, plain: &str) -> laravel::Result<ApiKey> {
    create!(ApiKey {
        user_id: user.id,
        name: name,
        key: hash_token(plain),
        key_prefix: &plain[..12],
    })
    .await
}

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get("/api-keys").await.assert_redirect_to(url("/login"));
    app.post("/api-keys")
        .form([("name", "cli")])
        .await
        .assert_redirect_to(url("/login"));
}

#[laravel::test]
async fn index_lists_only_my_keys_newest_first(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let other = User::factory().create().await?;
    let old_plain = concat!("sk_live_", "OldFixture000000000000000000000000000000");
    let old = key_for(&me, "old", old_plain).await?;
    ApiKey::query()
        .filter(ApiKey::id.eq(old.id))
        .update()
        .created_at(Some(laravel::now().minus(2.days())))
        .last_used_at(Some(laravel::now().minus(3.hours())))
        .revoked_at(Some(laravel::now()))
        .await?;
    let new = key_for(
        &me,
        "new",
        concat!("sk_live_", "NewFixture000000000000000000000000000000"),
    )
    .await?;
    key_for(
        &other,
        "theirs",
        concat!("sk_live_", "TheirFixture0000000000000000000000000000"),
    )
    .await?;

    let hash = hash_token(old_plain);
    let created = laravel::now().minus(2.days()).strftime("%d %b %Y").to_string();
    app.get("/api-keys")
        .acting_as(&me)
        .await
        .assert_inertia()
        .component("api-keys/index")
        .has_count("apiKeys", 2)
        .equals("apiKeys.0.id", new.id)
        .equals("apiKeys.0.last_used_at", serde_json::Value::Null)
        .equals("apiKeys.0.revoked_at", serde_json::Value::Null)
        .equals("apiKeys.1.name", "old")
        .equals(
            "apiKeys.1.key_prefix",
            format!("{}...{}", &old_plain[..12], &hash[hash.len() - 4..]),
        )
        .equals("apiKeys.1.last_used_at", "3 hours ago")
        .satisfies("apiKeys.1.revoked_at", |at: String| !at.is_empty())
        .equals("apiKeys.1.created_at", created)
        .missing("apiKeys.0.key");

    Ok(())
}

#[laravel::test]
async fn creating_a_key_flashes_the_plain_key_once_and_it_authenticates(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let flashed = Mutex::new(serde_json::Value::Null);

    app.post("/api-keys")
        .acting_as(&me)
        .from(&url("/api-keys"))
        .form([("name", "fariz.dev")])
        .await
        .assert_redirect_to(url("/api-keys"))
        .assert_session_where("newKey", |key: serde_json::Value| {
            *flashed.lock().unwrap() = key;
            true
        });

    let flashed = flashed.into_inner().unwrap();
    let plain = flashed["key"].as_str().expect("plain key").to_owned();
    let stored = ApiKey::query().first().await?.expect("a key");
    assert_eq!(flashed["id"], stored.id);
    assert_eq!(flashed["name"], "fariz.dev");
    assert!(plain.starts_with(KEY_PREFIX));
    assert_eq!(plain.len(), KEY_PREFIX.len() + 40);
    assert!(plain[KEY_PREFIX.len()..].bytes().all(|b| b.is_ascii_alphanumeric()));
    assert_eq!(stored.key, hash_token(&plain));
    assert_eq!(stored.key_prefix, plain[..12]);
    assert_eq!(stored.user_id, me.id);

    app.get("/api/me")
        .header("Authorization", format!("Bearer {plain}"))
        .await
        .assert_ok()
        .assert_json_path("id", me.id);

    Ok(())
}

#[laravel::test]
async fn a_key_needs_a_name(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;

    app.post("/api-keys")
        .acting_as(&me)
        .from(&url("/api-keys"))
        .form([("name", "")])
        .await
        .assert_redirect_back_with_errors(&["name"]);
    app.post("/api-keys")
        .acting_as(&me)
        .from(&url("/api-keys"))
        .form([("name", "x".repeat(256))])
        .await
        .assert_redirect_back_with_errors(&["name"]);
    app.assert_database_count("api_keys", 0).await;

    Ok(())
}

#[laravel::test]
async fn revoking_a_key_stops_it_working(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let plain = concat!("sk_live_", "RevokeFixture000000000000000000000000000");
    let key = key_for(&me, "cli", plain).await?;

    app.delete(format!("/api-keys/{}", key.id))
        .acting_as(&me)
        .from(&url("/api-keys"))
        .await
        .assert_redirect_to(url("/api-keys"))
        .assert_session_has("success", "API key revoked.");

    assert!(ApiKey::find_or_fail(key.id).await?.revoked_at.is_some());
    app.get("/api/me")
        .header("Authorization", format!("Bearer {plain}"))
        .await
        .assert_status(401)
        .assert_json_path("message", "Invalid API key.");

    Ok(())
}

#[laravel::test]
async fn someone_elses_key_is_not_found(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let other = User::factory().create().await?;
    let theirs = key_for(
        &other,
        "theirs",
        concat!("sk_live_", "TheirFixture0000000000000000000000000000"),
    )
    .await?;

    app.delete(format!("/api-keys/{}", theirs.id))
        .acting_as(&me)
        .await
        .assert_not_found();
    app.delete("/api-keys/not-a-number")
        .acting_as(&me)
        .await
        .assert_not_found();
    assert!(ApiKey::find_or_fail(theirs.id).await?.revoked_at.is_none());

    Ok(())
}
