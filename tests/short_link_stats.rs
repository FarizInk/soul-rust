//! soul's `tests/Feature/ShortLink/StatsTest.php`.

use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

use app::actions::short_links::{Ranked, stats};
use app::models::{ShortLink, ShortLinkClick};

struct Click<'a> {
    at: Timestamp,
    visitor_hash: String,
    is_bot: bool,
    device_type: &'a str,
    browser: Option<&'a str>,
    referrer_host: Option<&'a str>,
    country: Option<&'a str>,
}

impl Click<'_> {
    fn at(at: Timestamp) -> Self {
        Self {
            at,
            visitor_hash: laravel::str::random(32),
            is_bot: false,
            device_type: "desktop",
            browser: Some("Chrome"),
            referrer_host: None,
            country: None,
        }
    }

    async fn on(self, link: &ShortLink) -> laravel::Result<ShortLinkClick> {
        create!(ShortLinkClick {
            short_link_id: link.id,
            clicked_at: self.at,
            device_type: self.device_type,
            browser: self.browser,
            os: "macOS",
            is_bot: self.is_bot,
            visitor_hash: self.visitor_hash,
            referrer_host: self.referrer_host,
            country: self.country,
        })
        .await
    }
}

fn utc(at: &str) -> Timestamp {
    format!("{at}Z").parse().expect("a test timestamp")
}

fn now() -> Timestamp {
    laravel::now().timestamp()
}

fn ranked(items: &[(&str, usize)]) -> Vec<Ranked> {
    items
        .iter()
        .map(|(label, count)| Ranked {
            label: (*label).to_owned(),
            count: *count,
        })
        .collect()
}

#[laravel::test]
async fn daily_series_groups_by_configured_timezone(app: Application) -> laravel::Result<()> {
    app.travel_to(utc("2026-11-26T05:00:00")); // 12:00 WIB
    let link = create!(ShortLink::factory() { created_at: laravel::now().minus(10.days()) }).await?;
    Click::at(utc("2026-11-24T16:30:00")).on(&link).await?; // 23:30 WIB on the 24th
    Click::at(utc("2026-11-24T17:30:00")).on(&link).await?; // 00:30 WIB on the 25th

    let daily = stats(&link, "7d", false).await?.daily;

    assert_eq!(daily.len(), 7);
    assert_eq!(daily[0].date, "2026-11-20");
    assert_eq!(daily[6].date, "2026-11-26");
    assert_eq!((daily[4].date.as_str(), daily[4].clicks), ("2026-11-24", 1));
    assert_eq!((daily[5].date.as_str(), daily[5].clicks), ("2026-11-25", 1));
    Ok(())
}

#[laravel::test]
async fn totals_exclude_bots_and_count_unique_visitors(_app: Application) -> laravel::Result<()> {
    let link = ShortLink::factory().create().await?;
    for hash in ["a", "a", "b"] {
        Click {
            visitor_hash: hash.to_owned(),
            ..Click::at(now())
        }
        .on(&link)
        .await?;
    }
    Click {
        visitor_hash: "z".to_owned(),
        is_bot: true,
        device_type: "bot",
        browser: None,
        ..Click::at(now())
    }
    .on(&link)
    .await?;

    let totals = stats(&link, "30d", false).await?.totals;

    assert_eq!((totals.clicks, totals.unique_visitors, totals.bot_clicks), (3, 2, 1));
    Ok(())
}

#[laravel::test]
async fn bots_can_be_included_on_request(_app: Application) -> laravel::Result<()> {
    let link = ShortLink::factory().create().await?;
    Click::at(now()).on(&link).await?;
    Click {
        is_bot: true,
        device_type: "bot",
        ..Click::at(now())
    }
    .on(&link)
    .await?;

    let totals = stats(&link, "30d", true).await?.totals;

    assert_eq!((totals.clicks, totals.bot_clicks), (2, 1));
    Ok(())
}

#[laravel::test]
async fn breakdowns_are_ranked_and_label_nulls(_app: Application) -> laravel::Result<()> {
    let link = ShortLink::factory().create().await?;
    for _ in 0..2 {
        Click {
            referrer_host: Some("twitter.com"),
            country: Some("ID"),
            ..Click::at(now())
        }
        .on(&link)
        .await?;
    }
    Click {
        browser: None,
        ..Click::at(now())
    }
    .on(&link)
    .await?;

    let stats = stats(&link, "30d", false).await?;

    assert_eq!(stats.referrers, ranked(&[("twitter.com", 2), ("Direct", 1)]));
    assert_eq!(stats.countries, ranked(&[("ID", 2), ("Unknown", 1)]));
    assert_eq!(stats.browsers, ranked(&[("Chrome", 2), ("Unknown", 1)]));
    assert_eq!(stats.devices, ranked(&[("desktop", 3)]));
    Ok(())
}

#[laravel::test]
async fn equal_counts_rank_alphabetically(_app: Application) -> laravel::Result<()> {
    let link = ShortLink::factory().create().await?;
    for host in ["b.test", "a.test", "c.test", "c.test"] {
        Click {
            referrer_host: Some(host),
            ..Click::at(now())
        }
        .on(&link)
        .await?;
    }

    assert_eq!(
        stats(&link, "30d", false).await?.referrers,
        ranked(&[("c.test", 2), ("a.test", 1), ("b.test", 1)])
    );
    Ok(())
}

#[laravel::test]
async fn breakdowns_keep_only_the_top_10(_app: Application) -> laravel::Result<()> {
    let link = ShortLink::factory().create().await?;
    for i in 1..=12 {
        let host = format!("site{i}.test");
        Click {
            referrer_host: Some(&host),
            ..Click::at(now())
        }
        .on(&link)
        .await?;
    }

    assert_eq!(stats(&link, "30d", false).await?.referrers.len(), 10);
    Ok(())
}

#[laravel::test]
async fn clicks_outside_the_range_are_ignored_and_bad_ranges_fall_back_to_30d(
    _app: Application,
) -> laravel::Result<()> {
    let link = create!(ShortLink::factory() { created_at: laravel::now().minus(100.days()) }).await?;
    Click::at(laravel::now().minus(40.days()).timestamp()).on(&link).await?;

    let bogus = stats(&link, "bogus", false).await?;

    assert_eq!(bogus.range, "30d");
    assert_eq!(bogus.daily.len(), 30);
    assert_eq!(bogus.totals.clicks, 0);
    assert_eq!(stats(&link, "all", false).await?.totals.clicks, 1);
    Ok(())
}

#[laravel::test]
async fn the_all_range_starts_at_the_link_creation_day(app: Application) -> laravel::Result<()> {
    app.travel_to(utc("2026-11-26T05:00:00"));
    let link = create!(ShortLink::factory() { created_at: utc("2026-11-22T20:00:00") }).await?; // 23 Nov WIB

    let daily = stats(&link, "all", false).await?.daily;

    assert_eq!(daily[0].date, "2026-11-23");
    assert_eq!(daily.len(), 4);
    Ok(())
}
