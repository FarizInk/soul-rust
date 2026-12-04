use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

/// An S3 object attached to a note, temp upload (`metadata`) or event.
/// `related_type` stays a plain string because soul stores `note`, `metadata`
/// and `event` there, and only notes are a model relationship.
#[model]
pub struct File {
    pub id: Uuid,
    pub original_name: String,
    pub filename: String,
    pub mime_type: String,
    pub size: i64,
    #[serde(skip)]
    pub s3_key: String,
    #[serde(skip)]
    pub s3_location: String,
    #[serde(skip)]
    pub s3_bucket: String,
    #[serde(skip)]
    pub s3_region: String,
    #[serde(skip)]
    pub s3_etag: Option<String>,
    pub related_type: String,
    pub related_id: Uuid,
    #[default]
    pub upload_source: String,
    pub metadata: Option<serde_json::Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}
