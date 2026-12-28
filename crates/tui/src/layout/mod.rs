//! Board geometry: where every pile and every card sits on the terminal grid. One
//! [`BoardGeometry`] feeds both drawing and mouse hit-testing, so what is drawn is what is clicked.
//!
//! Three layouts exist: columns (Klondike, Spider, FreeCell, Yukon, Scorpion, Golf), the pyramid
//! and the peaks. The card size is the largest of [`SIZES`] that fits the window (within any limit
//! and the active scale cap); gaps and fan steps come from the active [`InterfaceSize`] scale.
//! Around the cards [`compute_for_scale`] keeps the free cells the aura needs.

mod chrome;
#[cfg(test)]
mod chrome_tests;
#[cfg(test)]
mod column_fit_tests;
mod columns;
mod fan;
mod fans;
pub(crate) mod grid;
#[cfg(test)]
mod hit_tests;
#[cfg(test)]
mod margin_tests;
mod pyramid;
#[cfg(test)]
mod render_tests;
mod scale;
mod scale_table;
#[cfg(test)]
mod scale_tests;
mod size;
#[cfg(test)]
mod tests;
mod tripeaks;
#[cfg(test)]
mod zoom_tests;

use oxysol_core::{PileRef, PileSnapshot, Variant};
use ratatui::layout::{Margin, Position, Rect};

pub use chrome::{
    BOARD_MIN_WIDTH, Chrome, Class, FRAME_INSET, GUIDE_WIDTH, GUIDE_WIDTH_WIDE, MOVES_ROWS,
    MOVES_ROWS_TALL, STANDARD_MIN_WIDTH, WIDE_MIN_WIDTH, chrome, chrome_panels, chrome_panels_for,
    chrome_with, text_row,
};
pub use scale::{
    ChromeScale, DialogScale, DockScale, FanScale, GapsScale, GuideWindowScale, HelpScale,
    HowToPlayScale, InterfaceSize, MovesWindowScale, QuickOptionsScale, Scale,
};
pub use scale_table::SCALES;
pub use size::{CardSize, FAN_BUDGET, SIZES};

/// Free cells the thinnest aura needs on each side of a card.
const THIN_MARGIN: u16 = 1;

/// The pane a board is placed in and the free cells kept on each of its sides for the aura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Room {
    pub area: Rect,
    pub margin: u16,
}

impl From<Rect> for Room {
    fn from(area: Rect) -> Self {
        Self { area, margin: 0 }
    }
}

/// The place of one pile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PileGeometry {
    pub pile: PileRef,
    /// Where the first card of the pile sits; the outline of an empty pile.
    pub slot: Rect,
    /// Bounding box and drop zone: the whole strip of a column, the fan of a waste.
    pub area: Rect,
    /// One rectangle per card, bottom to top. Covered cards overlap the cards above them; cards
    /// that are never visible share the rectangle of the pile.
    pub cards: Vec<Rect>,
    /// Leading face-down cards drawn as one row with a counter; their rectangles are that row.
    pub collapsed: usize,
}

/// What lies under a terminal cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hit {
    pub pile: PileRef,
    /// The topmost visible card under the cell; `None` for an empty slot or the free part of a
    /// column.
    pub card: Option<usize>,
}

/// The geometry of a whole board. `piles` follows the order of `Game::piles()`, which is also the
/// drawing order: a later card is drawn over an earlier one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardGeometry {
    pub card: CardSize,
    /// The interface size step the layout resolved for this geometry.
    pub scale: InterfaceSize,
    pub piles: Vec<PileGeometry>,
    /// Clickable board-action button slot placed by layouts whose game offers one (redeal in fan
    /// layouts, close-gaps in grid layouts).
    pub redeal: Option<Rect>,
    /// What the pane had to show whole, as it was placed before the pane cut it: the cards or the
    /// empty slot of each pile, then the redeal button.
    #[cfg(feature = "dev")]
    pub whole: Vec<Rect>,
}

impl BoardGeometry {
    /// The geometry of `pile`.
    pub fn pile(&self, pile: PileRef) -> Option<&PileGeometry> {
        self.piles.iter().find(|geometry| geometry.pile == pile)
    }

    /// The card, or else the pile, under the cell (`column`, `row`).
    pub fn hit(&self, column: u16, row: u16) -> Option<Hit> {
        let at = Position::new(column, row);
        let on_card = self.piles.iter().rev().find_map(|pile| {
            let index = pile.cards.iter().rposition(|rect| rect.contains(at))?;
            Some(Hit {
                pile: pile.pile,
                card: Some(index),
            })
        });
        on_card.or_else(|| {
            self.piles
                .iter()
                .rev()
                .find(|pile| pile.area.contains(at))
                .map(|pile| Hit {
                    pile: pile.pile,
                    card: None,
                })
        })
    }

    /// Free cells between the cards, the empty slots and the edge of `area` on the tightest side:
    /// how thick an aura the board has room for.
    pub fn margin(&self, area: Rect) -> u16 {
        self.piles
            .iter()
            .flat_map(|pile| pile.cards.iter().chain([&pile.slot]))
            .chain(&self.redeal)
            .map(|rect| {
                let left = rect.x.saturating_sub(area.x);
                let top = rect.y.saturating_sub(area.y);
                let right = area.right().saturating_sub(rect.right());
                let bottom = area.bottom().saturating_sub(rect.bottom());
                left.min(top).min(right).min(bottom)
            })
            .min()
            .unwrap_or(0)
    }

    /// Whether no column had to stack its cards exactly on each other to fit.
    fn fans_cleanly(&self) -> bool {
        self.piles
            .iter()
            .filter(|placed| placed.pile.is_tableau())
            .all(|placed| {
                let shown = placed.cards.get(placed.collapsed..).unwrap_or_default();
                shown.windows(2).all(|pair| pair[0] != pair[1])
            })
    }

    #[cfg(feature = "dev")]
    fn places(&self) -> Vec<Rect> {
        let of_pile = |pile: &PileGeometry| {
            let slot = (!pile.pile.is_pyramid()).then_some(pile.slot);
            pile.cards.iter().copied().reduce(Rect::union).or(slot)
        };
        let piles = self.piles.iter().filter_map(of_pile);
        piles.chain(self.redeal).collect()
    }

    /// Cuts every rectangle to `area`, so nothing is drawn or clicked outside it.
    pub(crate) fn clamp(&mut self, area: Rect) {
        #[cfg(feature = "dev")]
        {
            self.whole = self.places();
        }
        for pile in &mut self.piles {
            pile.slot = pile.slot.intersection(area);
            pile.area = pile.area.intersection(area);
            for rect in &mut pile.cards {
                *rect = rect.intersection(area);
            }
        }
        if let Some(redeal) = &mut self.redeal {
            *redeal = redeal.intersection(area);
        }
    }
}

/// How a family places its piles on the board.
pub trait BoardLayout: Sync {
    /// Places the piles of `variant` (as listed by `Game::piles()`) inside `room.area`, with the
    /// largest card size that fits and no larger than `limit`. A layout that was given a margin
    /// tightens its gaps before it takes a smaller card.
    fn compute(
        &self,
        variant: Variant,
        piles: &[PileSnapshot],
        room: Room,
        limit: Option<CardSize>,
        wider_fan: bool,
        interface_size: InterfaceSize,
    ) -> BoardGeometry;
}

/// The column layout: a top row of stock, waste, cells and foundations above fanned tableaus.
pub struct ColumnsLayout;

/// The pyramid layout: seven overlapping rows with the stock, waste and removed cards below.
pub struct PyramidLayout;

/// The peaks layout: four overlapping rows forming three peaks, with the stock and waste below.
pub struct PeaksLayout;

/// The horizontal fans layout: foundations and a redeal slot above a 6×3 grid of sideways fans.
pub struct FansLayout;

/// The 5×5 grid layout: stock and close-gaps button on the left, a centered grid, and removed
/// cards on the right.
pub struct GridLayout;

impl BoardLayout for ColumnsLayout {
    fn compute(
        &self,
        variant: Variant,
        piles: &[PileSnapshot],
        room: Room,
        limit: Option<CardSize>,
        wider_fan: bool,
        interface_size: InterfaceSize,
    ) -> BoardGeometry {
        columns::compute(variant, piles, room, limit, wider_fan, interface_size)
    }
}

impl BoardLayout for PyramidLayout {
    fn compute(
        &self,
        _variant: Variant,
        piles: &[PileSnapshot],
        room: Room,
        limit: Option<CardSize>,
        wider_fan: bool,
        interface_size: InterfaceSize,
    ) -> BoardGeometry {
        pyramid::compute(piles, room, limit, wider_fan, interface_size)
    }
}

impl BoardLayout for PeaksLayout {
    fn compute(
        &self,
        _variant: Variant,
        piles: &[PileSnapshot],
        room: Room,
        limit: Option<CardSize>,
        wider_fan: bool,
        interface_size: InterfaceSize,
    ) -> BoardGeometry {
        tripeaks::compute(piles, room, limit, wider_fan, interface_size)
    }
}

impl BoardLayout for FansLayout {
    fn compute(
        &self,
        _variant: Variant,
        piles: &[PileSnapshot],
        room: Room,
        limit: Option<CardSize>,
        wider_fan: bool,
        interface_size: InterfaceSize,
    ) -> BoardGeometry {
        fans::compute(piles, room.area, limit, wider_fan, interface_size)
    }
}

impl BoardLayout for GridLayout {
    fn compute(
        &self,
        variant: Variant,
        piles: &[PileSnapshot],
        room: Room,
        limit: Option<CardSize>,
        wider_fan: bool,
        interface_size: InterfaceSize,
    ) -> BoardGeometry {
        if matches!(variant, Variant::Nestor) {
            return columns::compute(variant, piles, room, limit, wider_fan, interface_size);
        }
        grid::compute(piles, room, limit, wider_fan, interface_size)
    }
}

/// Like [`BoardLayout::compute`] of `board`, with the requested `interface_size` scale (falling
/// back to the largest step that fits) and every rectangle clamped to the pane. `room.margin` is
/// the thickness of the aura the player wants. At each card size, largest first, the board keeps
/// that margin, else the thin one; a smaller card is taken only when not even the thin one fits,
/// and no margin at all only when no card size fits with it.
pub fn compute_for_scale(
    board: &dyn BoardLayout,
    variant: Variant,
    piles: &[PileSnapshot],
    room: impl Into<Room>,
    limit: Option<CardSize>,
    wider_fan: bool,
    interface_size: InterfaceSize,
) -> BoardGeometry {
    let room = room.into();
    let place = |margin, limit| {
        let area = room.area.inner(Margin::new(margin, margin));
        let kept = Room { area, margin };
        board.compute(variant, piles, kept, limit, wider_fan, interface_size)
    };
    let thin = room.margin.min(THIN_MARGIN);
    let tries = if room.margin > thin { 2 } else { 1 };
    let roomy = SIZES
        .into_iter()
        .filter(|size| limit.is_none_or(|limit| size.width <= limit.width))
        .filter(|_| room.margin > 0)
        .flat_map(|size| {
            [room.margin, thin]
                .map(|margin| (size, margin))
                .into_iter()
                .take(tries)
        })
        .find_map(|(size, margin)| {
            let geometry = place(margin, Some(size));
            let holds = geometry.card == size
                && geometry.margin(room.area) >= margin
                && geometry.fans_cleanly();
            holds.then_some(geometry)
        });
    let mut geometry = roomy.unwrap_or_else(|| {
        let squeezed = place(thin, limit);
        if squeezed.margin(room.area) >= thin {
            squeezed
        } else {
            place(0, limit)
        }
    });
    geometry.clamp(room.area);
    geometry
}
