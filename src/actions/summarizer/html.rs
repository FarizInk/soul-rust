//! A regex stand-in for soul's DOMDocument walk in `htmlToText`; good enough for the readable
//! text of an article, which is all the summarizer needs.

use std::sync::LazyLock;

use regex::{Captures, Regex};

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("valid regex")
}

static COMMENTS: LazyLock<Regex> = LazyLock::new(|| regex(r"(?s)<!--.*?-->"));
static NOISE: LazyLock<Regex> = LazyLock::new(|| {
    let tags = [
        "script", "style", "noscript", "svg", "nav", "header", "footer", "aside", "form", "iframe",
    ];
    let alternatives: Vec<String> = tags
        .iter()
        .map(|tag| format!(r"<{tag}\b[^>]*/>|<{tag}\b.*?</{tag}\s*>"))
        .collect();
    regex(&format!("(?is){}", alternatives.join("|")))
});
static TITLE: LazyLock<Regex> = LazyLock::new(|| regex(r"(?is)<title\b[^>]*>(.*?)</title\s*>"));
static ARTICLE: LazyLock<Regex> = LazyLock::new(|| regex(r"(?is)<article\b[^>]*>(.*?)</article\s*>"));
static MAIN: LazyLock<Regex> = LazyLock::new(|| regex(r"(?is)<main\b[^>]*>(.*?)</main\s*>"));
static BODY: LazyLock<Regex> = LazyLock::new(|| regex(r"(?is)<body\b[^>]*>(.*)</body\s*>"));
static BLOCK_END: LazyLock<Regex> =
    LazyLock::new(|| regex(r"(?i)</(p|div|li|tr|h[1-6]|section|blockquote|pre)\s*>|<br\b[^>]*>"));
static TAG: LazyLock<Regex> = LazyLock::new(|| regex(r"(?s)<[^>]*>"));
static ENTITY: LazyLock<Regex> = LazyLock::new(|| regex(r"&(#[0-9]+|#[xX][0-9a-fA-F]+|[a-zA-Z]+);"));
static SPACES: LazyLock<Regex> = LazyLock::new(|| regex(r"[ \t\x{00A0}]+"));
static NEWLINES: LazyLock<Regex> = LazyLock::new(|| regex(r"\s*\n\s*"));

pub fn html_to_text(html: &str) -> Option<String> {
    let html = COMMENTS.replace_all(html, "");
    let title = TITLE
        .captures(&html)
        .map(|captures| decode_entities(&TAG.replace_all(&captures[1], "")).trim().to_owned())
        .unwrap_or_default();

    let html = NOISE.replace_all(&html, "");
    let root = [&ARTICLE, &MAIN, &BODY]
        .iter()
        .find_map(|pattern| pattern.captures(&html).map(|captures| captures[1].to_owned()))
        .unwrap_or_else(|| TITLE.replace_all(&html, "").into_owned());

    // Keep block boundaries, otherwise the text glues paragraphs together.
    let text = BLOCK_END.replace_all(&root, "\n$0");
    let text = decode_entities(&TAG.replace_all(&text, ""));
    let text = SPACES.replace_all(&text, " ");
    let text = NEWLINES.replace_all(&text, "\n");
    let text = text.trim();

    if text.is_empty() {
        return None;
    }
    Some(if title.is_empty() {
        text.to_owned()
    } else {
        format!("# {title}\n\n{text}")
    })
}

fn decode_entities(text: &str) -> String {
    ENTITY
        .replace_all(text, |captures: &Captures| {
            let entity = &captures[1];
            let decoded = match entity {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some('\u{00A0}'),
                _ => entity
                    .strip_prefix("#x")
                    .or_else(|| entity.strip_prefix("#X"))
                    .map(|hex| u32::from_str_radix(hex, 16))
                    .or_else(|| entity.strip_prefix('#').map(str::parse::<u32>))
                    .and_then(Result::ok)
                    .and_then(char::from_u32),
            };
            decoded.map_or_else(|| captures[0].to_owned(), String::from)
        })
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::html_to_text;

    #[test]
    fn it_keeps_the_article_text_and_drops_the_page_chrome() {
        let html = "<html><head><title>Page</title><script>var x = 1;</script></head><body><nav>Menu</nav>\
                    <article><p>Real   article</p><p>text</p></article></body></html>";

        assert_eq!(html_to_text(html).as_deref(), Some("# Page\n\nReal article\ntext"));
    }

    #[test]
    fn it_decodes_entities_and_breaks_lines_at_br() {
        let html = "<body><main>Fish &amp; chips<br>caf&#233; &#x2014; done</main></body>";

        assert_eq!(html_to_text(html).as_deref(), Some("Fish & chips\ncafé — done"));
    }

    #[test]
    fn an_empty_page_has_no_text() {
        assert_eq!(html_to_text("<html><body><script>x</script></body></html>"), None);
    }
}
