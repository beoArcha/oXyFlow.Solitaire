//! Which parts of the guide panel a short panel shows. Every part takes its rows in one order and
//! a part that does not fit leaves its place to the next ones: the key rows that stand nowhere
//! else, the goal, the key rows that the possible moves panel lists too, the legend, the mouse
//! section and the `n` row, which is also the button of the `Game` compartment. The goal comes
//! before the listed key rows because the panel below still shows those. A section is shown whole
//! or not at all, and only the first group is never dropped: when it is too tall, every key label
//! is shortened to one row.

use ratatui::text::Line;

use super::keys::{self, KeyRow};
use super::{Guide, legend, section};
use crate::view::ViewCtx;

/// A part of the panel: its lines, and whether it continues the part above it, with no blank row
/// between.
#[cfg_attr(feature = "dev", derive(Clone))]
pub(super) struct Part {
    pub(super) glued: bool,
    pub(super) lines: Vec<Line<'static>>,
}

impl Part {
    pub(super) fn new(lines: Vec<Line<'static>>) -> Self {
        Self {
            glued: false,
            lines,
        }
    }
}

/// Every part of the panel at one width, before a choice is made.
struct Content {
    goal: Vec<Line<'static>>,
    keys: Vec<KeyRow>,
    mouse: Vec<Line<'static>>,
    legend: Vec<Line<'static>>,
}

/// The parts that are shown; `keys` has one answer for each key row.
struct Choice {
    goal: bool,
    keys: Vec<bool>,
    mouse: bool,
    legend: bool,
}

/// The rows of the panel that are still free.
struct Room(usize);

impl Room {
    /// Takes the rows of `lines` when all of them fit.
    fn take(&mut self, lines: &[Line<'static>]) -> bool {
        let left = self.0.checked_sub(lines.len());
        self.0 = left.unwrap_or(self.0);
        left.is_some()
    }
}

impl Content {
    fn new(guide: &Guide<'_>, width: usize, ctx: &ViewCtx<'_>, wrapped: bool) -> Self {
        Self {
            goal: section(
                "board.guide.goal_title",
                keys::goal(guide.variant, width, ctx),
                ctx,
            ),
            keys: keys::key_rows(guide, width, ctx, wrapped),
            mouse: section(
                "board.guide.mouse_title",
                keys::mouse(guide.variant, guide.options, width, ctx),
                ctx,
            ),
            legend: section("board.guide.legend_title", legend::lines(width, ctx), ctx),
        }
    }

    /// The rows of the heading of the keys and of the key rows that are never dropped.
    fn least_rows(&self) -> usize {
        let kept = self.keys.iter().filter(|row| row.is_kept());
        1 + kept.map(|row| row.lines.len()).sum::<usize>()
    }

    fn choose(&self, rows: usize) -> Choice {
        let mut room = Room(rows.saturating_sub(self.least_rows()));
        let goal = room.take(&self.goal);
        let mut keys: Vec<bool> = self
            .keys
            .iter()
            .map(|row| row.is_kept() || (!row.new_game && room.take(&row.lines)))
            .collect();
        let legend = room.take(&self.legend);
        let mouse = room.take(&self.mouse);
        for (shown, row) in keys.iter_mut().zip(&self.keys) {
            *shown |= row.new_game && room.take(&row.lines);
        }
        Choice {
            goal,
            keys,
            mouse,
            legend,
        }
    }

    fn into_parts(self, choice: &Choice, ctx: &ViewCtx<'_>) -> Vec<Part> {
        let shown = self.keys.into_iter().zip(&choice.keys);
        let (new_game, keys): (Vec<KeyRow>, Vec<KeyRow>) = shown
            .filter_map(|(row, shown)| shown.then_some(row))
            .partition(|row| row.new_game);
        let lines = |rows: Vec<KeyRow>| rows.into_iter().flat_map(|row| row.lines).collect();
        let mut parts = Vec::new();
        parts.extend(choice.goal.then(|| Part::new(self.goal)));
        parts.push(Part::new(section(
            "board.guide.keys_title",
            lines(keys),
            ctx,
        )));
        parts.push(Part {
            glued: true,
            lines: lines(new_game),
        });
        parts.extend(choice.mouse.then(|| Part::new(self.mouse)));
        parts.extend(choice.legend.then(|| Part::new(self.legend)));
        parts
    }
}

/// The parts chosen for a panel.
pub(super) struct Fit {
    pub(super) parts: Vec<Part>,
    /// The same parts, in the same order, built for an unlimited width.
    #[cfg(feature = "dev")]
    pub(super) whole: Vec<Part>,
}

/// The parts that fit `rows` rows of `width` cells.
pub(super) fn fit(guide: &Guide<'_>, width: usize, ctx: &ViewCtx<'_>, rows: usize) -> Fit {
    let wrapping = Content::new(guide, width, ctx, true);
    let wrapped = wrapping.least_rows() <= rows;
    let content = if wrapped {
        wrapping
    } else {
        Content::new(guide, width, ctx, false)
    };
    let choice = content.choose(rows);
    Fit {
        parts: content.into_parts(&choice, ctx),
        #[cfg(feature = "dev")]
        whole: Content::new(guide, usize::from(u16::MAX), ctx, wrapped).into_parts(&choice, ctx),
    }
}

/// Every part of the guide, for the window, which scrolls.
pub(super) fn all(guide: &Guide<'_>, width: usize, ctx: &ViewCtx<'_>) -> Vec<Part> {
    fit(guide, width, ctx, usize::MAX).parts
}

/// The parts one after another, with a blank row between them when all of them still fit.
pub(super) fn stacked(parts: Vec<Part>, rows: usize) -> Vec<Line<'static>> {
    let total: usize = parts.iter().map(|part| part.lines.len()).sum();
    let gaps = parts
        .iter()
        .filter(|part| !part.glued)
        .count()
        .saturating_sub(1);
    let spaced = total + gaps <= rows;
    let mut lines = Vec::new();
    for (index, part) in parts.into_iter().enumerate() {
        if spaced && index > 0 && !part.glued {
            lines.push(Line::raw(String::new()));
        }
        lines.extend(part.lines);
    }
    lines
}

#[cfg(test)]
#[path = "fit_tests.rs"]
mod tests;
