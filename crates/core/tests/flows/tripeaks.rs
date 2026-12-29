//! TriPeaks through `Session`: plays onto the waste, uncovering cards when both children leave,
//! the one-pass stock, undo, redo and restore.

use crate::common::{SEED, assert_restores, drain_stock, pile_len};
use oxysol_core::{Move, MoveError, PileRef, Session, Variant};

const STOCK_AFTER_DEAL: usize = 23;
const UNCOVER_SEED: u64 = 1;

fn peak(row: u8, index: u8) -> PileRef {
    PileRef::Pyramid { row, index }
}

fn play(row: u8, index: u8) -> Move {
    Move::Transfer {
        from: peak(row, index),
        to: PileRef::Waste,
        count: 1,
    }
}

#[test]
fn two_legal_plays_uncover_the_parent_and_undo_re_covers_it() {
    let mut session = Session::new(Variant::TriPeaks, UNCOVER_SEED);
    let parent = peak(2, 6);
    let moves = [play(3, 7), play(3, 6)];

    assert!(
        session.game().is_covered(parent),
        "TriPeaks seed {UNCOVER_SEED}: {parent:?} starts covered"
    );
    assert_eq!(
        session.apply(moves[0]),
        Ok(()),
        "TriPeaks seed {UNCOVER_SEED}"
    );
    assert!(
        session.game().is_covered(parent),
        "TriPeaks seed {UNCOVER_SEED}: one child still covers {parent:?}"
    );
    assert_eq!(
        session.apply(moves[1]),
        Ok(()),
        "TriPeaks seed {UNCOVER_SEED}"
    );
    assert!(
        !session.game().is_covered(parent),
        "TriPeaks seed {UNCOVER_SEED}: no child covers {parent:?}"
    );

    assert!(
        session.undo() == Ok(true),
        "TriPeaks seed {UNCOVER_SEED}: undo"
    );
    assert!(
        session.game().is_covered(parent),
        "TriPeaks seed {UNCOVER_SEED}: the first child covers {parent:?} again"
    );
    assert!(
        session.redo() == Ok(true),
        "TriPeaks seed {UNCOVER_SEED}: redo"
    );
    assert!(
        !session.game().is_covered(parent),
        "TriPeaks seed {UNCOVER_SEED}: no child covers {parent:?} after redo"
    );
}

#[test]
fn the_stock_is_one_pass_and_survives_undo_and_restore() {
    let mut session = Session::new(Variant::TriPeaks, SEED);
    drain_stock(&mut session, STOCK_AFTER_DEAL);
    assert_eq!(session.apply(play(0, 0)), Err(MoveError::Blocked));

    assert!(session.undo() == Ok(true));
    assert_eq!(pile_len(&session, PileRef::Stock), 1);
    assert_restores(&session);
}
