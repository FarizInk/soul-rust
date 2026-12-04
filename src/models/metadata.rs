use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

/// Named JSON blobs (`finance_summary`, `spotify-token`, `auto-backup-setting`, temp uploads).
#[model(table = "metadata")]
pub struct Metadata {
    pub id: Uuid,
    pub name: String,
    pub data: serde_json::Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
