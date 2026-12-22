//! Keeps the generated page entries in `SUMMARY.md` without rewriting the rest of the file.

use super::markdown;

pub(super) struct Page {
    pub title: String,
    pub target: String,
    pub children: Vec<Page>,
}

pub(super) struct Language {
    pub name: String,
    pub features: String,
    pub pages: Vec<Page>,
}

pub(super) fn update(existing: &str, languages: &[Language]) -> String {
    let newline = if existing.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let trailing = existing.ends_with('\n');
    let mut lines: Vec<String> = existing.lines().map(str::to_owned).collect();
    for language in languages {
        let mut anchor = language.features.as_str();
        for page in &language.pages {
            upsert(&mut lines, page, 0, Some(anchor), language);
            anchor = page.target.as_str();
        }
    }
    let mut out = lines.join(newline);
    if trailing {
        out.push_str(newline);
    }
    out
}

fn upsert(
    lines: &mut Vec<String>,
    page: &Page,
    indent: usize,
    anchor: Option<&str>,
    language: &Language,
) {
    let line = page_line(page, indent);
    if let Some(index) = find_target(lines, &page.target) {
        lines[index] = line;
    } else if let Some(index) = anchor.and_then(|target| find_target(lines, target)) {
        lines.insert(index + 1, line);
    } else {
        append_part(lines, &language.name, &[page_line(page, 0)]);
    }
    let mut child_anchor = page.target.as_str();
    for child in &page.children {
        upsert(lines, child, indent + 1, Some(child_anchor), language);
        child_anchor = child.target.as_str();
    }
}

fn page_line(page: &Page, indent: usize) -> String {
    format!(
        "{}- [{}]({})",
        "  ".repeat(indent),
        markdown::escape(&page.title),
        page.target
    )
}

fn find_target(lines: &[String], target: &str) -> Option<usize> {
    let suffix = format!("]({target})");
    lines.iter().position(|line| {
        let trimmed = line.trim_start();
        trimmed.starts_with("- [") && trimmed.ends_with(&suffix)
    })
}

fn append_part(lines: &mut Vec<String>, name: &str, entries: &[String]) {
    if lines.last().is_some_and(|last| !last.is_empty()) {
        lines.push(String::new());
    }
    lines.push("---".to_owned());
    lines.push(String::new());
    lines.push(format!("# {}", markdown::escape(name)));
    lines.push(String::new());
    lines.extend(entries.iter().cloned());
}
