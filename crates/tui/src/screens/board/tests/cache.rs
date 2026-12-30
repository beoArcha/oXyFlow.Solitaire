//! The board asks the session for the hint and the legal moves; the session answers from its cache
//! until the position changes, so redrawing changes nothing and no position walks in a circle.

use oxysol_core::{DrawCount, Move, Session, Variant};

use super::*;
use crate::action::{BoardCommand, BoardInput};
use crate::screens::board::status;
use crate::settings::{HintMode, Settings};

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const SEED: u64 = 2;
const ALASKA: Variant = Variant::Yukon(oxysol_core::YukonRules::Alaska);

fn row(h: &mut Harness, prefix: &str) -> String {
    h.lines()
        .into_iter()
        .map(|line| line.trim().to_owned())
        .find(|line| line.starts_with(prefix))
        .unwrap_or_default()
}

fn usable(h: &Harness) -> Vec<BoardInput> {
    board(h).guidance().map_or_else(Vec::new, |g| g.usable)
}

fn hint_offered(h: &Harness) -> bool {
    usable(h).contains(&BoardInput::Command(BoardCommand::Hint))
}

fn resumed_with_full_knowledge(variant: Variant, seed: u64, moves: &[Move]) -> Harness {
    let mut session = Session::new(variant, seed);
    for mv in moves {
        assert_eq!(session.apply(*mv), Ok(()));
    }
    let settings = Settings {
        hint_mode: HintMode::Full,
        ..Settings::default()
    };
    let storage = MemoryStorage {
        settings: Some(settings),
        saved: crate::storage::memory::SavedDeals::with_game(SavedGame {
            id: GameId(1),
            record: session.record(),
            elapsed_ms: 0,
            undo_allowed: true,
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.app.apply(Effect::Resume);
    h.lines();
    h
}

fn stock_len(session: &Session) -> usize {
    session
        .game()
        .piles()
        .iter()
        .find(|pile| pile.pile == PileRef::Stock)
        .map_or(0, |pile| pile.cards.len())
}

#[test]
fn drawing_the_board_again_keeps_the_same_answers() {
    let mut h = start(KLONDIKE, 5);
    let now = row(&mut h, "Now:");
    let possible = row(&mut h, "Do:");
    let offered = hint_offered(&h);
    let hint = session(&h).hint();
    for _ in 0..3 {
        assert_eq!(row(&mut h, "Now:"), now);
        assert_eq!(row(&mut h, "Do:"), possible);
        assert_eq!(hint_offered(&h), offered);
        assert_eq!(session(&h).hint(), hint);
    }
}

#[test]
fn a_full_stock_round_leaves_no_hint_until_an_undo() {
    let fresh = Session::new(KLONDIKE, SEED);
    let moves = vec![Move::Stock; stock_len(&fresh) + 1];
    let mut h = resumed(KLONDIKE, SEED, &moves);

    assert!(!hint_offered(&h), "the deal position is a repeat");
    h.type_char('h');
    assert_eq!(status(&h), Some(status::NO_HINT));
    assert_eq!(session(&h).hint(), None);
    assert!(!hint_offered(&h));

    h.type_char('u');
    assert!(session(&h).hint().is_some());
    assert!(hint_offered(&h), "the undone position is new again");
}

#[test]
fn a_redraw_never_asks_the_solver_for_a_hint() {
    let moves = [
        Move::Transfer {
            from: PileRef::Tableau(6),
            to: PileRef::Tableau(2),
            count: 5,
        },
        Move::Transfer {
            from: PileRef::Tableau(2),
            to: PileRef::Tableau(6),
            count: 4,
        },
        Move::Transfer {
            from: PileRef::Tableau(2),
            to: PileRef::Tableau(5),
            count: 5,
        },
        Move::Transfer {
            from: PileRef::Tableau(1),
            to: PileRef::Tableau(2),
            count: 5,
        },
        Move::Transfer {
            from: PileRef::Tableau(2),
            to: PileRef::Tableau(1),
            count: 4,
        },
        Move::Transfer {
            from: PileRef::Tableau(3),
            to: PileRef::Tableau(1),
            count: 2,
        },
        Move::Transfer {
            from: PileRef::Tableau(4),
            to: PileRef::Tableau(1),
            count: 3,
        },
        Move::Transfer {
            from: PileRef::Tableau(6),
            to: PileRef::Tableau(2),
            count: 3,
        },
        Move::Transfer {
            from: PileRef::Tableau(5),
            to: PileRef::Tableau(0),
            count: 4,
        },
        Move::Transfer {
            from: PileRef::Tableau(1),
            to: PileRef::Tableau(5),
            count: 2,
        },
        Move::Transfer {
            from: PileRef::Tableau(0),
            to: PileRef::Tableau(4),
            count: 2,
        },
    ];
    let mut h = resumed_with_full_knowledge(ALASKA, 11, &moves);
    assert_eq!(session(&h).hint_knowledge(), HintKnowledge::Full);
    assert!(session(&h).rule_hint().is_none());
    assert!(!hint_offered(&h), "the rule path has no hint to offer");
    for _ in 0..3 {
        let _ = h.lines();
        assert!(!hint_offered(&h));
    }
    let answer = crate::solver::solve_query(
        &crate::solver::Query {
            id: 0,
            variant: ALASKA,
            seed: 11,
            options: oxysol_core::GameOptions::DEFAULT,
            played: moves.to_vec(),
        },
        &|| false,
    );
    h.solver.borrow_mut().position_proof = Some(answer.proof);
    h.solver.borrow_mut().position_moves = Some(answer.moves);
    h.type_char('h');
    h.send(crate::input::Input::Tick);
    assert_eq!(status(&h), Some("board.status.best_move_hidden"));
    assert!(!board(&h).marks().hints.is_empty());
}
