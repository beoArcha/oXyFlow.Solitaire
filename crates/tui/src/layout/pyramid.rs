//! The pyramid layout: seven overlapping rows, centered, with the stock, the waste and the pile of
//! removed cards in a row below. Cards of a row touch, so the row above is covered completely
//! except for its top rows, and no fragment of it shows between two cards.

use oxysol_core::{PileRef, PileSnapshot};
use ratatui::layout::Rect;

use super::scale::{FanScale, InterfaceSize};
use super::size::{CardSize, cap_limit};
use super::{BoardGeometry, PileGeometry, Room};

const ROWS: u16 = 7;
/// Slots in the centered row below the pyramid: stock, waste and removed cards.
const BASE_ROW_SLOTS: u16 = 3;
/// Blank columns between adjacent slots in the row below the pyramid.
const BASE_ROW_GAP: u16 = 1;
/// The base-row slot of the pile that holds the removed cards.
const REMOVED_SLOT: u16 = 2;
/// The slot of a pile kind Pyramid does not deal: after the game's own, never another pile's slot.
const OTHER_GAME_SLOT: u16 = 3;
/// The smallest step between overlapping rows that keeps the rank row of a card visible.
const MIN_ROW_STEP: u16 = 2;
/// The smallest gap between the overlapping rows and the row below them.
const MIN_BASE_GAP: u16 = 1;

/// The vertical spacing of overlapping rows above a base row, as Pyramid and TriPeaks use it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Rows {
    pub(super) count: u16,
    pub(super) step: u16,
    pub(super) base_gap: u16,
}

impl Rows {
    pub(super) fn height(self, size: CardSize) -> u16 {
        (self.count - 1) * self.step + 2 * size.height + self.base_gap
    }

    fn natural(count: u16, size: CardSize, fan: FanScale) -> Self {
        Self {
            count,
            step: fan.pyramid_step(size),
            base_gap: fan.row_gap(size),
        }
    }

    /// The closest spacing: the natural one, or, where the rows also have to leave a `margin`, one
    /// row less per step and a single row above the base row.
    pub(super) fn closest(count: u16, size: CardSize, fan: FanScale, margin: u16) -> Self {
        let natural = Self::natural(count, size, fan);
        if margin == 0 {
            return natural;
        }
        Self {
            step: natural
                .step
                .saturating_sub(1)
                .max(MIN_ROW_STEP)
                .min(natural.step),
            base_gap: natural.base_gap.min(MIN_BASE_GAP),
            ..natural
        }
    }

    /// The loosest spacing that fits `room`, widened when `wider` is true and room permits.
    pub(super) fn within(
        count: u16,
        size: CardSize,
        fan: FanScale,
        room: Room,
        wider: bool,
    ) -> Self {
        let closest = Self::closest(count, size, fan, room.margin);
        let natural = Self::natural(count, size, fan);
        let wide = Self {
            step: fan.wide_pyramid_step(size),
            ..natural
        };
        let tighter = Self {
            base_gap: closest.base_gap,
            ..natural
        };
        [wider.then_some(wide), Some(natural), Some(tighter)]
            .into_iter()
            .flatten()
            .find(|rows| rows.height(size) <= room.area.height)
            .unwrap_or(closest)
    }
}

fn fits(size: CardSize, room: Room, fan: FanScale) -> bool {
    let rows = Rows::closest(ROWS, size, fan, room.margin);
    ROWS * size.width <= room.area.width && rows.height(size) <= room.area.height
}

struct Table {
    size: CardSize,
    step: u16,
    row_gap: u16,
    x0: u16,
    y0: u16,
    pitch: u16,
}

impl Table {
    fn card(&self, x: u16, y: u16) -> Rect {
        Rect::new(x, y, self.size.width, self.size.height)
    }

    fn pyramid_card(&self, row: u16, index: u16) -> Rect {
        let x = self.x0 + (ROWS - 1 - row + 2 * index) * self.pitch / 2;
        self.card(x, self.y0 + row * self.step)
    }

    fn base_slot(&self, offset: u16) -> Rect {
        let width = self.size.width;
        let span = BASE_ROW_SLOTS * width + (BASE_ROW_SLOTS - 1) * BASE_ROW_GAP;
        let start = self.x0 + (ROWS * width).saturating_sub(span) / 2;
        let y = self.y0 + (ROWS - 1) * self.step + self.size.height + self.row_gap;
        self.card(start + offset * (width + BASE_ROW_GAP), y)
    }

    fn slot_for(&self, pile: PileRef) -> Rect {
        match pile {
            PileRef::Pyramid { row, index } => self.pyramid_card(u16::from(row), u16::from(index)),
            PileRef::Stock => self.base_slot(0),
            PileRef::Waste => self.base_slot(1),
            PileRef::Foundation(_) => self.base_slot(REMOVED_SLOT),
            PileRef::Tableau(_) | PileRef::Cell(_) => self.base_slot(OTHER_GAME_SLOT),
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
    let margin = area.width.saturating_sub(ROWS * size.width) / 2;
    let table = Table {
        size,
        step: rows.step,
        row_gap: rows.base_gap,
        x0: area.x + margin,
        y0: area.y + area.height.saturating_sub(rows.height(size)) / 2,
        pitch: size.width,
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
