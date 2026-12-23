//! The TriPeaks layout: four overlapping rows of 3, 6, 9, and 10 cards forming three peaks,
//! centered, with the stock and the waste in a row below.

use oxysol_core::{PileRef, PileSnapshot};
use ratatui::layout::Rect;

use super::pyramid::Rows;
use super::scale::{FanScale, InterfaceSize};
use super::size::{CardSize, cap_limit};
use super::{BoardGeometry, PileGeometry, Room};

const ROWS: u16 = 4;
const BASE_CARDS: u16 = 10;
/// Slots in the centered row below the peaks: stock and waste.
const BASE_ROW_SLOTS: u16 = 2;
/// The slot of a pile kind TriPeaks does not deal: after the game's own, never another pile's slot.
const OTHER_GAME_SLOT: u16 = 2;

fn fits(size: CardSize, room: Room, fan: FanScale) -> bool {
    let rows = Rows::closest(ROWS, size, fan, room.margin);
    BASE_CARDS * size.width <= room.area.width && rows.height(size) <= room.area.height
}

/// Horizontal offset of card `(row, index)` in half-card widths, centering the rows of 3, 6, 9,
/// and 10 cards as three peaks over the 10-card base row.
const fn half_units(row: u16, index: u16) -> u16 {
    match row {
        0 => 3 + 6 * index,
        1 => 2 + 2 * index + 2 * (index / 2),
        2 => 1 + 2 * index,
        _ => 2 * index,
    }
}

struct Table {
    size: CardSize,
    step: u16,
    base_gap: u16,
    row_gap: u16,
    x0: u16,
    y0: u16,
}

impl Table {
    fn card(&self, x: u16, y: u16) -> Rect {
        Rect::new(x, y, self.size.width, self.size.height)
    }

    fn peak_card(&self, row: u16, index: u16) -> Rect {
        let x = self.x0 + half_units(row, index) * self.size.width / 2;
        self.card(x, self.y0 + row * self.step)
    }

    fn base_slot(&self, offset: u16) -> Rect {
        let width = self.size.width;
        let span = BASE_ROW_SLOTS * width + self.base_gap;
        let start = self.x0 + (BASE_CARDS * width).saturating_sub(span) / 2;
        let y = self.y0 + (ROWS - 1) * self.step + self.size.height + self.row_gap;
        self.card(start + offset * (width + self.base_gap), y)
    }

    fn slot_for(&self, pile: PileRef) -> Rect {
        match pile {
            PileRef::Pyramid { row, index } => self.peak_card(u16::from(row), u16::from(index)),
            PileRef::Stock => self.base_slot(0),
            PileRef::Waste => self.base_slot(1),
            PileRef::Foundation(_) | PileRef::Tableau(_) | PileRef::Cell(_) => {
                self.base_slot(OTHER_GAME_SLOT)
            }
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
    let resolved = interface_size.fit(|scale| fits(CardSize::smallest(), room, scale.fan));
    let scale = resolved.scale();
    let fan = scale.fan;
    let limit = cap_limit(limit, scale.card_cap);
    let size = CardSize::largest_fit_within(limit, |size| fits(size, room, fan));
    let rows = Rows::within(ROWS, size, fan, room, wider_fan);
    let margin = area.width.saturating_sub(BASE_CARDS * size.width) / 2;
    let table = Table {
        size,
        step: rows.step,
        base_gap: scale.gaps.tripeaks_base_gap,
        row_gap: rows.base_gap,
        x0: area.x + margin,
        y0: area.y + area.height.saturating_sub(rows.height(size)) / 2,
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
    BoardGeometry {
        card: size,
        scale: resolved,
        piles: placed,
        redeal: None,
        #[cfg(feature = "dev")]
        whole: Vec::new(),
    }
}
