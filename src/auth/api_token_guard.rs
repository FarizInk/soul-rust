//! Bearer token auth for `/api/*`, compatible with the tokens soul's Sanctum and
//! `api_keys` issued (spec §4.2, inventory §1 `AuthOrApiKey`/`OptionalAuth`).

use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::model::update;
use laravel::prelude::*;
use subtle::ConstantTimeEq;

use crate::models::{ApiKey, PersonalAccessToken, User};
use crate::support::sanctum::{TOKENABLE_TYPE, hash_token};

/// Which credential authenticated the request, so logout revokes only a login token.
#[derive(Debug, Clone)]
pub enum ApiCredential {
    AccessToken(PersonalAccessToken),
    ApiKey(ApiKey),
}

/// Put in the request extensions by `require_api_auth`, so the guard and handlers
/// reuse the lookup instead of hitting the database again.
#[derive(Debug, Clone)]
pub struct ApiAuthenticated {
    pub user: User,
    pub credential: ApiCredential,
}

// LARAVEL-RUST-UPGRADE: cek apakah laravel-rust sudah punya API token bawaan (padanan Sanctum); kalau ada, migrasikan guard ini dan tabel personal_access_tokens
/// Lets `Authenticated<User>` work on `/api/*` routes behind `require_api_auth`.
#[singleton]
pub struct ApiTokenGuard;

impl RequestGuard for ApiTokenGuard {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        if let Some(authenticated) = request.extension::<ApiAuthenticated>() {
            return Ok(Some(authenticated.user.clone()));
        }

        Ok(resolve_bearer(request).await?.map(|(user, _)| user))
    }
}

/// The user behind the request's Bearer token: a Sanctum token first, then an API
/// key. Malformed, unknown, expired or revoked tokens are `Ok(None)`.
pub async fn resolve_bearer(request: &Request) -> laravel::Result<Option<(User, ApiCredential)>> {
    let Some(token) = request.bearer_token() else {
        return Ok(None);
    };

    if let Some(found) = resolve_access_token(token).await? {
        return Ok(Some(found));
    }

    resolve_api_key(token).await
}

/// For routes where a token is optional (`GET /api/notes*`): an invalid token or a
/// failed lookup means guest, never an error, like soul's `OptionalAuth`.
pub async fn optional_user(request: &Request) -> Option<User> {
    resolve_bearer(request).await.ok().flatten().map(|(user, _)| user)
}

/// Sanctum's `PersonalAccessToken::findToken`: `<id>|<plain>` is looked up by id and
/// compared in constant time; a token without `|` is looked up by its hash.
async fn resolve_access_token(token: &str) -> laravel::Result<Option<(User, ApiCredential)>> {
    let access = match token.split_once('|') {
        Some((id, plain)) => {
            let Some(id) = parse_id(id) else {
                return Ok(None);
            };
            PersonalAccessToken::find(id)
                .await?
                .filter(|access| bool::from(hash_token(plain).as_bytes().ct_eq(access.token.as_bytes())))
        }
        None => PersonalAccessToken::first_where(PersonalAccessToken::token.eq(hash_token(token))).await?,
    };

    let Some(mut access) = access else {
        return Ok(None);
    };
    if access.tokenable_type != TOKENABLE_TYPE || access.expires_at.is_some_and(|at| at.is_past()) {
        return Ok(None);
    }
    let Some(user) = User::find(access.tokenable_id).await? else {
        return Ok(None);
    };

    update!(access {
        last_used_at: laravel::now()
    })
    .await?;
    Ok(Some((user, ApiCredential::AccessToken(access))))
}

async fn resolve_api_key(token: &str) -> laravel::Result<Option<(User, ApiCredential)>> {
    let key = ApiKey::first_where(ApiKey::key.eq(hash_token(token)) & ApiKey::revoked_at.is_null()).await?;
    let Some(mut key) = key else {
        return Ok(None);
    };
    let Some(user) = User::find(key.user_id).await? else {
        return Ok(None);
    };

    update!(key {
        last_used_at: laravel::now()
    })
    .await?;
    Ok(Some((user, ApiCredential::ApiKey(key))))
}

/// Only plain digits (`u64::from_str` would also accept a leading `+`), and no
/// larger than `i64::MAX`: the database binds ids as i64, and an id it can't
/// encode is a 500 instead of an unknown token.
fn parse_id(id: &str) -> Option<u64> {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    id.parse::<i64>().ok().map(i64::cast_unsigned)
}
