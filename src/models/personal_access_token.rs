use laravel::model::model;
use laravel::time::Timestamp;

/// Sanctum's token table, read by the API guard. `token` holds `sha256(plain)`.
#[model]
pub struct PersonalAccessToken {
    pub id: u64,
    pub tokenable_type: String,
    pub tokenable_id: u64,
    pub name: String,
    #[serde(skip)]
    pub token: String,
    pub abilities: Option<serde_json::Value>,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
