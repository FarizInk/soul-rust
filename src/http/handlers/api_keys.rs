//! The `/api-keys` page (Inertia `api-keys/index`).

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::api_keys::{self, StoreApiKey};
use crate::models::User;

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "api-keys/index",
        props! { apiKeys => api_keys::list(&user).await? },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreApiKey>,
) -> laravel::Result<Redirect> {
    let key = api_keys::create(&user, input.name).await?;

    Ok(Redirect::back().with("newKey", key))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<String>,
) -> laravel::Result<Redirect> {
    api_keys::revoke(&user, &id).await?;

    Ok(Redirect::back().with("success", "API key revoked."))
}
