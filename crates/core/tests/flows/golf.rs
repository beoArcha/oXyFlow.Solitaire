//! Golf through `Session`: plays onto the waste, the one-pass stock, undo, redo and restore.

use crate::common::{SEED, assert_restores, drain_stock, pile_len, waste_top};
use oxysol_core::{Move, MoveError, PileRef, Session, Variant};

const STOCK_AFTER_DEAL: usize = 16;

fn play(column: u8) -> Move {
    Move::Transfer {
        from: PileRef::Tableau(column),
        to: PileRef::Waste,
        count: 1,
    }
}

#[test]
fn a_scripted_run_plays_down_a_column_and_undoes_it() {
    let mut session = Session::new(Variant::Golf, SEED);
    assert_eq!(waste_top(&session).as_deref(), Some("Three"));
    assert_eq!(session.apply(play(0)), Ok(()));
    assert_eq!(waste_top(&session).as_deref(), Some("Two"));
    assert_eq!(session.apply(play(0)), Ok(()));
    assert_eq!(waste_top(&session).as_deref(), Some("Ace"));
    assert_eq!(pile_len(&session, PileRef::Tableau(0)), 3);

    assert_eq!(session.apply(play(0)), Err(MoveError::TargetRejects));
    assert_eq!(pile_len(&session, PileRef::Tableau(0)), 3);

    assert!(session.undo());
    assert!(session.undo());
    assert_eq!(waste_top(&session).as_deref(), Some("Three"));
    assert_eq!(pile_len(&session, PileRef::Tableau(0)), 5);
    assert!(session.redo());
    assert_eq!(waste_top(&session).as_deref(), Some("Two"));
}

#[test]
fn the_stock_is_one_pass_and_survives_undo_and_restore() {
    let mut session = Session::new(Variant::Golf, SEED);
    drain_stock(&mut session, STOCK_AFTER_DEAL);

    assert!(session.undo());
    assert_eq!(pile_len(&session, PileRef::Stock), 1);
    assert_restores(&session);
}

#[test]
fn the_variant_is_saved_by_name() {
    let session = Session::new(Variant::Golf, SEED);
    let json = serde_json::to_string(&session.record()).expect("the record serializes");
    assert!(json.contains(r#""variant":"golf""#), "{json}");
}
