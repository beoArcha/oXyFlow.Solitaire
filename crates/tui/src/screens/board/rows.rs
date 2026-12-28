//! The rows of piles on the board: going straight to the row above or below, to an end of the row,
//! and round its ends. A row is the piles whose slots start at the same height, so it follows the
//! drawn table in every game, also in the overlapping rows of Pyramid and TriPeaks.

use oxysol_core::{PileRef, PileSnapshot, Variant};

use super::BoardScreen;
use super::cursor::{Cursor, Dir, center, focusable, nearest, slot_of};
use crate::layout::BoardGeometry;

/// The column a walk from row to row keeps to. The rows have different piles, so the pile below the
/// nearest pile above is often another one; aiming at the start of the walk makes the way back end
/// where it began.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct RowWalk {
    aim: PileRef,
    reached: PileRef,
}

/// The focusable piles in the row of `from`, left to right.
fn row_of(
    variant: Variant,
    piles: &[PileSnapshot],
    geometry: &BoardGeometry,
    from: PileRef,
) -> Vec<PileRef> {
    let Some(height) = slot_of(geometry, from).map(|slot| slot.y) else {
        return Vec::new();
    };
    let mut row: Vec<(u16, PileRef)> = piles
        .iter()
        .filter(|snapshot| focusable(variant, snapshot))
        .filter_map(|snapshot| Some((slot_of(geometry, snapshot.pile)?, snapshot.pile)))
        .filter(|(slot, _)| slot.y == height)
        .map(|(slot, pile)| (slot.x, pile))
        .collect();
    row.sort_by_key(|(x, _)| *x);
    row.into_iter().map(|(_, pile)| pile).collect()
}

/// The first (`last` false) or the last focusable pile in the row of `from`.
pub(super) fn row_end(
    variant: Variant,
    piles: &[PileSnapshot],
    geometry: &BoardGeometry,
    from: PileRef,
    last: bool,
) -> Option<PileRef> {
    let row = row_of(variant, piles, geometry, from);
    if last { row.last() } else { row.first() }.copied()
}

/// The pile at the other end of the row, when `from` is the end that a step to the right
/// (`forward`) or to the left would leave.
fn round_the_end(
    variant: Variant,
    piles: &[PileSnapshot],
    geometry: &BoardGeometry,
    from: PileRef,
    forward: bool,
) -> Option<PileRef> {
    (row_end(variant, piles, geometry, from, forward)? == from)
        .then(|| row_end(variant, piles, geometry, from, !forward))
        .flatten()
}

/// The pile an arrow key goes to: the nearest one in direction `dir`, and past an end of the row the
/// pile at its other end.
pub(super) fn beside(
    variant: Variant,
    piles: &[PileSnapshot],
    geometry: &BoardGeometry,
    from: PileRef,
    dir: Dir,
) -> Option<PileRef> {
    let round = match dir {
        Dir::Left | Dir::Right => round_the_end(variant, piles, geometry, from, dir == Dir::Right),
        Dir::Up | Dir::Down => None,
    };
    round.or_else(|| nearest(variant, piles, geometry, from, dir))
}

/// The pile closest to the column of `aim` in the next row above or below (`down`) `from` that has a
/// focusable pile; of two equally close ones the left.
pub(super) fn in_next_row(
    variant: Variant,
    piles: &[PileSnapshot],
    geometry: &BoardGeometry,
    from: PileRef,
    aim: PileRef,
    down: bool,
) -> Option<PileRef> {
    let height = slot_of(geometry, from)?.y;
    let (column, _) = center(slot_of(geometry, aim)?);
    piles
        .iter()
        .filter(|snapshot| focusable(variant, snapshot))
        .filter_map(|snapshot| Some((slot_of(geometry, snapshot.pile)?, snapshot.pile)))
        .filter(|(slot, _)| {
            if down {
                slot.y > height
            } else {
                slot.y < height
            }
        })
        .min_by_key(|(slot, _)| {
            let (x, _) = center(*slot);
            (slot.y.abs_diff(height), x.abs_diff(column), slot.x)
        })
        .map(|(_, pile)| pile)
}

impl BoardScreen {
    /// Goes to the row of piles above or below, whatever the depth of the focus. At the outer row
    /// the cursor stays as it is.
    pub(super) fn step_row(&mut self, down: bool) {
        self.leave_panel();
        let Some(variant) = self.session.as_ref().map(|session| session.variant()) else {
            return;
        };
        let from = self.cursor.pile;
        let aim = self
            .pointer
            .row_walk
            .filter(|walk| walk.reached == from)
            .map_or(from, |walk| walk.aim);
        let piles = self.piles();
        let target = self
            .placed()
            .and_then(|geometry| in_next_row(variant, &piles, geometry, from, aim, down));
        if let Some(pile) = target {
            self.cursor = Cursor { pile, depth: 1 };
            self.pointer.row_walk = Some(RowWalk { aim, reached: pile });
        }
    }

    /// Goes to the first or the last pile of the row.
    pub(super) fn go_to_row_end(&mut self, last: bool) {
        self.leave_panel();
        let Some(variant) = self.session.as_ref().map(|session| session.variant()) else {
            return;
        };
        let piles = self.piles();
        let target = self
            .placed()
            .and_then(|geometry| row_end(variant, &piles, geometry, self.cursor.pile, last));
        if let Some(pile) = target {
            self.cursor = Cursor { pile, depth: 1 };
        }
    }
}
