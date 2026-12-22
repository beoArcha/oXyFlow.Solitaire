//! Renders the controls page from the Help window's key topics.

use oxysol_tui::widgets::overlay::SiteKeyRow;

use super::markdown;

pub(super) fn body(switcher: &str, title: &str, rows: &[SiteKeyRow]) -> String {
    let mut lines = vec![
        switcher.to_owned(),
        String::new(),
        format!("# {}", markdown::escape(title)),
    ];
    let mut section: Option<(Option<oxysol_tui::action::HelpGroup>, &str)> = None;
    for (index, row) in rows.iter().enumerate() {
        let key = (row.group, row.title.as_str());
        if section != Some(key) {
            lines.push(String::new());
            lines.push(format!("## {}", markdown::escape(&row.title)));
            lines.push(String::new());
            section = Some(key);
        }
        lines.push(row_line(row, conflicts_with_another(rows, index)));
    }
    let mut page = lines.join("\n");
    page.push('\n');
    page
}

fn conflicts_with_another(rows: &[SiteKeyRow], index: usize) -> bool {
    let row = &rows[index];
    rows.iter().enumerate().any(|(other_index, other)| {
        other_index != index
            && other.text != row.text
            && other.specs.iter().any(|spec| row.specs.contains(spec))
    })
}

fn row_line(row: &SiteKeyRow, conflict: bool) -> String {
    let mut line = format!(
        "- **{}** — {}",
        markdown::escape(&row.keys),
        markdown::escape(&row.text)
    );
    if conflict && !row.screens.is_empty() {
        let screens: Vec<String> = row
            .screens
            .iter()
            .map(|screen| markdown::escape(screen))
            .collect();
        line.push_str(&format!(" ({})", screens.join(", ")));
    }
    line
}
