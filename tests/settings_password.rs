//! soul's `tests/Feature/Settings/PasswordUpdateTest.php`, plus the 6/minute throttle and the
//! production password rule (inventory §14, spec §4.1).

use laravel::hash;
use laravel::testing::prelude::*;

use app::models::User;

fn url(path: &str) -> String {
    format!("{}{path}", laravel::config().app.url)
}

#[laravel::test]
async fn password_update_page_is_displayed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/password")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/Password");
    Ok(())
}

#[laravel::test]
async fn password_can_be_updated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .from(&url("/settings/password"))
        .form([
            ("current_password", "password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to(url("/settings/password"))
        .assert_session_missing("errors");

    let user = User::find_or_fail(user.id).await?;
    assert!(hash::check("new-password", &user.password).await);
    Ok(())
}

#[laravel::test]
async fn correct_password_must_be_provided_to_update_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .from(&url("/settings/password"))
        .form([
            ("current_password", "wrong-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);
    Ok(())
}

#[laravel::test]
async fn the_new_password_must_be_confirmed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .from(&url("/settings/password"))
        .form([
            ("current_password", "password"),
            ("password", "new-password"),
            ("password_confirmation", "other-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"]);
    Ok(())
}

#[laravel::test]
async fn password_updates_are_throttled_to_six_a_minute(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..6 {
        app.put("/settings/password")
            .acting_as(&user)
            .from(&url("/settings/password"))
            .form([("current_password", "wrong-password")])
            .await
            .assert_redirect_back_with_errors(&["current_password"]);
    }
    app.put("/settings/password")
        .acting_as(&user)
        .from(&url("/settings/password"))
        .form([("current_password", "wrong-password")])
        .await
        .assert_status(429);
    Ok(())
}

/// Tests can't run as `production` (`refresh_database` refuses), so install its rule directly.
fn production() -> Application {
    app::testing::configure()
        .with_services(|app| {
            app.instance(app::PRODUCTION_PASSWORD_RULE);
        })
        .create()
}

#[laravel::test(app = production)]
async fn production_requires_a_strong_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let attempt = |password: &'static str| {
        app.put("/settings/password")
            .acting_as(&user)
            .from(&url("/settings/password"))
            .form([
                ("current_password", "password"),
                ("password", password),
                ("password_confirmation", password),
            ])
    };

    attempt("new-password")
        .await
        .assert_redirect_back_with_errors(&["password"]);
    attempt("Correct-Horse-9")
        .await
        .assert_redirect_to(url("/settings/password"))
        .assert_session_missing("errors");
    Ok(())
}
