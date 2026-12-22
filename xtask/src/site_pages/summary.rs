//! Keeps the generated page entries in `SUMMARY.md` without rewriting the rest of the file.

use super::markdown;

pub(super) struct Page {
    pub title: String,
    pub target: String,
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
            let line = format!("- [{}]({})", markdown::escape(&page.title), page.target);
            if let Some(index) = find_target(&lines, &page.target) {
                lines[index] = line;
            } else if let Some(index) = find_target(&lines, anchor) {
                lines.insert(index + 1, line);
            } else {
                append_part(&mut lines, &language.name, &line);
            }
            anchor = page.target.as_str();
        }
    }
    let mut out = lines.join(newline);
    if trailing {
        out.push_str(newline);
    }
    out
}

fn find_target(lines: &[String], target: &str) -> Option<usize> {
    let suffix = format!("]({target})");
    lines
        .iter()
        .position(|line| line.starts_with("- [") && line.ends_with(&suffix))
}

fn append_part(lines: &mut Vec<String>, name: &str, line: &str) {
    if lines.last().is_some_and(|last| !last.is_empty()) {
        lines.push(String::new());
    }
    lines.push("---".to_owned());
    lines.push(String::new());
    lines.push(format!("# {}", markdown::escape(name)));
    lines.push(String::new());
    lines.push(line.to_owned());
}
