//! Where the preview pane goes: beside the list when the window is wide enough, under it when it is
//! high enough, otherwise nowhere (the screen then says so). The plan depends only on the window and
//! the list, never on the settings, so the list does not move while a setting is changed.

use ratatui::layout::Rect;

use crate::layout::{CardSize, SIZES};
use crate::settings::AuraSize;

/// Columns between the list and a pane beside it.
pub(super) const GAP: u16 = 2;

/// Free columns kept at both sides of the list and the pane beside it.
const SIDE_MARGIN: u16 = 2;

/// Columns of the scroll bar at the right edge of a scrolling list.
pub(super) const SCROLLBAR_COLUMNS: u16 = 1;
/// Columns between the list content and its scroll bar.
const SCROLLBAR_GAP_COLUMNS: u16 = 1;
/// Columns reserved at the right edge of a scrolling list: one gap column and the scroll bar.
pub(super) const BAR_COLUMNS: u16 = SCROLLBAR_GAP_COLUMNS + SCROLLBAR_COLUMNS;

/// Width of the list block for `content_width` row columns, adding room for the scroll bar when
/// the list scrolls, never wider than `screen_width`.
pub(super) fn list_box_width(content_width: u16, screen_width: u16, scrolls: bool) -> u16 {
    if scrolls {
        content_width.saturating_add(BAR_COLUMNS).min(screen_width)
    } else {
        content_width.min(screen_width)
    }
}

/// The fewest list rows kept when the pane goes under a long list.
const MIN_LIST_ROWS: u16 = 12;

/// Cards in the pane: a back, then the focused, the carried and the target card.
pub(super) const CARDS: u16 = 4;
/// Cards in a pane too narrow for all: the carried card is left out.
pub(super) const FEWEST_CARDS: u16 = 3;

/// The widest aura, in rings of cells around a card.
pub(super) const WIDEST_AURA: u16 = AuraSize::Thick.rings();
/// Rows of the pane title above the cards.
pub(super) const PANE_TITLE_ROWS: u16 = 1;
/// Rows of the labels under the cards.
pub(super) const PANE_LABEL_ROWS: u16 = 1;

/// How many cards a pane of `width` columns shows. Like the plan, it does not depend on the
/// settings.
pub(super) fn cards_in(width: u16) -> u16 {
    if content_width(CARDS, CardSize::smallest(), WIDEST_AURA) <= width {
        CARDS
    } else {
        FEWEST_CARDS
    }
}

/// Columns `cards` cards of the pane take with an aura of `rings` rings: the cards, the gaps between
/// them and the rings at both ends.
pub(super) const fn content_width(cards: u16, card: CardSize, rings: u16) -> u16 {
    cards * card.width + (cards - 1) * card_gap(rings) + 2 * rings
}

/// Rows the pane takes with an aura of `rings` rings: its title, the rings above and under the
/// cards, the cards, and the row of labels.
pub(super) const fn content_rows(card: CardSize, rings: u16) -> u16 {
    card.height + 2 * rings + PANE_TITLE_ROWS + PANE_LABEL_ROWS
}

/// Columns between two cards: room for both rings and one free column.
pub(super) const fn card_gap(rings: u16) -> u16 {
    2 * rings + 1
}

/// Where the preview pane is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Pane {
    /// Right of the list, `width` columns wide; `rows` is the preview height it asks for (the
    /// drawn pane is at least the list height).
    Side { width: u16, rows: u16 },
    /// Under the list, `rows` rows high.
    Below { rows: u16, width: u16 },
    /// Not drawn: the window is too small.
    Hidden,
}

/// The rows of the list that are shown and the place of the pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Plan {
    pub list_rows: u16,
    pub pane: Pane,
}

impl Plan {
    /// The plan of a list of `entries` lines that has no pane.
    pub(super) fn without_pane(body_rows: u16, entries: usize) -> Self {
        Self {
            list_rows: u16::try_from(entries).unwrap_or(u16::MAX).min(body_rows),
            pane: Pane::Hidden,
        }
    }

    /// The columns the list box of `list_width` columns takes together with the pane.
    pub(super) fn columns(&self, list_width: u16) -> u16 {
        match self.pane {
            Pane::Side { width, .. } => list_width + GAP + width,
            Pane::Below { width, .. } => list_width.max(width),
            Pane::Hidden => list_width,
        }
    }

    /// The rows of the band with the list, and of the pane under it.
    pub(super) fn rows(&self) -> (u16, u16) {
        match self.pane {
            Pane::Side { rows, .. } => (self.list_rows.max(rows), 0),
            Pane::Below { rows, .. } => (self.list_rows, rows),
            Pane::Hidden => (self.list_rows, 0),
        }
    }
}

/// Plans `entries` list lines of `list_width` columns in a screen `screen_width` columns wide that
/// has `body_rows` rows for the list (and the pane, when it goes under it).
pub(super) fn plan(screen_width: u16, body_rows: u16, list_width: u16, entries: usize) -> Plan {
    let smallest = CardSize::smallest();
    let (min_width, min_rows) = (
        content_width(FEWEST_CARDS, smallest, WIDEST_AURA),
        content_rows(smallest, WIDEST_AURA),
    );
    let (max_width, max_rows) = (
        content_width(CARDS, SIZES[0], WIDEST_AURA),
        content_rows(SIZES[0], WIDEST_AURA),
    );
    let entries = u16::try_from(entries).unwrap_or(u16::MAX);
    let shown = entries.min(body_rows);
    let side_list = list_box_width(list_width, screen_width, entries > body_rows);
    let beside = screen_width.saturating_sub(side_list + GAP + 2 * SIDE_MARGIN);
    if beside >= min_width && body_rows >= min_rows {
        return Plan {
            list_rows: shown,
            pane: Pane::Side {
                width: beside.min(max_width),
                rows: body_rows.min(max_rows),
            },
        };
    }
    let min_list = MIN_LIST_ROWS.min(entries);
    let rows = body_rows.saturating_sub(entries).clamp(min_rows, max_rows);
    let list_rows = entries.min(body_rows.saturating_sub(rows));
    if screen_width >= min_width && list_rows > 0 && list_rows >= min_list {
        return Plan {
            list_rows,
            pane: Pane::Below {
                rows,
                width: screen_width.min(max_width),
            },
        };
    }
    Plan {
        list_rows: shown,
        pane: Pane::Hidden,
    }
}

/// Where the list and the preview pane are drawn.
pub(super) struct Places {
    pub list: Rect,
    pub pane: Option<Rect>,
}

impl Places {
    /// Places them in a block of `block_width` columns, centred in the screen. The block is the
    /// same for every tab, so the list starts in one column and a pane beside it ends in one.
    pub(super) fn new(
        pane: Pane,
        (list_width, block_width): (u16, u16),
        (list_area, below_area): (Rect, Rect),
    ) -> Self {
        let left = list_area.x + list_area.width.saturating_sub(block_width) / 2;
        let list = Rect::new(left, list_area.y, list_width, list_area.height);
        let pane = match pane {
            Pane::Side { width, rows } => Some(Rect::new(
                left + block_width.saturating_sub(width),
                list_area.y,
                width,
                list_area.height.max(rows),
            )),
            Pane::Below { width, .. } => Some(Rect::new(
                left + block_width.saturating_sub(width) / 2,
                below_area.y,
                width,
                below_area.height,
            )),
            Pane::Hidden => None,
        };
        Self { list, pane }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_window_puts_the_pane_beside_the_list() {
        let plan = plan(130, 33, 49, 24);
        assert_eq!(plan.list_rows, 24);
        assert!(
            matches!(plan.pane, Pane::Side { width, .. } if width <= 130 - 49 - GAP - 2 * SIDE_MARGIN)
        );
    }

    #[test]
    fn a_wide_window_also_puts_the_pane_beside_a_short_tab() {
        let plan = plan(130, 30, 49, 7);
        assert_eq!(plan.list_rows, 7);
        assert!(matches!(plan.pane, Pane::Side { rows, .. } if rows >= 11));
    }

    #[test]
    fn a_narrow_high_window_puts_the_pane_under_the_list() {
        let plan = plan(60, 50, 49, 24);
        assert_eq!(plan.list_rows, 24);
        assert!(matches!(plan.pane, Pane::Below { rows, .. } if rows >= 11));
    }

    #[test]
    fn a_short_tab_shows_the_pane_below_when_height_allows() {
        let plan = plan(100, 42, 60, 7);
        assert_eq!(plan.list_rows, 7);
        assert!(matches!(plan.pane, Pane::Below { rows, .. } if rows >= 11));
    }

    #[test]
    fn a_narrow_low_window_hides_the_pane_and_keeps_the_whole_height_for_the_list() {
        let plan = plan(60, 20, 49, 24);
        assert_eq!(plan.list_rows, 20);
        assert_eq!(plan.pane, Pane::Hidden);
    }

    #[test]
    fn a_wide_window_with_scrolling_reserves_bar_columns_beside_the_list() {
        let p = plan(130, 20, 49, 27);
        assert_eq!(p.list_rows, 20);
        assert!(matches!(
            p.pane,
            Pane::Side { width, .. } if 49 + BAR_COLUMNS + GAP + width <= 130
        ));
    }

    #[test]
    fn the_pane_never_takes_more_than_the_window_has() {
        for entries in [7, 24] {
            for width in 20..160 {
                for rows in 5..60 {
                    let plan = plan(width, rows, 49, entries);
                    let pane_rows = match plan.pane {
                        Pane::Below { rows, .. } => rows,
                        Pane::Side { rows, .. } => rows,
                        Pane::Hidden => 0,
                    };
                    if let Pane::Below { .. } = plan.pane {
                        assert!(plan.list_rows + pane_rows <= rows);
                    } else {
                        assert!(plan.list_rows.max(pane_rows) <= rows);
                    }
                    match plan.pane {
                        Pane::Side { width: pane, .. } => assert!(49 + GAP + pane <= width),
                        Pane::Below { width: pane, .. } => assert!(pane <= width),
                        Pane::Hidden => {}
                    }
                }
            }
        }
    }
}
