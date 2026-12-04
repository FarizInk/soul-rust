use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::User;

/// soul sits behind Cloudflare: without trusted proxies every client shares the
/// proxy's IP, so 5 bad passwords from anyone would lock Fariz out of login.
fn behind_proxy() -> Application {
    app::testing::configure().with_env("TRUSTED_PROXIES", "*").create()
}

#[laravel::test(app = behind_proxy)]
async fn login_throttle_is_per_forwarded_client(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "fariz@example.com", password: "password1234" }).await?;
    let wrong = json!({ "email": "fariz@example.com", "password": "wrong-password" });

    for _ in 0..5 {
        app.post("/api/login")
            .header("X-Forwarded-For", "203.0.113.7")
            .json(wrong.clone())
            .await
            .assert_unauthorized();
    }
    app.post("/api/login")
        .header("X-Forwarded-For", "203.0.113.7")
        .json(wrong)
        .await
        .assert_too_many_requests();

    app.post("/api/login")
        .header("X-Forwarded-For", "198.51.100.9")
        .json(json!({ "email": "fariz@example.com", "password": "password1234" }))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test(app = behind_proxy)]
async fn redirects_keep_https_behind_tls_proxy(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "fariz@example.com", password: "password1234" }).await?;

    app.post("/login")
        .header("X-Forwarded-Proto", "https")
        .form([("email", "fariz@example.com"), ("password", "password1234")])
        .await
        .assert_header_contains("location", "https://");

    Ok(())
}
