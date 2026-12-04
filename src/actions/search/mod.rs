//! soul's `SearchEverything`: one query across notes, tags and transactions for the command
//! palette, with enough of each hit to preview it without another request (inventory §9).

use std::sync::LazyLock;

use laravel::db;
use laravel::prelude::*;
use laravel::str::Uuid;
use regex::Regex;
use serde::Serialize;

use crate::models::{Note, Tag, Transaction};
use crate::support::html::{decode_entities, strip_tags};

const EXCERPT_LENGTH: usize = 220;

#[laravel::query]
pub struct SearchQuery {
    pub q: Option<String>,
    pub scope: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    All,
    Notes,
    Tags,
    Money,
}

impl Scope {
    /// An unknown scope searches everything.
    pub fn parse(scope: Option<&str>) -> Self {
        match scope {
            Some("notes") => Self::Notes,
            Some("tags") => Self::Tags,
            Some("money") => Self::Money,
            _ => Self::All,
        }
    }

    fn wants(self, kind: Self) -> bool {
        self == Self::All || self == kind
    }

    /// 12 hits when the palette is scoped to the kind, otherwise a few next to the others.
    fn limit(self, kind: Self, mixed: u64) -> u64 {
        if self == kind { 12 } else { mixed }
    }
}

#[derive(Debug, Default, Serialize)]
pub struct Results {
    pub notes: Vec<NoteHit>,
    pub tags: Vec<TagHit>,
    pub transactions: Vec<TransactionHit>,
}

#[derive(Debug, Serialize)]
pub struct NoteHit {
    pub id: Uuid,
    pub name: Option<String>,
    pub link: Option<String>,
    pub excerpt: String,
    pub is_public: bool,
    pub is_pinned: bool,
    pub updated: String,
    pub tags: Vec<TagChip>,
}

#[derive(Debug, Serialize)]
pub struct TagChip {
    pub name: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TagHit {
    pub id: Uuid,
    pub name: Option<String>,
    pub color: Option<String>,
    pub notes_count: u64,
}

#[derive(Debug, Serialize)]
pub struct TransactionHit {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub kind: String,
    pub amount: i64,
    pub description: Option<String>,
    pub date: String,
}

/// Notes and transactions need a query; tags list the most used ones without one.
pub async fn search(query: &str, scope: Scope) -> laravel::Result<Results> {
    let query = query.trim();
    let mut results = Results::default();

    if scope.wants(Scope::Notes) && !query.is_empty() {
        results.notes = notes(query, scope.limit(Scope::Notes, 6)).await?;
    }
    if scope.wants(Scope::Tags) {
        results.tags = tags(query, scope.limit(Scope::Tags, 4)).await?;
    }
    if scope.wants(Scope::Money) && !query.is_empty() {
        results.transactions = transactions(query, scope.limit(Scope::Money, 4)).await?;
    }

    Ok(results)
}

/// Name matches first, then the most recently edited.
async fn notes(query: &str, limit: u64) -> laravel::Result<Vec<NoteHit>> {
    let pattern = like_pattern(query);
    let notes = Note::active()
        .with(Note::tags)
        .filter(Note::name.contains(query) | Note::description.contains(query) | Note::link.contains(query))
        // char(92) is `\`; `db::raw!` refuses a quoted backslash as an unclosed quote.
        .order_by(db::raw!(
            "case when name like {pattern} escape char(92) then 0 else 1 end"
        ))
        .order_by(Note::updated_at.desc())
        .order_by(Note::id.desc())
        .limit(limit)
        .get()
        .await?;

    Ok(notes
        .into_iter()
        .map(|note| NoteHit {
            id: note.id,
            excerpt: excerpt(note.description.as_deref().unwrap_or_default()),
            updated: note.updated_at.for_humans().to_string(),
            tags: note
                .tags
                .try_loaded()
                .map(|tags| {
                    tags.iter()
                        .map(|tag| TagChip {
                            name: tag.name.clone(),
                            color: tag.color.clone(),
                        })
                        .collect()
                })
                .unwrap_or_default(),
            name: note.name,
            link: note.link,
            is_public: note.is_public,
            is_pinned: note.is_pinned,
        })
        .collect())
}

async fn tags(query: &str, limit: u64) -> laravel::Result<Vec<TagHit>> {
    let live_notes = || Tag::notes.count_where(Note::deleted_at.is_null());
    let mut tags = Tag::active().with_count(Tag::notes.query(|notes| notes.filter(Note::deleted_at.is_null())));
    if !query.is_empty() {
        tags = tags.filter(Tag::name.contains(query) | Tag::tag.contains(query));
    }
    let tags = tags
        .order_by(live_notes().desc())
        .order_by(Tag::id)
        .limit(limit)
        .get()
        .await?;

    Ok(tags
        .into_iter()
        .map(|tag| TagHit {
            notes_count: tag.notes.count(),
            id: tag.id,
            name: tag.name,
            color: tag.color,
        })
        .collect())
}

async fn transactions(query: &str, limit: u64) -> laravel::Result<Vec<TransactionHit>> {
    let transactions = Transaction::active()
        .filter(Transaction::description.contains(query))
        .order_by(Transaction::transaction_date.desc())
        .order_by(Transaction::id.desc())
        .limit(limit)
        .get()
        .await?;

    Ok(transactions
        .into_iter()
        .map(|transaction| TransactionHit {
            id: transaction.id,
            kind: transaction.kind,
            amount: transaction.amount,
            description: transaction.description,
            date: transaction.transaction_date.strftime("%Y-%m-%d").to_string(),
        })
        .collect())
}

/// `%query%` with `%`, `_` and `\` escaped by a backslash.
fn like_pattern(query: &str) -> String {
    let mut pattern = String::from("%");
    for character in query.chars() {
        if matches!(character, '%' | '_' | '\\') {
            pattern.push('\\');
        }
        pattern.push(character);
    }
    pattern.push('%');
    pattern
}

/// soul's `Str::limit(trim(preg_replace('/\s+/', ' ', html_entity_decode(strip_tags(…)))), 220)`,
/// with paragraph ends and line breaks turned into spaces first.
fn excerpt(html: &str) -> String {
    // PHP's `\s` without the `u` flag: ASCII whitespace only.
    static WHITESPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[ \t\n\x0B\x0C\r]+").expect("valid regex"));

    let html = html.replace("</p>", " ").replace("<br>", " ");
    let text = decode_entities(&strip_tags(&html));
    let text = WHITESPACE.replace_all(&text, " ");
    let text = text.trim();
    if text.chars().count() <= EXCERPT_LENGTH {
        return text.to_owned();
    }

    let cut: String = text.chars().take(EXCERPT_LENGTH).collect();
    format!("{}...", cut.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn like_patterns_escape_wildcards() {
        assert_eq!(like_pattern(r"100%_\x"), r"%100\%\_\\x%");
    }

    #[test]
    fn excerpts_are_plain_text() {
        assert_eq!(excerpt("<p>Try the <b>Gayo</b> roast</p>"), "Try the Gayo roast");
        assert_eq!(excerpt("<p>a</p><p>b<br>c</p>"), "a b c");
    }
}
