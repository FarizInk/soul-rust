use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::ShortLink;

#[model]
pub struct ShortLinkClick {
    pub id: Uuid,
    pub short_link_id: Uuid,
    pub clicked_at: Timestamp,
    pub referrer_host: Option<String>,
    pub referrer_url: Option<String>,
    pub country: Option<String>,
    #[default]
    pub device_type: String,
    pub browser: Option<String>,
    pub os: Option<String>,
    #[default]
    pub is_bot: bool,
    pub visitor_hash: String,
    pub query_string: Option<String>,
    pub created_at: Option<Timestamp>,

    #[belongs_to]
    pub short_link: BelongsTo<ShortLink>,
}
