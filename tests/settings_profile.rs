//! soul's `tests/Feature/Settings/ProfileUpdateTest.php`, plus the `/settings` redirect and the
//! appearance page (inventory §14).

use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::User;

fn url(path: &str) -> String {
    format!("{}{path}", laravel::config().app.url)
}

#[laravel::test]
async fn settings_redirects_to_the_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings")
        .acting_as(&user)
        .await
        .assert_redirect_to("/settings/profile");
    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    for path in ["/settings/profile", "/settings/password", "/settings/appearance"] {
        app.get(path).await.assert_redirect_to(url("/login"));
    }
}

#[laravel::test]
async fn profile_page_is_displayed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/Profile")
        .equals("mustVerifyEmail", false)
        .equals("status", serde_json::Value::Null);
    Ok(())
}

#[laravel::test]
async fn appearance_page_is_displayed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/appearance")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/Appearance");
    Ok(())
}

#[laravel::test]
async fn profile_information_can_be_updated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Test User"), ("email", "test@example.com")])
        .await
        .assert_redirect_to(url("/settings/profile"))
        .assert_session_missing("errors");

    let user = User::find_or_fail(user.id).await?;
    assert_eq!(user.name, "Test User");
    assert_eq!(user.email, "test@example.com");
    assert!(user.email_verified_at.is_none());
    Ok(())
}

#[laravel::test]
async fn email_verification_status_is_unchanged_when_the_email_address_is_unchanged(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Test User"), ("email", user.email.as_str())])
        .await
        .assert_redirect_to(url("/settings/profile"))
        .assert_session_missing("errors");

    assert!(User::find_or_fail(user.id).await?.email_verified_at.is_some());
    Ok(())
}

#[laravel::test]
async fn the_email_is_stored_lowercase_so_login_still_finds_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Fariz"), ("email", "Fariz@Example.com")])
        .await
        .assert_redirect_to(url("/settings/profile"));

    assert_eq!(User::find_or_fail(user.id).await?.email, "fariz@example.com");
    Ok(())
}

#[laravel::test]
async fn the_email_must_be_valid_and_unused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(User::factory() { email: "taken@example.com" }).await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .from(&url("/settings/profile"))
        .form([("name", ""), ("email", "taken@example.com")])
        .await
        .assert_redirect_back_with_errors(&["name", "email"]);
    app.patch("/settings/profile")
        .acting_as(&user)
        .from(&url("/settings/profile"))
        .form([("name", "Fariz"), ("email", "not-an-email")])
        .await
        .assert_redirect_back_with_errors(&["email"]);
    Ok(())
}

#[laravel::test]
async fn user_can_delete_their_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_session_missing("errors")
        .assert_guest();

    assert!(User::find(user.id).await?.is_none());
    Ok(())
}

#[laravel::test]
async fn correct_password_must_be_provided_to_delete_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .from(&url("/settings/profile"))
        .form([("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    assert!(User::find(user.id).await?.is_some());
    Ok(())
}
