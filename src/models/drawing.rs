use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Drawing {
    pub id: Uuid,
    pub user_id: u64,
    #[default]
    pub title: String,
    pub data: Option<serde_json::Value>,
    pub thumbnail: Option<String>,
    #[default]
    pub is_public: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
