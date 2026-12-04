//! soul's `Web\ApiKeyController` and `ApiKey::generateKey` (inventory §1 "API keys"). Only the
//! sha256 of a key is stored; `ApiTokenGuard` matches Bearer tokens against it.

use laravel::model::create;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{ApiKey, User};
use crate::support::sanctum::hash_token;

const PREFIX: &str = "sk_live_";

#[laravel::input]
#[validate(authenticated)]
pub struct StoreApiKey {
    #[validate(required, max_length(255))]
    pub name: String,
}

/// A row of the `/api-keys` page, with soul's display strings.
#[derive(Debug, Serialize)]
pub struct ApiKeyRow {
    pub id: u64,
    pub name: String,
    /// The stored prefix and the last 4 characters of the *hash*, as soul shows them.
    pub key_prefix: String,
    pub last_used_at: Option<String>,
    pub revoked_at: Option<laravel::time::Timestamp>,
    pub created_at: String,
}

/// The plain key, shown to the user exactly once.
#[derive(Debug, Serialize)]
pub struct NewKey {
    pub id: u64,
    pub name: String,
    pub key: String,
}

pub async fn list(user: &User) -> laravel::Result<Vec<ApiKeyRow>> {
    let keys = ApiKey::query()
        .filter(ApiKey::user_id.eq(user.id))
        .order_by(ApiKey::created_at.desc())
        .order_by(ApiKey::id.desc())
        .get()
        .await?;

    Ok(keys
        .into_iter()
        .map(|key| ApiKeyRow {
            id: key.id,
            key_prefix: format!("{}...{}", key.key_prefix, last_four(&key.key)),
            name: key.name,
            last_used_at: key.last_used_at.map(|at| at.for_humans().to_string()),
            revoked_at: key.revoked_at,
            created_at: key
                .created_at
                .map(|at| at.strftime("%d %b %Y").to_string())
                .unwrap_or_default(),
        })
        .collect())
}

pub async fn create(user: &User, name: String) -> laravel::Result<NewKey> {
    let plain = format!("{PREFIX}{}", laravel::str::random(40));
    let key = create!(ApiKey {
        user_id: user.id,
        name: name,
        key: hash_token(&plain),
        key_prefix: &plain[..12],
    })
    .await?;

    Ok(NewKey {
        id: key.id,
        name: key.name,
        key: plain,
    })
}

/// Revokes one of the user's own keys; anyone else's key is a 404, as `findOrFail` was.
pub async fn revoke(user: &User, id: &str) -> laravel::Result<()> {
    let Ok(id) = id.parse::<i64>() else {
        laravel::abort!(404);
    };
    let updated = ApiKey::query()
        .filter(ApiKey::id.eq(id) & ApiKey::user_id.eq(user.id))
        .update()
        .revoked_at(Some(laravel::now()))
        .await?;
    if updated == 0 {
        laravel::abort!(404);
    }

    Ok(())
}

fn last_four(hash: &str) -> &str {
    &hash[hash.len().saturating_sub(4)..]
}
