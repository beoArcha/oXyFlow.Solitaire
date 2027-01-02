//! The cursor: a pile and a depth inside it, and movement between piles by geometry.

use oxysol_core::{Move, PileRef, PileSnapshot, Session, StockKind, Variant};
use ratatui::layout::Rect;

use super::choices::Choice;
use crate::action::Nav;
use crate::layout::BoardGeometry;
use crate::widgets::focus::step;

/// A direction of cursor movement on the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub(super) const fn from_nav(action: Nav) -> Option<Self> {
        match action {
            Nav::Up => Some(Dir::Up),
            Nav::Down => Some(Dir::Down),
            Nav::Left => Some(Dir::Left),
            Nav::Right => Some(Dir::Right),
            Nav::FocusNext
            | Nav::FocusPrevious
            | Nav::Select
            | Nav::Back
            | Nav::PageUp
            | Nav::PageDown
            | Nav::Home
            | Nav::End
            | Nav::Quit
            | Nav::ForceQuit
            | Nav::Help
            | Nav::Rules => None,
        }
    }
}

/// The pile under the cursor and how many cards from its top the focus reaches (`1` is the top
/// card). Only a tableau column has a depth beyond `1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Cursor {
    pub pile: PileRef,
    pub depth: usize,
}

/// Whether the cursor may rest on the pile: every pile except an empty Pyramid position or an
/// empty slot in a compacting grid.
pub(super) fn focusable(variant: Variant, snapshot: &PileSnapshot) -> bool {
    !snapshot.cards.is_empty()
        || (!snapshot.pile.is_pyramid()
            && !(variant.spec().stock == StockKind::RefillGrid && snapshot.pile.is_tableau()))
}

/// How deep the focus may reach into the pile: the face-up cards of a column, else one.
pub(super) fn max_depth(snapshot: &PileSnapshot) -> usize {
    if !snapshot.pile.has_depth() {
        return 1;
    }
    let face_up = snapshot
        .cards
        .iter()
        .rev()
        .take_while(|card| card.face_up)
        .count();
    face_up.max(1)
}

/// Bottom-left card of a seven-row Pyramid layout (rows 0..=6).
const PYRAMID_START: PileRef = PileRef::Pyramid { row: 6, index: 0 };
/// Bottom-left card of a four-row TriPeaks layout (rows 0..=3).
const TRIPEAKS_START: PileRef = PileRef::Pyramid { row: 3, index: 0 };

impl Cursor {
    /// Where the cursor starts: the first column, the bottom-left of a pyramid or peak layout,
    /// else the first pile.
    pub(super) fn initial(piles: &[PileSnapshot]) -> Self {
        let preferred = [PileRef::Tableau(0), PYRAMID_START, TRIPEAKS_START];
        let pile = preferred
            .into_iter()
            .find(|wanted| piles.iter().any(|snapshot| snapshot.pile == *wanted))
            .or_else(|| piles.first().map(|snapshot| snapshot.pile))
            .unwrap_or(PileRef::Stock);
        Self { pile, depth: 1 }
    }

    /// Moves the focus back onto the deepest face-up card when a pointer left it deeper, on a
    /// face-down card.
    pub(super) fn clamp_to_face_up(&mut self, snapshot: &PileSnapshot) {
        self.depth = self.depth.min(max_depth(snapshot));
    }

    /// Deepens the focus by one card; `false` at the limit.
    pub(super) fn deeper(&mut self, snapshot: &PileSnapshot) -> bool {
        let deeper = self.depth < max_depth(snapshot);
        if deeper {
            self.depth += 1;
        }
        deeper
    }

    /// Grows the run by one card, or from the deepest card back to the top one. `false` when the
    /// pile offers only one card.
    pub(super) fn run_more(&mut self, snapshot: &PileSnapshot) -> bool {
        let limit = max_depth(snapshot);
        if limit <= 1 {
            return false;
        }
        self.depth = if self.depth < limit {
            self.depth + 1
        } else {
            1
        };
        true
    }

    /// Lifts the focus by one card; `false` at the top card.
    pub(super) fn shallower(&mut self) -> bool {
        let shallower = self.depth > 1;
        if shallower {
            self.depth -= 1;
        }
        shallower
    }

    /// Shrinks the run by one card, or from the top card to the whole run. `false` when the pile
    /// offers only one card.
    pub(super) fn run_less(&mut self, snapshot: &PileSnapshot) -> bool {
        if self.shallower() {
            return true;
        }
        let limit = max_depth(snapshot);
        if limit <= 1 {
            return false;
        }
        self.depth = limit;
        true
    }
}

pub(super) fn center(rect: Rect) -> (i32, i32) {
    (
        2 * i32::from(rect.x) + i32::from(rect.width),
        2 * i32::from(rect.y) + i32::from(rect.height),
    )
}

/// Vertical distance counts twice as much as horizontal distance when picking the next pile.
const ROW_WEIGHT: i32 = 2;
/// Penalty multiplier for distance perpendicular to the movement axis.
const OFF_AXIS_WEIGHT: i32 = 4;

fn cost(from: (i32, i32), to: (i32, i32), dir: Dir) -> Option<(i32, i32)> {
    let (dx, dy) = (to.0 - from.0, (to.1 - from.1) * ROW_WEIGHT);
    let (along, across) = match dir {
        Dir::Left => (-dx, dy),
        Dir::Right => (dx, dy),
        Dir::Up => (-dy, dx),
        Dir::Down => (dy, dx),
    };
    (along > 0).then(|| (along + OFF_AXIS_WEIGHT * across.abs(), across.abs()))
}

pub(super) fn slot_of(geometry: &BoardGeometry, pile: PileRef) -> Option<Rect> {
    geometry
        .pile(pile)
        .map(|placed| placed.slot)
        .filter(|slot| slot.width > 0 && slot.height > 0)
}

/// The focusable pile nearest to `from` strictly in direction `dir`. A card row counts twice a
/// column, and a pile off the axis is penalized, so the pile straight across wins over a closer
/// one at an angle.
pub(super) fn nearest(
    variant: Variant,
    piles: &[PileSnapshot],
    geometry: &BoardGeometry,
    from: PileRef,
    dir: Dir,
) -> Option<PileRef> {
    let origin = center(slot_of(geometry, from)?);
    piles
        .iter()
        .filter(|snapshot| snapshot.pile != from && focusable(variant, snapshot))
        .filter_map(|snapshot| {
            let slot = slot_of(geometry, snapshot.pile)?;
            Some((snapshot.pile, cost(origin, center(slot), dir)?))
        })
        .min_by_key(|(_, cost)| *cost)
        .map(|(pile, _)| pile)
}

/// Reading order of the piles: stock, waste, foundations, cells, tableau columns, then pyramid
/// positions row by row.
fn reading_key(pile: PileRef) -> (u8, u8, u8) {
    match pile {
        PileRef::Stock => (0, 0, 0),
        PileRef::Waste => (1, 0, 0),
        PileRef::Foundation(index) => (2, index, 0),
        PileRef::Cell(index) => (3, index, 0),
        PileRef::Tableau(index) => (4, index, 0),
        PileRef::Pyramid { row, index } => (5, row, index),
    }
}

fn reading_order(variant: Variant, piles: &[PileSnapshot]) -> Vec<PileRef> {
    let mut order: Vec<PileRef> = piles
        .iter()
        .filter(|snapshot| focusable(variant, snapshot))
        .map(|snapshot| snapshot.pile)
        .collect();
    order.sort_by_key(|pile| reading_key(*pile));
    order
}

/// The focusable pile after `from` in reading order (`forward`) or before it, wrapping at both
/// ends, and whether the step wrapped. A cursor on a pile that is not focusable moves to the first
/// or the last one, which counts as a wrap.
pub(super) fn cycle_edge(
    variant: Variant,
    piles: &[PileSnapshot],
    from: PileRef,
    forward: bool,
) -> Option<(PileRef, bool)> {
    let order = reading_order(variant, piles);
    let (next, wrapped) = match order.iter().position(|pile| *pile == from) {
        Some(at) => {
            let next = step(at, order.len(), forward);
            (next, if forward { next <= at } else { next >= at })
        }
        None if forward => (0, true),
        None => (order.len().saturating_sub(1), true),
    };
    order.get(next).map(|pile| (*pile, wrapped))
}

/// The first (`last` false) or the last focusable pile in reading order.
pub(super) fn end_pile(variant: Variant, piles: &[PileSnapshot], last: bool) -> Option<PileRef> {
    let order = reading_order(variant, piles);
    if last { order.last() } else { order.first() }.copied()
}

fn screen_key(geometry: Option<&BoardGeometry>, pile: PileRef) -> (u16, u16, (u8, u8, u8)) {
    let pos = geometry
        .and_then(|placed| slot_of(placed, pile))
        .map_or((u16::MAX, u16::MAX), |slot| (slot.y, slot.x));
    (pos.0, pos.1, reading_key(pile))
}

/// Unique destination piles of `choices` (excluding `source`), ordered row by row from top to
/// bottom and left to right within each row.
pub(super) fn target_piles(
    choices: &[Choice],
    source: PileRef,
    geometry: Option<&BoardGeometry>,
) -> Vec<PileRef> {
    let mut targets: Vec<PileRef> = choices
        .iter()
        .filter_map(|choice| choice.target)
        .filter(|&pile| pile != source)
        .collect();
    targets.sort_by_key(|&pile| screen_key(geometry, pile));
    targets.dedup();
    targets
}

/// The legal target after `from` in screen reading order (`forward`) or before it, wrapping at
/// both ends. Returns whether stepping from an existing target wrapped past the end of `targets`.
/// From a pile that is not a target, moves in the key's direction to the nearest target after or
/// before it (wrapping if needed) and reports `false` so `Tab` visits a target before any panel.
pub(super) fn step_target(
    targets: &[PileRef],
    from: PileRef,
    geometry: Option<&BoardGeometry>,
    forward: bool,
) -> Option<(PileRef, bool)> {
    if targets.is_empty() {
        return None;
    }
    if let Some(at) = targets.iter().position(|&pile| pile == from) {
        let next = step(at, targets.len(), forward);
        let wrapped = if forward { next <= at } else { next >= at };
        return Some((targets[next], wrapped));
    }
    let origin = screen_key(geometry, from);
    let next = if forward {
        targets
            .iter()
            .copied()
            .find(|&pile| screen_key(geometry, pile) > origin)
            .or_else(|| targets.first().copied())
    } else {
        targets
            .iter()
            .rev()
            .copied()
            .find(|&pile| screen_key(geometry, pile) < origin)
            .or_else(|| targets.last().copied())
    };
    next.map(|pile| (pile, false))
}

fn closest_matching(
    piles: &[PileSnapshot],
    geometry: &BoardGeometry,
    from: PileRef,
    keep: impl Fn(&PileSnapshot) -> bool,
) -> Option<PileRef> {
    let origin = slot_of(geometry, from).map(center);
    piles
        .iter()
        .filter(|snapshot| keep(snapshot))
        .filter_map(|snapshot| {
            let (x, y) = center(slot_of(geometry, snapshot.pile)?);
            let distance =
                origin.map_or(0, |(ox, oy)| (x - ox).abs() + (y - oy).abs() * ROW_WEIGHT);
            Some((snapshot.pile, distance))
        })
        .min_by_key(|(_, distance)| *distance)
        .map(|(pile, _)| pile)
}

/// The focusable pile closest to `from` in any direction; used when the cursor's own pile
/// disappears (a pyramid position or grid card that was removed).
pub(super) fn closest(
    variant: Variant,
    piles: &[PileSnapshot],
    geometry: &BoardGeometry,
    from: PileRef,
) -> Option<PileRef> {
    closest_matching(piles, geometry, from, |snapshot| {
        focusable(variant, snapshot)
    })
}

/// Whether `pile` should give up focus after a removal, undo or redo in Pyramid: an empty or
/// covered pyramid slot, an empty waste, or a stock with no cards and no legal stock move.
pub(super) fn needs_free_pyramid_focus(
    session: &Session,
    piles: &[PileSnapshot],
    pile: PileRef,
) -> bool {
    let Some(snapshot) = piles.iter().find(|snapshot| snapshot.pile == pile) else {
        return true;
    };
    match pile {
        PileRef::Pyramid { .. } => snapshot.cards.is_empty() || session.game().is_covered(pile),
        PileRef::Waste => snapshot.cards.is_empty(),
        PileRef::Stock => {
            snapshot.cards.is_empty() && !session.legal_moves().contains(&Move::Stock)
        }
        PileRef::Foundation(_) | PileRef::Cell(_) | PileRef::Tableau(_) => false,
    }
}

/// The nearest free (uncovered, non-empty) pyramid card to `from`, or the waste or stock when
/// usable if the pyramid has no free card.
pub(super) fn free_pyramid_target(
    session: &Session,
    piles: &[PileSnapshot],
    geometry: &BoardGeometry,
    from: PileRef,
) -> Option<PileRef> {
    let game = session.game();
    let free_card = closest_matching(piles, geometry, from, |snapshot| {
        snapshot.pile.is_pyramid() && !snapshot.cards.is_empty() && !game.is_covered(snapshot.pile)
    });
    if free_card.is_some() {
        return free_card;
    }
    let has_waste = piles
        .iter()
        .any(|snapshot| snapshot.pile == PileRef::Waste && !snapshot.cards.is_empty());
    if has_waste {
        return Some(PileRef::Waste);
    }
    let stock_usable = piles
        .iter()
        .any(|snapshot| snapshot.pile == PileRef::Stock && !snapshot.cards.is_empty())
        || session.legal_moves().contains(&Move::Stock);
    if stock_usable {
        return Some(PileRef::Stock);
    }
    closest(session.variant(), piles, geometry, from)
}
