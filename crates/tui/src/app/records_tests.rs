use oxysol_core::{DrawCount, PyramidRules, Variant};
use ratatui::crossterm::event::KeyCode;

use super::records::{WonGame, personal_best};
use crate::Modal;
use crate::action::Screen;
use crate::dialog::DialogRequest;
use crate::screens::Effect;
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::storage::{GameId, Outcome};
use crate::test_support::{Harness, TRUE_COLOR, capture_logs};
use crate::widgets::overlay::{PersonalBest, WinDialog};

const KLONDIKE: Variant = Variant::Klondike(DrawCount::Three);

fn game(id: i64, undo_allowed: bool, elapsed_ms: u64, moves: u32) -> WonGame {
    WonGame {
        id: GameId(id),
        variant: KLONDIKE,
        undo_allowed,
        elapsed_ms,
        moves,
    }
}

#[test]
fn a_first_win_is_no_personal_best() {
    assert_eq!(
        personal_best((None, None), game(1, true, 90_000, 80)),
        PersonalBest::default()
    );
}

#[test]
fn a_faster_or_shorter_win_beats_the_best_earlier_win() {
    let best = (Some(100_000), Some(90));
    assert_eq!(
        personal_best(best, game(3, true, 110_000, 85)),
        PersonalBest {
            time: false,
            moves: true
        }
    );
    assert_eq!(
        personal_best(best, game(3, true, 99_000, 99)),
        PersonalBest {
            time: true,
            moves: false
        }
    );
}

#[test]
fn a_tie_is_no_personal_best() {
    assert_eq!(
        personal_best((Some(90_000), Some(80)), game(3, true, 90_000, 80)),
        PersonalBest::default()
    );
}

#[test]
fn the_win_dialog_opened_by_a_faster_game_marks_the_best_time() {
    let mut storage = MemoryStorage::new();
    storage
        .history
        .push(HistoryRow::finished(1, KLONDIKE, 7, Outcome::Won, 120_000));
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(7),
        undo_allowed: true,
    });
    h.advance(60);
    h.app.apply(Effect::Open(DialogRequest::Win));
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Win(WinDialog {
            focus: 0,
            best: PersonalBest {
                time: true,
                moves: false
            },
            ..
        }))
    ));
}

#[test]
fn same_seed_deals_the_won_game_again_from_the_win_dialog() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 120, 40);
    h.app.apply(Effect::Start {
        variant: Variant::Pyramid(PyramidRules::Relaxed),
        seed: Some(9),
        undo_allowed: true,
    });
    h.app.apply(Effect::Open(DialogRequest::Win));
    h.press(KeyCode::Right);
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());
    assert_eq!(h.app.screen(), Screen::Board);
    let dealt = h
        .app
        .board()
        .session()
        .map(|session| (session.variant(), session.seed()));
    assert_eq!(dealt, Some((Variant::Pyramid(PyramidRules::Relaxed), 9)));
}

#[test]
fn a_failed_read_of_the_personal_bests_logs_the_error_itself() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 120, 40);
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(7),
        undo_allowed: true,
    });
    h.storage.borrow_mut().failing = true;

    let events = capture_logs(|| h.app.apply(Effect::Open(DialogRequest::Win)));

    let warning = events
        .iter()
        .find(|event| event.message == "the personal bests could not be read")
        .expect("personal bests warning");
    assert_eq!(
        warning.error_chain,
        ["storage backend failed: injected failure"]
    );
}
