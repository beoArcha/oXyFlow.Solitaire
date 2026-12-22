//! Renders the rules list page and one page per family from the How to play texts.

use oxysol_tui::widgets::overlay::{Block, SiteRulePage, SiteRuleSummary};

use super::markdown;

pub(super) fn list_body(switcher: &str, title: &str, pages: &[SiteRulePage]) -> String {
    let mut lines = vec![
        switcher.to_owned(),
        String::new(),
        format!("# {}", markdown::escape(title)),
        String::new(),
    ];
    for page in pages {
        let link = format!(
            "- [{}](rules/{}.md)",
            markdown::escape(&page.title),
            page.key
        );
        match &page.summary {
            SiteRuleSummary::Text(text) => {
                if text.is_empty() {
                    lines.push(link);
                } else {
                    lines.push(format!("{link} — {}", markdown::escape(text)));
                }
            }
            SiteRuleSummary::Variants(variants) => {
                lines.push(link);
                for (variant, hint) in variants {
                    lines.push(format!(
                        "  - **{}** — {}",
                        markdown::escape(variant),
                        markdown::escape(hint)
                    ));
                }
            }
        }
    }
    finish(lines)
}

pub(super) fn family_body(switcher: &str, page: &SiteRulePage, options_heading: &str) -> String {
    let mut lines = vec![
        switcher.to_owned(),
        String::new(),
        format!("# {}", markdown::escape(&page.title)),
    ];
    for block in &page.blocks {
        push_block(&mut lines, block);
    }
    if !page.options.is_empty() {
        lines.push(String::new());
        lines.push(format!("## {}", markdown::escape(options_heading)));
        lines.push(String::new());
        for option in &page.options {
            lines.push(format!("- **{}**", markdown::escape(&option.label)));
            for (value, changed) in &option.values {
                if changed.is_empty() {
                    lines.push(format!("  - {}", markdown::escape(value)));
                } else {
                    let text = changed
                        .iter()
                        .map(|line| markdown::escape(line))
                        .collect::<Vec<_>>()
                        .join(" ");
                    lines.push(format!("  - {} — {}", markdown::escape(value), text));
                }
            }
        }
    }
    finish(lines)
}

fn push_block(lines: &mut Vec<String>, block: &Block) {
    match block {
        Block::Heading(title) => {
            lines.push(String::new());
            lines.push(format!("## {}", markdown::escape(title)));
            lines.push(String::new());
        }
        Block::Paragraph(text) => lines.push(markdown::escape(text)),
        Block::Bullet(text) => lines.push(format!("- {}", markdown::escape(text))),
        Block::Controls { entries, note } => {
            for (keys, text) in entries {
                lines.push(format!(
                    "- **{}** — {}",
                    markdown::escape(keys),
                    markdown::escape(text)
                ));
            }
            if !note.is_empty() {
                lines.push(String::new());
                lines.push(markdown::escape(note));
            }
        }
    }
}

fn finish(lines: Vec<String>) -> String {
    let mut page = lines.join("\n");
    page.push('\n');
    page
}
