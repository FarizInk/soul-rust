//! `/settings/password` (soul's `Settings\PasswordController`, inventory §14).

use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;

/// `password` follows the application's `PasswordRule` (strict in production, see `app.rs`).
#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn edit(_user: Authenticated<User>) -> Page {
    inertia::render("settings/Password", props! {})
}

pub async fn update(auth: Auth<User>, Valid(input): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&input.password).await?;

    Ok(Redirect::back())
}
