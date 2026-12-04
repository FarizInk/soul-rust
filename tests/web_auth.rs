use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;

use app::http::middleware::is_admin;
use app::models::User;

/// `php -r 'echo password_hash("secret-password", PASSWORD_BCRYPT, ["cost" => 4]);'`
const PHP_HASH_OF_SECRET_PASSWORD: &str = "$2y$04$HM7z/bBk4avPyilCMFWd2.dkyudYsM/AkzL3v2XZhBZiAJgvl/LMG";

async fn user_with_password(email: &str, password: &str) -> laravel::Result<User> {
    create!(User::factory() { email: email, password: password }).await
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_log_in_and_reach_dashboard(app: Application) -> laravel::Result<()> {
    let user = user_with_password("fariz@example.com", "password").await?;

    let response = app
        .post("/login")
        .form([("email", "fariz@example.com"), ("password", "password")])
        .await;

    response.assert_redirect_to("/dashboard").assert_authenticated_as(&user);
    app.get("/dashboard")
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .component("Dashboard");

    Ok(())
}

#[laravel::test]
async fn json_login_answers_like_fortify(app: Application) -> laravel::Result<()> {
    user_with_password("fariz@example.com", "password").await?;

    app.post("/login")
        .json(serde_json::json!({ "email": "fariz@example.com", "password": "password" }))
        .await
        .assert_ok()
        .assert_json(serde_json::json!({ "two_factor": false }));

    Ok(())
}

#[laravel::test]
async fn php_bcrypt_hash_logs_in(app: Application) -> laravel::Result<()> {
    let user = user_with_password("fariz@example.com", "unused").await?;
    db::query!("UPDATE users SET password = {PHP_HASH_OF_SECRET_PASSWORD}")
        .update()
        .await?;

    app.post("/login")
        .form([("email", "fariz@example.com"), ("password", "secret-password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn login_is_case_insensitive_on_email(app: Application) -> laravel::Result<()> {
    let user = user_with_password("fariz@example.com", "password").await?;

    app.post("/login")
        .form([("email", "  Fariz@Example.com "), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn wrong_password_fails_and_sixth_attempt_is_throttled(app: Application) -> laravel::Result<()> {
    user_with_password("fariz@example.com", "password").await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", "fariz@example.com"), ("password", "wrong-password")])
            .await
            .assert_invalid_messages(&[("email", "These credentials do not match our records.")])
            .assert_guest();
    }

    // Even the right password is refused while throttled, like Fortify.
    app.post("/login")
        .form([("email", "fariz@example.com"), ("password", "password")])
        .await
        .assert_invalid_messages(&[("email", "Too many login attempts.")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn logout_ends_the_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_page_renders_for_guests(app: Application) {
    app.get("/login")
        .await
        .assert_inertia()
        .component("auth/Login")
        .equals("canRegister", false);
}

#[laravel::test]
async fn home_renders_index(app: Application) {
    app.get("/").await.assert_inertia().component("Index");
}

#[laravel::test]
async fn inertia_shares_auth_user_and_flash(app: Application) -> laravel::Result<()> {
    let user = User::factory().admin().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("name", "Soul")
        .equals("auth.user.email", user.email.as_str())
        .equals("auth.user.is_admin", true)
        .missing("auth.user.password")
        .missing("auth.user.remember_token")
        .has("flash")
        .equals("flash.result", serde_json::Value::Null)
        .equals("sidebarOpen", true)
        .has("errors")
        .equals("notesData.chart", serde_json::json!([0, 0, 0, 0, 0, 0, 0]))
        .equals("finance.balance", 0);

    Ok(())
}

fn app_with_admin_probe() -> Application {
    app::testing::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.middleware(is_admin).group(|route| {
                    route.get("/__admin-probe", async || "admin only");
                });
            });
        })
        .create()
}

#[laravel::test(app = app_with_admin_probe)]
async fn non_admin_json_request_gets_forbidden_shape(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;

    app.get("/__admin-probe")
        .acting_as(&user)
        .header("Accept", "application/json")
        .await
        .assert_forbidden()
        .assert_json(serde_json::json!({
            "success": false,
            "error": { "code": "FORBIDDEN", "message": "Admin access required" }
        }));
    app.get("/__admin-probe").acting_as(&user).await.assert_forbidden();
    app.get("/__admin-probe")
        .header("Accept", "application/json")
        .await
        .assert_forbidden();
    app.get("/__admin-probe")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("admin only");

    Ok(())
}

#[laravel::test]
async fn removed_auth_routes_are_gone(app: Application) {
    for path in [
        "/register",
        "/two-factor-challenge",
        "/user/two-factor-authentication",
        "/email/verify",
    ] {
        app.get(path).await.assert_not_found();
    }
}
