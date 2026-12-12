//! Replay of a forced finish on a restored record: the check the random playouts and the curated
//! seeds both make.

use oxysol_core::{Move, Session};

/// Restores `session`'s record, applies `moves` one after another and requires every one legal and
/// the last one a win. `label` names the deal in every failure.
pub fn replay(session: &Session, moves: &[Move], label: &str) {
    let restored = Session::restore(session.record());
    assert!(
        restored.is_ok(),
        "{label}: the forced finish does not restore: {:?}",
        restored.as_ref().err()
    );
    let Ok(mut replay) = restored else {
        return;
    };
    for (index, mv) in moves.iter().copied().enumerate() {
        assert_eq!(
            replay.apply(mv),
            Ok(()),
            "{label}: forced move {index} {mv:?} was rejected"
        );
    }
    assert!(
        replay.game().is_won(),
        "{label}: the forced finish does not win"
    );
}
