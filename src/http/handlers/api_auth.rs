//! fariz.dev's login session: `store` issues a Sanctum-format token, `show` is
//! `/api/me`, `destroy` revokes the token in use (spec §4.2).

use laravel::hash::{self, Password};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::auth::{ApiAuthenticated, ApiCredential};
use crate::models::User;
use crate::support::sanctum::issue_token;

/// soul's tokens never expired; `expires_in` is informational (43200 minutes).
const EXPIRES_IN_MINUTES: u32 = 43_200;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, min_length(8))]
    password: Password,
}

/// The throttle key and limit match the web login, so failures on either count
/// toward the same 5 per minute per `lower(email)|ip`.
pub async fn store(login: ValidRequest<Login>) -> laravel::Result<Response> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip());

    if let Err(throttled) = rate_limit::check(&key, limit).await? {
        let seconds = throttled.retry_after().as_secs().max(1);
        let body = json!({ "message": format!("Too many login attempts. Please try again in {seconds} seconds.") });
        return Ok((
            StatusCode::TOO_MANY_REQUESTS,
            [("retry-after", seconds.to_string())],
            Json(body),
        )
            .into_response());
    }

    let user = match User::first_where(User::email.eq(&login.email)).await? {
        Some(user) if hash::check(&login.password, &user.password).await => user,
        _ => {
            rate_limit::hit(&key, limit).await?;
            return Ok((
                StatusCode::UNAUTHORIZED,
                Json(json!({ "message": "Invalid credentials" })),
            )
                .into_response());
        }
    };
    rate_limit::clear(&key).await?;

    let token = issue_token(&user, "api-token").await?;

    Ok(Json(json!({
        "token": token,
        "token_type": "Bearer",
        "expires_in": EXPIRES_IN_MINUTES,
        "user": { "id": user.id, "name": user.name, "email": user.email, "is_admin": user.is_admin },
    }))
    .into_response())
}

pub async fn show(Authenticated(user): Authenticated<User>) -> Json<User> {
    Json(user)
}

/// API keys are never revoked here; only `/api-keys` does that.
pub async fn destroy(request: Request) -> laravel::Result<Json<serde_json::Value>> {
    if let Some(ApiAuthenticated {
        credential: ApiCredential::AccessToken(token),
        ..
    }) = request.extension::<ApiAuthenticated>().cloned()
    {
        token.delete().await?;
    }

    Ok(Json(json!({ "message": "Logged out successfully" })))
}
