//! Markdown text escaping and the language switch line shared by generated site pages.

use std::path::Path;

use oxysol_tui::i18n::Locale;

pub(super) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\\' | '`' | '*' | '_' | '[' | ']' | '|' | '~' | '{' | '}' => {
                out.push('\\');
                out.push(ch);
            }
            other => out.push(other),
        }
    }
    out
}

/// The first line of a generated page: the current language in bold and links to its twins.
pub(super) fn language_line(current: &str, pages: &[(Locale, String)]) -> String {
    let depth = Path::new(current).components().count().saturating_sub(1);
    let prefix = "../".repeat(depth);
    pages
        .iter()
        .map(|(locale, target)| {
            let name = escape(locale.own_name());
            if target == current {
                format!("**{name}**")
            } else {
                format!("[{name}]({prefix}{target})")
            }
        })
        .collect::<Vec<_>>()
        .join(" · ")
}
