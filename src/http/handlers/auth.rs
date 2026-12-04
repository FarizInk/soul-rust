//! Session login for the web UI, replacing Fortify (spec §4.1). Registration,
//! password reset, 2FA and email verification are intentionally absent.

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create(session: Session) -> Page {
    inertia::render(
        "auth/Login",
        props! {
            canRegister => false,
            status => session.get::<String>("status"),
        },
    )
}

/// Same throttle as Fortify: 5 failed attempts per minute per `lower(email)|ip`,
/// reported on the `email` field so the login form shows it.
pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Response> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip());

    if let Err(throttled) = rate_limit::check(&key, limit).await? {
        let seconds = throttled.retry_after().as_secs().max(1);
        invalid!(email => format!("Too many login attempts. Please try again in {seconds} seconds."));
    }

    if let Err(error) = auth
        .attempt(&login.email, &login.password)
        .remember(login.remember)
        .await
    {
        rate_limit::hit(&key, limit).await?;
        return Err(error);
    }
    rate_limit::clear(&key).await?;

    // Fortify's LoginResponse: plain JSON clients get `{two_factor: false}`, Inertia gets a redirect.
    let request = login.request();
    if request.wants_json() && request.header("X-Inertia").is_none() {
        return Ok(Json(json!({ "two_factor": false })).into_response());
    }

    Ok(Redirect::intended(dashboard::show, ()).into_response())
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}
