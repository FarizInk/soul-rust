use laravel::db;
use laravel::model::{create, update};

use crate::models::{ShortLink, ShortLinkClick};
use crate::support::visitor_context::VisitorContext;

/// soul's `RecordShortLinkClick`: every visit is stored, but only humans count toward
/// `clicks_count` and `last_clicked_at`. Runs inline in the redirect request, as in soul.
pub async fn record_click(link: &ShortLink, visitor: &VisitorContext) -> laravel::Result<()> {
    db::transaction(async |_| {
        let now = laravel::now().timestamp();

        create!(ShortLinkClick {
            short_link_id: link.id,
            clicked_at: now,
            referrer_host: visitor.referrer_host.clone(),
            referrer_url: visitor.referrer_url.clone(),
            country: visitor.country.clone(),
            device_type: visitor.device_type,
            browser: visitor.browser,
            os: visitor.os,
            is_bot: visitor.is_bot,
            visitor_hash: visitor.visitor_hash.clone(),
            query_string: visitor.query_string.clone(),
            created_at: now,
        })
        .await?;

        if !visitor.is_bot {
            update!(ShortLink::query().filter(ShortLink::id.eq(link.id)) {
                clicks_count += 1,
                last_clicked_at: now,
            })
            .await?;
        }

        Ok(())
    })
    .await
}
