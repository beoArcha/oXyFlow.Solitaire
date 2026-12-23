//! What the guide panel tells the layout trace: the height its rows want and its whole texts.

use ratatui::layout::Rect;

use super::{Part, stacked};
use crate::headless::trace::{TraceEntry, TraceRole, record, record_lines};

const TAG: &str = "guide_panel";

/// Records the panel at `area` with the height that shows every row of `parts` under its `rule`.
pub(super) fn panel(area: Rect, rule: u16, parts: &[Part]) {
    let rows: usize = parts.iter().map(|part| part.lines.len()).sum();
    let borders_and_game = rule.saturating_sub(area.y).saturating_add(2);
    let wanted = borders_and_game.saturating_add(u16::try_from(rows).unwrap_or(u16::MAX));
    record(
        TraceEntry::new(TraceRole::Pane, area, area.width, false)
            .with_wanted_height(wanted)
            .with_border()
            .with_tag(TAG),
    );
}

/// Records the texts of the `shown` parts, drawn from the top of `rest`. `full` holds the same
/// sections built for an unlimited width.
pub(super) fn texts(rest: Rect, shown: &[Part], full: Vec<Part>) {
    let lines = stacked(unclipped(shown, full), usize::from(rest.height));
    record_lines(TAG, rest, &lines);
}

/// The lines the `shown` parts have where nothing clips them. `full` holds the same sections built
/// for an unlimited width: a part with as many rows there does not wrap, so its rows there are the
/// whole texts, while a part that wraps never loses text and stays as it is shown.
fn unclipped(shown: &[Part], full: Vec<Part>) -> Vec<Part> {
    let mut full = full.into_iter();
    shown
        .iter()
        .map(|part| match full.find(|whole| whole.rank == part.rank) {
            Some(whole) if whole.lines.len() == part.lines.len() => whole,
            _ => part.clone(),
        })
        .collect()
}
