use laravel::hash;
use laravel::testing::prelude::*;

use app::models::User;

#[laravel::test]
async fn creates_an_admin_with_a_prompted_password(app: Application) -> laravel::Result<()> {
    app.command("user:create Fariz Fariz@Example.com --admin")
        .expects_password("Password", "secret-password")
        .expects_password("Confirm password", "secret-password")
        .await
        .assert_successful();

    let user = User::query()
        .filter(User::email.eq("fariz@example.com"))
        .first()
        .await?
        .expect("user");
    assert_eq!(user.name, "Fariz");
    assert!(user.is_admin);
    assert!(hash::check("secret-password", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn users_are_not_admin_by_default(app: Application) -> laravel::Result<()> {
    app.command("user:create Guest guest@example.com")
        .expects_password("Password", "secret-password")
        .expects_password("Confirm password", "secret-password")
        .await
        .assert_successful();

    let user = User::query()
        .filter(User::email.eq("guest@example.com"))
        .first()
        .await?
        .expect("user");
    assert!(!user.is_admin);

    Ok(())
}

#[laravel::test]
async fn refuses_mismatched_or_short_passwords(app: Application) -> laravel::Result<()> {
    app.command("user:create Fariz fariz@example.com")
        .expects_password("Password", "secret-password")
        .expects_password("Confirm password", "other-password")
        .await
        .assert_failed();
    // fariz.dev's /api/login requires at least 8 characters.
    app.command("user:create Fariz fariz@example.com")
        .expects_password("Password", "short")
        .expects_password("Confirm password", "short")
        .await
        .assert_failed();

    assert_eq!(User::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn refuses_a_taken_email(app: Application) -> laravel::Result<()> {
    User::factory()
        .state(|user, _| user.email("fariz@example.com"))
        .create()
        .await?;

    app.command("user:create Fariz fariz@example.com")
        .expects_password("Password", "secret-password")
        .expects_password("Confirm password", "secret-password")
        .await
        .assert_failed()
        .assert_error_output_contains("already exists");

    assert_eq!(User::query().count().await?, 1);

    Ok(())
}
