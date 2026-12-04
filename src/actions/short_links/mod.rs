//! soul's `App\Actions\ShortLink\*` (spec §4.9, inventory §7).

mod clicks;
mod destination;
mod stats;

use laravel::model::update;
use laravel::validation::Sometimes;

use crate::models::ShortLink;
use crate::rules::{AfterNow, PhpDate, parse_php_date};

pub use clicks::record_click;
pub use destination::build_destination_url;
pub use stats::{DailyClicks, RANGES, Ranked, ShortLinkStats, Totals, range_or_default, stats};

/// Lowercase letters and digits without the look-alikes 0, o, 1 and l.
pub const SLUG_ALPHABET: &str = "abcdefghijkmnpqrstuvwxyz23456789";

const RANDOM_SLUG_LENGTH: usize = 6;

/// soul's `StoreShortLinkRequest`. Trimming and blank-to-null come from the global
/// `TrimStrings`/`ConvertEmptyStringsToNull`, like its `prepareForValidation`.
#[laravel::input]
#[validate(anyone)]
pub struct StoreShortLink {
    #[validate(required, max_length(2048), url("http", "https"))]
    pub destination_url: String,
    #[transform(lowercase)]
    #[validate(regex(r"\A[a-z0-9-]{1,64}\z"), unique(ShortLink::slug))]
    pub slug: Option<String>,
    #[validate(max_length(255))]
    pub title: Option<String>,
    #[validate(PhpDate, AfterNow)]
    pub expires_at: Option<String>,
    pub is_active: Sometimes<bool>,
}

/// soul's `UpdateShortLinkRequest`: every field `sometimes`, and `expires_at` may be past.
#[laravel::input]
#[validate(anyone)]
pub struct UpdateShortLink {
    #[validate(required, max_length(2048), url("http", "https"))]
    pub destination_url: Sometimes<String>,
    #[transform(lowercase)]
    #[validate(
        required,
        regex(r"\A[a-z0-9-]{1,64}\z"),
        unique(ShortLink::slug, ignore = route("short_link"))
    )]
    pub slug: Sometimes<String>,
    #[validate(max_length(255))]
    pub title: Sometimes<Option<String>>,
    #[validate(PhpDate)]
    pub expires_at: Sometimes<Option<String>>,
    pub is_active: Sometimes<bool>,
}

pub async fn create(input: StoreShortLink) -> laravel::Result<ShortLink> {
    let slug = match input.slug {
        Some(slug) => slug.to_lowercase(),
        None => unused_random_slug().await?,
    };

    let mut create = ShortLink::create()
        .slug(slug)
        .destination_url(input.destination_url)
        .title(input.title)
        .expires_at(input.expires_at.as_deref().and_then(parse_php_date));
    if let Sometimes::Present(active) = input.is_active {
        create = create.is_active(active);
    }

    create.await
}

pub async fn update(mut link: ShortLink, input: UpdateShortLink) -> laravel::Result<ShortLink> {
    let mut update = link.update();
    if let Sometimes::Present(destination_url) = input.destination_url {
        update = update.destination_url(destination_url);
    }
    if let Sometimes::Present(slug) = input.slug {
        update = update.slug(slug.to_lowercase());
    }
    if let Sometimes::Present(title) = input.title {
        update = update.title(title);
    }
    if let Sometimes::Present(expires_at) = input.expires_at {
        update = update.expires_at(expires_at.as_deref().and_then(parse_php_date));
    }
    if let Sometimes::Present(active) = input.is_active {
        update = update.is_active(active);
    }
    update.await?;

    link.refresh().await?;

    Ok(link)
}

pub async fn toggle(mut link: ShortLink) -> laravel::Result<ShortLink> {
    let active = !link.is_active;
    update!(link { is_active: active }).await?;

    Ok(link)
}

/// Hard delete; the clicks go with it through the foreign key's `ON DELETE CASCADE`.
pub async fn delete(link: ShortLink) -> laravel::Result<()> {
    link.delete().await
}

/// The live link for a slug in any case, or `None` when it's missing, off or expired.
pub async fn resolve(slug: &str) -> laravel::Result<Option<ShortLink>> {
    let link = ShortLink::first_where(ShortLink::slug.eq(slug.to_lowercase())).await?;

    Ok(link.filter(ShortLink::is_live))
}

pub fn random_slug() -> String {
    let mut slug = String::with_capacity(RANDOM_SLUG_LENGTH);
    while slug.len() < RANDOM_SLUG_LENGTH {
        // Dropping the alphanumerics outside the alphabet keeps every slug character uniform...
        let missing = RANDOM_SLUG_LENGTH - slug.len();
        slug.extend(
            laravel::str::random(16)
                .chars()
                .filter(|c| SLUG_ALPHABET.contains(*c))
                .take(missing),
        );
    }

    slug
}

async fn unused_random_slug() -> laravel::Result<String> {
    loop {
        let slug = random_slug();
        if !ShortLink::query().filter(ShortLink::slug.eq(&slug)).exists().await? {
            return Ok(slug);
        }
    }
}
