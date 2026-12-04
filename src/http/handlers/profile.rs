//! `/settings/profile` (soul's `Settings\ProfileController`, inventory §14).

use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    // Login lowercases what it looks up, so a mixed-case address would lock the user out.
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteProfile {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn edit(session: Session) -> Page {
    inertia::render(
        "settings/Profile",
        props! {
            mustVerifyEmail => false,
            status => session.get::<String>("status"),
        },
    )
}

/// A new email address is no longer verified.
pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    let email_changed = input.email != user.email;
    let mut update = user.update().name(input.name);
    if email_changed {
        update = update.email(input.email).email_verified_at(None::<Timestamp>);
    }
    update.await?;

    Ok(redirect!(edit))
}

pub async fn destroy(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    Valid(_): Valid<DeleteProfile>,
) -> laravel::Result<Redirect> {
    auth.logout().await?;
    user.delete().await?;

    Ok(Redirect::to("/"))
}
