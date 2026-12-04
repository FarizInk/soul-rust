use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// `sk_live_` API keys. `key` holds `sha256(plain)`.
#[model]
pub struct ApiKey {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    #[serde(skip)]
    pub key: String,
    pub key_prefix: String,
    pub last_used_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
