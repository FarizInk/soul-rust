use laravel::db::Condition;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::short_links::random_slug;
use crate::config::short_links::ShortLinks;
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

impl ShortLink {
    pub fn short_url(&self) -> String {
        format!("{}/{}", laravel::config().section::<ShortLinks>().base(), self.slug)
    }

    pub fn is_live(&self) -> bool {
        self.is_active && self.expires_at.is_none_or(|at| at > laravel::now().timestamp())
    }

    /// soul's `scopeSearch`: slug, title or destination contain the trimmed term, unescaped
    /// like Eloquent's `like`. A blank term matches everything.
    pub fn matching(term: &str) -> Option<Condition> {
        let term = term.trim();
        if term.is_empty() {
            return None;
        }

        let pattern = format!("%{term}%");
        Some(
            ShortLink::slug.like(pattern.clone())
                | ShortLink::title.like(pattern.clone())
                | ShortLink::destination_url.like(pattern),
        )
    }

    pub fn into_json(self) -> ShortLinkJson {
        let short_url = self.short_url();
        ShortLinkJson { link: self, short_url }
    }
}

/// A short link as soul serialised it: every column plus the appended `short_url`.
#[derive(Debug, Clone, Serialize)]
pub struct ShortLinkJson {
    #[serde(flatten)]
    pub link: ShortLink,
    pub short_url: String,
}

#[factory(ShortLink)]
pub struct ShortLinkFactory;

impl ShortLinkFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ShortLink> {
        create!(ShortLink {
            slug: random_slug(),
            destination_url: fake.url(),
            is_active: true,
        })
    }
}
