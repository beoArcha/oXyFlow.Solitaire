//! The 5x5 grid layout for Monte Carlo and Monte Carlo Thirteens: a centered five-by-five grid of
//! single-card slots, flanked by the stock and its close-gaps button on the left and the removed
//! cards pile on the right.

use oxysol_core::{PileRef, PileSnapshot};
use ratatui::layout::Rect;

use super::scale::{InterfaceSize, Scale};
use super::size::{CardSize, cap_limit};
use super::{BoardGeometry, PileGeometry, Room};

/// Columns in one row of the grid.
pub(crate) const GRID_COLS: u16 = 5;
/// Rows in the grid.
const GRID_ROWS: u16 = 5;
/// Outer width of the close-gaps button slot so its label fits in every offered locale.
pub(crate) const MIN_CLOSE_WIDTH: u16 = 15;
/// Height of the close-gaps button slot: top border with key, centered label row, bottom border.
const CLOSE_BUTTON_HEIGHT: u16 = 3;
/// Blank rows between the stock and the close-gaps button so a thick stock aura stays clear.
const BUTTON_GAP: u16 = 2;
/// Smallest horizontal gap between the side columns and the grid.
const MIN_GROUP_GAP: u16 = 2;
/// Preferred horizontal gap between the side columns and the grid when width permits, keeping the
/// stock, close-gaps button and removed pile visually distinct from the 5x5 grid columns.
const PREFERRED_GROUP_GAP: u16 = 5;
/// Smallest horizontal gap between adjacent grid cards.
const MIN_COL_GAP: u16 = 1;

/// Vertical step between consecutive rows of the grid for `size` inside `avail_h`, or `None` when
/// `size` does not fit. Larger card sizes always keep at least one blank row between rows so halos
/// stay clear; the smallest card tightens to touching rows and, on tight framed viewports, a
/// one-row overlap that still keeps every card's top border, rank, suit and centre pip visible.
fn row_step(size: CardSize, avail_h: u16, scale: &Scale, wider: bool) -> Option<u16> {
    if size == CardSize::smallest() {
        let wide_h = GRID_ROWS * size.height + (GRID_ROWS - 1) * 2;
        if wider && wide_h <= avail_h {
            return Some(size.height + 2);
        }
        let gapped_h = GRID_ROWS * size.height + (GRID_ROWS - 1);
        if gapped_h <= avail_h {
            return Some(size.height + 1);
        }
        let touching_h = GRID_ROWS * size.height;
        if touching_h <= avail_h {
            return Some(size.height);
        }
        let overlap_step = size.height.saturating_sub(1);
        let overlap_h = (GRID_ROWS - 1) * overlap_step + size.height;
        return (overlap_h <= avail_h).then_some(overlap_step);
    }
    let min_h = GRID_ROWS * size.height + (GRID_ROWS - 1);
    if min_h > avail_h {
        return None;
    }
    let preferred = scale.fan.row_gap(size) + u16::from(wider);
    let max_gap = avail_h.saturating_sub(GRID_ROWS * size.height) / (GRID_ROWS - 1);
    let gap = preferred.min(max_gap).max(1);
    Some(size.height + gap)
}

fn fits(size: CardSize, area: Rect, scale: &Scale, wider: bool) -> bool {
    let side_w = size.width.max(MIN_CLOSE_WIDTH);
    let group_gap = scale.gaps.group_gap.max(MIN_GROUP_GAP);
    let col_gap = scale.gaps.min_gap.max(MIN_COL_GAP);
    let min_w = 2 * side_w + 2 * group_gap + GRID_COLS * size.width + (GRID_COLS - 1) * col_gap;
    min_w <= area.width && row_step(size, area.height, scale, wider).is_some()
}

struct Table {
    card: CardSize,
    side_w: u16,
    left_x: u16,
    grid_x: u16,
    right_x: u16,
    top_y: u16,
    col_gap: u16,
    step: u16,
}

impl Table {
    fn rect(&self, x: u16, y: u16) -> Rect {
        Rect::new(x, y, self.card.width, self.card.height)
    }

    fn stock_slot(&self) -> Rect {
        let x = self.left_x + self.side_w.saturating_sub(self.card.width) / 2;
        self.rect(x, self.top_y)
    }

    fn removed_slot(&self) -> Rect {
        let x = self.right_x + self.side_w.saturating_sub(self.card.width) / 2;
        self.rect(x, self.top_y)
    }

    fn close_button(&self) -> Rect {
        Rect::new(
            self.left_x,
            self.top_y + self.card.height + BUTTON_GAP,
            self.side_w,
            CLOSE_BUTTON_HEIGHT,
        )
    }

    fn grid_slot(&self, index: u8) -> Rect {
        let index = u16::from(index);
        let row = index / GRID_COLS;
        let col = index % GRID_COLS;
        let x = self.grid_x + col * (self.card.width + self.col_gap);
        let y = self.top_y + row * self.step;
        self.rect(x, y)
    }

    fn slot_for(&self, pile: PileRef) -> Rect {
        match pile {
            PileRef::Stock => self.stock_slot(),
            PileRef::Foundation(_) => self.removed_slot(),
            PileRef::Tableau(index) => self.grid_slot(index),
            PileRef::Waste | PileRef::Cell(_) | PileRef::Pyramid { .. } => self.removed_slot(),
        }
    }
}

pub(super) fn compute(
    piles: &[PileSnapshot],
    room: Room,
    limit: Option<CardSize>,
    wider_fan: bool,
    interface_size: InterfaceSize,
) -> BoardGeometry {
    let area = room.area;
    let resolved = interface_size.fit(|scale| fits(CardSize::smallest(), area, scale, wider_fan));
    let scale = resolved.scale();
    let limit = cap_limit(limit, scale.card_cap);
    let card = CardSize::largest_fit_within(limit, |size| fits(size, area, scale, wider_fan));
    let side_w = card.width.max(MIN_CLOSE_WIDTH);
    let min_group_gap = scale.gaps.group_gap.max(MIN_GROUP_GAP);
    let min_col_gap = scale.gaps.min_gap.max(MIN_COL_GAP);
    let max_col_gap = scale.gaps.max_gap.max(min_col_gap);
    let max_grid_w = GRID_COLS * card.width + (GRID_COLS - 1) * max_col_gap;
    let preferred_group = min_group_gap.max(PREFERRED_GROUP_GAP);
    let group_gap = if 2 * side_w + 2 * preferred_group + max_grid_w <= area.width {
        preferred_group
    } else {
        let spare = area.width.saturating_sub(2 * side_w + max_grid_w) / 2;
        spare.clamp(min_group_gap, preferred_group)
    };
    let grid_avail = area.width.saturating_sub(2 * side_w + 2 * group_gap);
    let col_gap = grid_avail
        .saturating_sub(GRID_COLS * card.width)
        .checked_div(GRID_COLS - 1)
        .unwrap_or(min_col_gap)
        .clamp(min_col_gap, max_col_gap);
    let grid_w = GRID_COLS * card.width + (GRID_COLS - 1) * col_gap;
    let total_w = 2 * side_w + 2 * group_gap + grid_w;
    let left_x = area.x + area.width.saturating_sub(total_w) / 2;
    let grid_x = left_x + side_w + group_gap;
    let right_x = grid_x + grid_w + group_gap;
    let step = row_step(card, area.height, scale, wider_fan)
        .unwrap_or_else(|| card.height.saturating_sub(1));
    let total_h = (GRID_ROWS - 1) * step + card.height;
    let top_y = area.y + area.height.saturating_sub(total_h) / 2;
    let table = Table {
        card,
        side_w,
        left_x,
        grid_x,
        right_x,
        top_y,
        col_gap,
        step,
    };
    let placed = piles
        .iter()
        .map(|pile| {
            let slot = table.slot_for(pile.pile);
            PileGeometry {
                pile: pile.pile,
                slot,
                area: slot,
                cards: vec![slot; pile.cards.len()],
                collapsed: 0,
            }
        })
        .collect();
    let has_grid = piles.iter().any(|pile| pile.pile.is_tableau());
    BoardGeometry {
        card,
        scale: resolved,
        piles: placed,
        redeal: has_grid.then(|| table.close_button()),
        #[cfg(feature = "dev")]
        whole: Vec::new(),
    }
}
