use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::User;

/// fariz.dev's `POST /api/login` rejects shorter passwords (`min:8`).
const MIN_PASSWORD_LENGTH: usize = 8;

/// Create a user. Replaces creating users in Filament, which soul-rust dropped (spec §4.19).
#[command("user:create")]
pub async fn create_user(
    /// The user's display name.
    name: String,
    /// The login email address (stored lowercase).
    email: String,
    /// Give the user admin rights (backups, Spotify).
    #[arg(long)]
    admin: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let email = email.trim().to_lowercase();
    if !email.contains('@') {
        console.error(format!("`{email}` is not an email address."));
        return Ok(1);
    }

    let password = console.password("Password").required(true).await?;
    let confirmation = console.password("Confirm password").required(true).await?;
    if password != confirmation {
        console.error("The passwords do not match.");
        return Ok(1);
    }
    if password.chars().count() < MIN_PASSWORD_LENGTH {
        console.error(format!(
            "The password must be at least {MIN_PASSWORD_LENGTH} characters."
        ));
        return Ok(1);
    }

    if User::query().filter(User::email.eq(&email)).exists().await? {
        console.error(format!("A user with email `{email}` already exists."));
        return Ok(1);
    }

    create!(User {
        name: &name,
        email: &email,
        password: &password,
        is_admin: admin,
    })
    .await?;

    console.success(format!(
        "User `{email}` created{}.",
        if admin { " as admin" } else { "" }
    ));
    Ok(0)
}
