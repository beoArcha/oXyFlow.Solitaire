//! A text laid out with a prefix on its first row and its continuation rows indented under it.

use super::super::text::wrap;

/// The rows of `text` after `prefix`, wrapped at `width` cells; the rows after the first one
/// start with spaces of the width of `prefix`.
pub(in crate::widgets) fn wrapped_lines(prefix: &str, text: &str, width: usize) -> Vec<String> {
    let prefix_width = super::super::text::width(prefix);
    let room = width.saturating_sub(prefix_width);
    let lines = wrap(text, room);
    if lines.is_empty() {
        return vec![prefix.to_owned()];
    }
    let indent = " ".repeat(prefix_width);
    lines
        .into_iter()
        .enumerate()
        .map(|(index, line)| {
            if index == 0 {
                format!("{prefix}{line}")
            } else {
                format!("{indent}{line}")
            }
        })
        .collect()
}
