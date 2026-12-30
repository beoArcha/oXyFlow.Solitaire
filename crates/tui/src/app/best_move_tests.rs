//! Tests for P8-32 — Super hint ("Best move"), found by the solver.

use std::time::Duration;

use oxysol_core::{DrawCount, Move, Session, Variant};
use ratatui::crossterm::event::KeyCode;

use super::Modal;
use crate::effect::Effect;
use crate::i18n::{Locale, set_locale, t};
use crate::input::Input;
use crate::settings::{HintMode, Settings};
use crate::solver::{Answer, DealCheck, Lane, Proof, Query, solve_query};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};
use crate::widgets::overlay::{TextDialog, sections_for_opts};

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const BELLE_LUCIE: Variant = Variant::BelleLucie;
const SEED: u64 = 0;

fn game_with(settings: Settings, variant: Variant, seed: u64, size: (u16, u16)) -> Harness {
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, size.0, size.1);
    h.app.apply(Effect::Start {
        variant,
        seed: Some(seed),
        undo_allowed: true,
    });
    set_locale(Locale::EnUs);
    h.lines();
    h
}

fn settled_line(variant: Variant, seed: u64, played: &[Move]) -> Vec<Move> {
    let answer = solve_query(
        &Query {
            id: 0,
            variant,
            seed,
            options: oxysol_core::GameOptions::DEFAULT,
            played: played.to_vec(),
        },
        &|| false,
    );
    assert_eq!(answer.proof, Proof::Winnable, "seed {seed} should win");
    assert!(!answer.moves.is_empty());
    answer.moves
}

fn position_queries(h: &Harness) -> usize {
    h.solver
        .borrow()
        .submitted
        .iter()
        .filter(|query| query.lane() == Lane::Position)
        .count()
}

fn deal_queries(h: &Harness) -> usize {
    h.solver
        .borrow()
        .submitted
        .iter()
        .filter(|query| query.lane() == Lane::Deals)
        .count()
}

fn play_move(h: &mut Harness, mv: Move) {
    let before = h.app.board().session().unwrap().played().len();
    let result = h.app.board_mut().apply_test_move(mv);
    assert!(result.is_ok(), "move {mv:?} failed");
    assert_eq!(h.app.board().session().unwrap().played().len(), before + 1);
    h.send(Input::Tick);
}

#[test]
fn old_settings_file_reads_best_move_as_on() {
    let parsed: Settings = toml::from_str("locale = \"en-US\"\n").unwrap();
    assert!(parsed.best_move);
    let off = Settings {
        best_move: false,
        ..Settings::default()
    };
    let text = toml::to_string(&off).unwrap();
    let back: Settings = toml::from_str(&text).unwrap();
    assert!(!back.best_move);
}

#[test]
fn winnable_answer_marks_and_counts_as_hint_and_notes_hidden_cards() {
    let moves = settled_line(KLONDIKE, SEED, &[]);
    let mut h = game_with(Settings::default(), KLONDIKE, SEED, (130, 40));
    h.solver.borrow_mut().verdicts.insert(SEED, Proof::Winnable);
    h.solver.borrow_mut().deal_moves.insert(SEED, moves.clone());
    h.send(Input::Tick);

    let before_queries = deal_queries(&h);
    h.type_char('b');
    assert_eq!(deal_queries(&h), before_queries, "reuses deal answer");
    assert_eq!(h.app.board().shown_hint(), Some(moves[0]));
    assert_eq!(h.app.board().assist().hints, 1);
    assert!(!h.app.board().without_help());
    assert_eq!(
        h.app.board().status_key(),
        Some("board.status.best_move_hidden")
    );
    let text = h.text();
    assert!(text.contains("Looks at hidden cards."), "{text}");
}

#[test]
fn unwinnable_answer_opens_no_win_dialog_and_marks_no_card() {
    let mut h = game_with(Settings::default(), KLONDIKE, SEED, (130, 40));
    h.solver.borrow_mut().verdicts.insert(SEED, Proof::Winnable);
    h.send(Input::Tick);
    play_move(&mut h, Move::Stock);

    h.solver.borrow_mut().position_proof = Some(Proof::Unwinnable);
    h.type_char('b');
    h.send(Input::Tick);
    assert_eq!(h.app.board().shown_hint(), None);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Text(TextDialog::NoWin { .. }))
    ));
}

#[test]
fn unknown_answer_reports_not_found_and_offers_normal_hint() {
    let mut h = game_with(Settings::default(), KLONDIKE, SEED, (130, 40));
    h.solver.borrow_mut().verdicts.insert(SEED, Proof::Winnable);
    h.send(Input::Tick);
    play_move(&mut h, Move::Stock);

    let expected_rule = h.app.board().session().unwrap().rule_hint();
    h.solver.borrow_mut().position_proof = Some(Proof::Unknown);
    h.type_char('b');
    h.send(Input::Tick);
    assert_eq!(
        h.app.board().status_key(),
        Some("board.status.best_move_not_found")
    );
    assert_eq!(h.app.board().shown_hint(), expected_rule);
    assert_eq!(position_queries(&h), 1, "no second search for fallback");
}

#[test]
fn following_the_line_skips_searching_and_another_move_or_undo_drops_it() {
    let moves = settled_line(KLONDIKE, SEED, &[Move::Stock]);
    assert!(moves.len() >= 3);
    let mut h = game_with(Settings::default(), KLONDIKE, SEED, (130, 40));
    h.solver.borrow_mut().verdicts.insert(SEED, Proof::Winnable);
    h.send(Input::Tick);
    play_move(&mut h, Move::Stock);

    {
        let mut solver = h.solver.borrow_mut();
        solver.position_proof = Some(Proof::Winnable);
        solver.position_moves = Some(moves.clone());
    }
    h.type_char('b');
    h.send(Input::Tick);
    assert_eq!(h.app.board().shown_hint(), Some(moves[0]));
    let queries_after_first = position_queries(&h);
    assert_eq!(queries_after_first, 1);

    play_move(&mut h, moves[0]);
    h.type_char('b');
    assert_eq!(h.app.board().shown_hint(), Some(moves[1]));
    assert_eq!(position_queries(&h), queries_after_first, "still on line");

    h.type_char('u');
    h.send(Input::Tick);
    h.solver.borrow_mut().position_proof = Some(Proof::Unknown);
    h.type_char('b');
    h.send(Input::Tick);
    assert_eq!(
        h.app.board().status_key(),
        Some("board.status.best_move_not_found"),
        "undo dropped the cached line"
    );
    assert_eq!(position_queries(&h), queries_after_first + 1);

    let mut h2 = game_with(Settings::default(), KLONDIKE, SEED, (130, 40));
    h2.solver
        .borrow_mut()
        .verdicts
        .insert(SEED, Proof::Winnable);
    h2.solver
        .borrow_mut()
        .deal_moves
        .insert(SEED, moves.clone());
    h2.send(Input::Tick);
    play_move(&mut h2, Move::Stock);
    {
        let mut solver = h2.solver.borrow_mut();
        solver.position_proof = Some(Proof::Winnable);
        solver.position_moves = Some(moves.clone());
    }
    h2.type_char('b');
    h2.send(Input::Tick);
    let other = h2
        .app
        .board()
        .session()
        .unwrap()
        .legal_moves()
        .iter()
        .copied()
        .find(|mv| *mv != moves[0])
        .expect("alternate move exists");
    play_move(&mut h2, other);
    h2.solver.borrow_mut().position_proof = Some(Proof::Unknown);
    h2.type_char('b');
    h2.send(Input::Tick);
    assert_eq!(position_queries(&h2), 2, "deviation triggered a new search");
}

#[test]
fn new_game_drops_the_winning_line() {
    let moves = settled_line(KLONDIKE, SEED, &[]);
    let mut h = game_with(Settings::default(), KLONDIKE, SEED, (130, 40));
    h.solver.borrow_mut().verdicts.insert(SEED, Proof::Winnable);
    h.solver.borrow_mut().deal_moves.insert(SEED, moves.clone());
    h.send(Input::Tick);
    h.type_char('b');
    assert_eq!(h.app.board().shown_hint(), Some(moves[0]));

    h.solver.borrow_mut().held = true;
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(SEED),
        undo_allowed: true,
    });
    assert!(h.app.solver.best_line.is_none());
    assert!(h.app.solver.deal_moves.is_none());
    h.type_char('b');
    assert_eq!(h.app.board().shown_hint(), None);
    assert!(h.app.solver.best_move_wanted);
}

#[test]
fn winnable_check_answer_is_reused_by_best_move_without_a_new_search() {
    let mut h = game_with(Settings::default(), KLONDIKE, SEED, (130, 40));
    h.solver.borrow_mut().verdicts.insert(SEED, Proof::Winnable);
    h.send(Input::Tick);
    play_move(&mut h, Move::Stock);
    let moves = settled_line(KLONDIKE, SEED, &[Move::Stock]);
    {
        let mut solver = h.solver.borrow_mut();
        solver.position_proof = Some(Proof::Winnable);
        solver.position_moves = Some(moves.clone());
    }
    h.type_char('w');
    h.send(Input::Tick);
    assert_eq!(position_queries(&h), 1);

    h.type_char('b');
    h.send(Input::Tick);
    assert_eq!(position_queries(&h), 1, "reused winnable check answer");
    assert_eq!(h.app.board().shown_hint(), Some(moves[0]));
}

#[test]
fn a_move_while_thinking_cancels_the_search_and_ignores_late_answer() {
    let mut h = game_with(Settings::default(), KLONDIKE, SEED, (130, 40));
    h.solver.borrow_mut().verdicts.insert(SEED, Proof::Winnable);
    h.send(Input::Tick);
    play_move(&mut h, Move::Stock);
    let moves = settled_line(KLONDIKE, SEED, &[Move::Stock]);
    h.solver.borrow_mut().held = true;
    h.type_char('b');
    let query_id = h.solver.borrow().submitted.last().unwrap().id;
    assert_eq!(position_queries(&h), 1);

    play_move(&mut h, Move::Stock);
    assert!(h.solver.borrow().cancelled.contains(&Lane::Position));
    h.solver.borrow_mut().deliver(Answer {
        id: query_id,
        proof: Proof::Winnable,
        moves,
        level: None,
        nodes: 10,
        stopped: false,
    });
    h.send(Input::Tick);
    assert_eq!(h.app.board().shown_hint(), None);
    assert_eq!(h.app.board().assist().hints, 0);
}

#[test]
fn stop_key_cancels_best_move_search_and_shows_animation_and_time() {
    let mut h = game_with(Settings::default(), KLONDIKE, SEED, (100, 30));
    h.solver.borrow_mut().verdicts.insert(SEED, Proof::Winnable);
    h.send(Input::Tick);
    play_move(&mut h, Move::Stock);
    h.solver.borrow_mut().held = true;

    h.type_char('b');
    assert!(
        h.text().contains("Finding best move") || h.text().contains("checking..."),
        "{}",
        h.text()
    );
    h.now += Duration::from_millis(1200);
    h.send(Input::Tick);
    assert!(h.text().contains("1 s, t to stop"), "{}", h.text());

    h.type_char('t');
    assert!(h.solver.borrow().cancelled.contains(&Lane::Position));
    assert_eq!(h.app.board().here(), DealCheck::Unchecked);
    assert_eq!(h.app.board().shown_hint(), None);

    let mut crowded = Harness::with(MemoryStorage::default(), TRUE_COLOR, 100, 30);
    crowded.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(SEED),
        undo_allowed: false,
    });
    crowded.lines();
    crowded
        .solver
        .borrow_mut()
        .verdicts
        .insert(SEED, Proof::Winnable);
    crowded.send(Input::Tick);
    play_move(&mut crowded, Move::Stock);
    crowded.solver.borrow_mut().held = true;
    crowded.type_char('b');
    assert!(
        crowded.text().contains("Finding best move"),
        "{}",
        crowded.text()
    );
}

#[test]
fn switch_off_refuses_with_setting_name_hides_surfaces_and_starts_no_search() {
    let settings = Settings {
        best_move: false,
        ..Settings::default()
    };
    let mut h = game_with(settings, KLONDIKE, SEED, (130, 40));
    let before = h.solver.borrow().submitted.len();

    h.type_char('b');
    assert_eq!(h.solver.borrow().submitted.len(), before);
    assert_eq!(
        h.app.board().status_key(),
        Some("board.status.best_move_off")
    );
    assert!(
        t("board.status.best_move_off").contains("Best move"),
        "refusal names the setting"
    );

    let board_text = h.text();
    assert!(!board_text.contains("b: best move"), "{board_text}");
    assert!(!board_text.contains("b  best move"), "{board_text}");

    let help_sections = sections_for_opts(
        crate::action::Screen::Board,
        crate::settings::WasteKey::Automatic,
        false,
    );
    assert!(
        !help_sections
            .iter()
            .flat_map(|s| &s.rows)
            .any(|row| row.text.contains("Best move")),
        "help Keys tab hides Best move when off"
    );

    h.type_char('o');
    let quick_text = h.text();
    assert!(!quick_text.contains("b: Best move"), "{quick_text}");
    assert!(
        quick_text.contains("Best move"),
        "the Best move switch row remains in Quick options"
    );
    h.type_char('b');
    assert_eq!(h.solver.borrow().submitted.len(), before);
    h.press(KeyCode::Esc);
}

#[test]
fn variant_without_solver_refuses_best_move_and_keeps_normal_hint() {
    let mut h = game_with(Settings::default(), BELLE_LUCIE, SEED, (130, 40));
    h.type_char('b');
    assert_eq!(
        h.app.board().status_key(),
        Some("board.status.best_move_unavailable")
    );
    assert_eq!(position_queries(&h), 0);

    h.type_char('h');
    assert!(h.app.board().shown_hint().is_some());
}

#[test]
fn full_knowledge_hint_uses_the_shared_best_move_solver_path() {
    let settings = Settings {
        hint_mode: HintMode::Full,
        best_move: false,
        ..Settings::default()
    };
    let mut h = game_with(settings, KLONDIKE, SEED, (130, 40));
    h.solver.borrow_mut().verdicts.insert(SEED, Proof::Winnable);
    h.send(Input::Tick);
    play_move(&mut h, Move::Stock);
    let moves = settled_line(KLONDIKE, SEED, &[Move::Stock]);
    {
        let mut solver = h.solver.borrow_mut();
        solver.position_proof = Some(Proof::Winnable);
        solver.position_moves = Some(moves.clone());
    }
    h.type_char('h');
    h.send(Input::Tick);
    assert_eq!(position_queries(&h), 1);
    assert_eq!(h.app.board().shown_hint(), Some(moves[0]));
}

#[test]
fn best_move_action_is_present_in_surfaces_when_on_and_absent_when_off() {
    let mut on = game_with(Settings::default(), KLONDIKE, SEED, (200, 60));
    let on_text = on.text();
    assert!(on_text.contains("b: best move"), "{on_text}");
    assert!(on_text.contains("h/b"), "{on_text}");
    let mut off = game_with(
        Settings {
            best_move: false,
            ..Settings::default()
        },
        KLONDIKE,
        SEED,
        (200, 60),
    );
    let off_text = off.text();
    assert!(!off_text.contains("b: best move"), "{off_text}");
    assert!(!off_text.contains("h/b"), "{off_text}");
}

#[test]
#[ignore = "full 50-seed sweep across all modeled variants; run explicitly"]
fn following_only_best_moves_wins_every_proven_winnable_deal_of_seeds_0_to_49() {
    let mut proven = 0usize;
    for variant in Variant::ALL
        .into_iter()
        .filter(|variant| oxysol_core::solver::has_model(*variant))
    {
        for seed in 0..50u64 {
            let answer = solve_query(&Query::deal(0, variant, seed), &|| false);
            if answer.proof != Proof::Winnable {
                continue;
            }
            proven += 1;
            let mut session = Session::new(variant, seed);
            for mv in answer.moves {
                assert!(
                    session.apply(mv).is_ok(),
                    "{variant:?} seed {seed}: illegal move {mv:?}"
                );
            }
            assert!(
                session.game().is_won(),
                "{variant:?} seed {seed}: line did not win"
            );
        }
    }
    assert!(proven > 0);
}

#[test]
fn following_best_moves_through_app_wins_a_proven_deal() {
    let variant = Variant::Golf;
    let seed = (0..20u64)
        .find(|&s| solve_query(&Query::deal(0, variant, s), &|| false).proof == Proof::Winnable)
        .expect("a winnable Golf deal");
    let expected = settled_line(variant, seed, &[]);
    let mut h = game_with(Settings::default(), variant, seed, (130, 40));
    h.solver.borrow_mut().verdicts.insert(seed, Proof::Winnable);
    h.solver
        .borrow_mut()
        .deal_moves
        .insert(seed, expected.clone());
    h.send(Input::Tick);
    for (step, &wanted) in expected.iter().enumerate() {
        h.type_char('b');
        let mv = h.app.board().shown_hint().expect("best move marked");
        assert_eq!(mv, wanted, "step {step}");
        play_move(&mut h, mv);
    }
    assert!(h.app.board().is_won());
}
