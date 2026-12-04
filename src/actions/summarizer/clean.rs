use std::sync::LazyLock;

use regex::Regex;

struct Rule(Regex, &'static str);

static RULES: LazyLock<Vec<Rule>> = LazyLock::new(|| {
    let rule = |pattern: &str, replacement| Rule(Regex::new(pattern).expect("valid regex"), replacement);
    vec![
        rule(r"(?s)\*\*(.*?)\*\*", "$1"),
        rule(r"(?s)\*(.*?)\*", "$1"),
        rule(r"#{1,6}\s+(.*)", "$1"),
        rule(r"`{1,3}([^`]*)`{1,3}", "$1"),
        rule(r"(?s)\[(.*?)\]\((.*?)\)", "$1 ($2)"),
        rule(r"[\[\]]", ""),
        rule(
            r"(?mi)^(Summary|Key Points|Important Details|Conclusion|Takeaways|Overview|Main Points):?\s*$",
            "",
        ),
        rule(r"[ \t]+", " "),
        rule(r"```|\*\*\*\*", ""),
        rule(r"(?m)^\*\s+", "- "),
        rule(r"-{3,}", ""),
        rule(r"(?m)^[\s\-*=]+$", ""),
    ]
});

static BLANK_LINES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\n{3,}").expect("valid regex"));

/// soul's `cleanSummary`, rule by rule: strips the markdown and boilerplate headers LLMs add.
pub fn clean_summary(summary: &str) -> String {
    let mut summary = summary.to_owned();
    for Rule(pattern, replacement) in RULES.iter() {
        summary = pattern.replace_all(&summary, *replacement).into_owned();
    }

    let lines: Vec<&str> = summary.split('\n').map(php_trim).collect();
    let summary = BLANK_LINES.replace_all(&lines.join("\n"), "\n\n").into_owned();

    php_trim(&summary).to_owned()
}

/// PHP's `trim()` only strips ASCII whitespace and NUL.
fn php_trim(text: &str) -> &str {
    text.trim_matches([' ', '\t', '\n', '\r', '\0', '\x0B'])
}
