use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::ShortLinkClick;

#[model]
pub struct ShortLink {
    pub id: Uuid,
    pub slug: String,
    pub destination_url: String,
    pub title: Option<String>,
    #[default]
    pub is_active: bool,
    pub expires_at: Option<Timestamp>,
    #[default]
    pub clicks_count: i64,
    pub last_clicked_at: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[has_many]
    pub clicks: HasMany<ShortLinkClick>,
}

#[factory(ShortLink)]
pub struct ShortLinkFactory;

impl ShortLinkFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ShortLink> {
        create!(ShortLink {
            slug: fake.unique().alphanumeric(8),
            destination_url: fake.url(),
            is_active: true,
        })
    }
}
