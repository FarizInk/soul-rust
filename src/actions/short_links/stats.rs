use std::collections::{HashMap, HashSet};

use laravel::prelude::*;
use serde::Serialize;

use crate::config::short_links::ShortLinks;
use crate::models::{ShortLink, ShortLinkClick};

/// The ranges the stats accept, with their length in days (`None` is since creation).
pub const RANGES: [(&str, Option<i64>); 4] = [("7d", Some(7)), ("30d", Some(30)), ("90d", Some(90)), ("all", None)];

const DEFAULT_RANGE: &str = "30d";

const TOP: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShortLinkStats {
    pub range: &'static str,
    pub timezone: String,
    pub totals: Totals,
    pub daily: Vec<DailyClicks>,
    pub referrers: Vec<Ranked>,
    pub countries: Vec<Ranked>,
    pub devices: Vec<Ranked>,
    pub browsers: Vec<Ranked>,
    pub os: Vec<Ranked>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Totals {
    pub clicks: usize,
    pub unique_visitors: usize,
    pub bot_clicks: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DailyClicks {
    pub date: String,
    pub clicks: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ranked {
    pub label: String,
    pub count: usize,
}

/// A known range name, or `30d` for anything else.
pub fn range_or_default(range: Option<&str>) -> &'static str {
    RANGES
        .iter()
        .find(|(name, _)| Some(*name) == range)
        .map_or(DEFAULT_RANGE, |(name, _)| name)
}

/// soul's `GetShortLinkStats`. Days are local days in `SHORTLINK_TIMEZONE`.
pub async fn stats(link: &ShortLink, range: &str, include_bots: bool) -> laravel::Result<ShortLinkStats> {
    let range = range_or_default(Some(range));
    let timezone = laravel::config().section::<ShortLinks>().timezone.clone();

    let today = laravel::now().in_tz(&timezone)?.start_of_day()?;
    let days = RANGES
        .iter()
        .find(|(name, _)| *name == range)
        .and_then(|(_, days)| *days);
    let start = match (days, link.created_at) {
        (Some(days), _) => today.minus((days - 1).days()),
        (None, Some(created_at)) => created_at.in_tz(&timezone)?.start_of_day()?.min(today.clone()),
        (None, None) => today.clone(),
    };

    let clicks = ShortLinkClick::query()
        .filter(ShortLinkClick::short_link_id.eq(link.id) & ShortLinkClick::clicked_at.ge(start.timestamp()))
        .get()
        .await?;
    let counted: Vec<&ShortLinkClick> = clicks.iter().filter(|click| include_bots || !click.is_bot).collect();

    let mut per_day: HashMap<String, usize> = HashMap::new();
    for click in &counted {
        *per_day
            .entry(click.clicked_at.in_tz(&timezone)?.format("%Y-%m-%d").to_string())
            .or_default() += 1;
    }
    let mut daily = Vec::new();
    let mut day = start;
    while day <= today {
        let date = day.format("%Y-%m-%d").to_string();
        let clicks = per_day.get(&date).copied().unwrap_or_default();
        daily.push(DailyClicks { date, clicks });
        day = day.plus(1.day());
    }

    Ok(ShortLinkStats {
        range,
        timezone,
        totals: Totals {
            clicks: counted.len(),
            unique_visitors: counted
                .iter()
                .map(|click| &click.visitor_hash)
                .collect::<HashSet<_>>()
                .len(),
            bot_clicks: clicks.iter().filter(|click| click.is_bot).count(),
        },
        daily,
        referrers: rank(&counted, |click| click.referrer_host.as_deref(), "Direct"),
        countries: rank(&counted, |click| click.country.as_deref(), "Unknown"),
        devices: rank(&counted, |click| Some(&click.device_type), "Unknown"),
        browsers: rank(&counted, |click| click.browser.as_deref(), "Unknown"),
        os: rank(&counted, |click| click.os.as_deref(), "Unknown"),
    })
}

/// Counts per label, most first then alphabetical, top 10. Like soul's `?:`, a missing,
/// empty or `"0"` label becomes the fallback.
fn rank<'a>(
    clicks: &[&'a ShortLinkClick],
    label: impl Fn(&'a ShortLinkClick) -> Option<&'a str>,
    fallback: &'a str,
) -> Vec<Ranked> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for click in clicks {
        let label = label(click)
            .filter(|label| !label.is_empty() && *label != "0")
            .unwrap_or(fallback);
        *counts.entry(label).or_default() += 1;
    }

    let mut ranked: Vec<Ranked> = counts
        .into_iter()
        .map(|(label, count)| Ranked {
            label: label.to_owned(),
            count,
        })
        .collect();
    ranked.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.label.cmp(&b.label)));
    ranked.truncate(TOP);

    ranked
}
