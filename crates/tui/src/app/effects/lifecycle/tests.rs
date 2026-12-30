//! Tests of resume and restore-error logging in the game lifecycle.

use oxysol_core::{FreeCellRules, Move, Session, Variant};
use tracing::Level;

use crate::effect::Effect;
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::storage::{GameId, SavedGame};
use crate::test_support::{Harness, TRUE_COLOR, capture_logs};

#[test]
fn restore_error_keeps_its_move_error_cause_and_save_context() {
    let variant = Variant::FreeCell(FreeCellRules::Classic);
    let mut record = Session::new(variant, 99).record();
    record.moves.push(Move::Stock);
    record.cursor = 1;
    let storage = MemoryStorage {
        saved: crate::storage::memory::SavedDeals::with_game(SavedGame {
            id: GameId(5),
            record,
            elapsed_ms: 8_000,
            undo_allowed: true,
        }),
        history: vec![HistoryRow::open(5, variant, 99)],
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);

    let events = capture_logs(|| h.app.apply(Effect::Resume));

    let warn = events
        .iter()
        .find(|e| {
            e.level == Level::WARN && e.message.contains("the saved game could not be restored")
        })
        .expect("restore warning");
    assert!(warn.error_chain.len() >= 2, "{warn:?}");
    assert!(
        warn.error_chain[0].contains("rejected while replaying"),
        "{warn:?}"
    );
    assert_eq!(warn.field("id"), Some("5"), "{warn:?}");
    assert_eq!(warn.field("seed"), Some("99"), "{warn:?}");
    assert_eq!(warn.field("cursor"), Some("1"), "{warn:?}");
    assert_eq!(warn.field("moves_len"), Some("1"), "{warn:?}");
}

#[test]
fn resuming_a_saved_game_logs_info_with_context() {
    let variant = Variant::FreeCell(FreeCellRules::Classic);
    let record = Session::new(variant, 17).record();
    let storage = MemoryStorage {
        saved: crate::storage::memory::SavedDeals::with_game(SavedGame {
            id: GameId(3),
            record,
            elapsed_ms: 2_000,
            undo_allowed: true,
        }),
        history: vec![HistoryRow::open(3, variant, 17)],
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);

    let events = capture_logs(|| h.app.apply(Effect::Resume));

    let resumed = events
        .iter()
        .find(|e| e.level == Level::INFO && e.message.contains("saved game resumed"))
        .expect("resume info event");
    assert_eq!(resumed.field("id"), Some("3"), "{resumed:?}");
    assert_eq!(resumed.field("seed"), Some("17"), "{resumed:?}");
}
