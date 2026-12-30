use std::time::Duration;

use oxysol_core::curated::Difficulty;
use oxysol_core::{DrawCount, Move, Session, Variant};
use ratatui::crossterm::event::KeyCode;

use super::*;
use crate::effect::Effect;
use crate::input::Input;
use crate::screens::board::Question;
use crate::settings::Settings;
use crate::solver::{Answer, DealCheck, Proof, Win};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};
use crate::widgets::overlay::{SearchProgress, TextDialog};

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);

fn harness_with(winnable_only: bool, width: u16, height: u16) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            winnable_only,
            ..Settings::default()
        }),
        ..MemoryStorage::default()
    };
    Harness::with(storage, TRUE_COLOR, width, height)
}

fn tick(h: &mut Harness) {
    h.send(Input::Tick);
}

fn advance_ms(h: &mut Harness, millis: u64) {
    h.now += Duration::from_millis(millis);
    h.send(Input::Tick);
}

fn search_modal(h: &Harness) -> Option<SearchProgress> {
    let Some(Modal::Text(TextDialog::Search(progress))) = h.app.modal() else {
        return None;
    };
    Some(*progress)
}

fn seed_of_board(h: &Harness) -> Option<u64> {
    h.app.board().session().map(Session::seed)
}

fn proofs(h: &Harness) -> Vec<Option<Proof>> {
    h.storage
        .borrow()
        .history
        .iter()
        .map(|row| row.proof)
        .collect()
}

#[test]
fn the_search_stops_at_the_nth_seed_and_deals_it_marked_winnable() {
    let mut h = harness_with(true, 120, 40);
    h.solver.borrow_mut().accept_nth = Some(3);
    h.start_first_game();
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(h.app.modal().is_none());
    assert_eq!(seed_of_board(&h), Some(44));
    assert_eq!(h.app.board().deal(), DealCheck::Known(Proof::Winnable));
    assert!(h.text().contains("This deal: √ winnable"));
    assert_eq!(proofs(&h), vec![Some(Proof::Winnable)]);
    assert_eq!(h.storage.borrow().history[0].seed, 44);
    assert_eq!(h.solver.borrow().pending(), 0);
}

#[test]
fn the_search_shows_progress_and_a_cancelled_search_deals_nothing() {
    let mut h = harness_with(true, 120, 40);
    h.solver.borrow_mut().held = true;
    h.start_first_game();
    assert!(search_modal(&h).is_none());
    h.advance(1);
    assert_eq!(search_modal(&h).map(|p| (p.tried, p.cap)), Some((0, 40)));
    assert!(h.text().contains("Seeds tried: 0 of 40"));
    h.solver.borrow_mut().release(5);
    tick(&mut h);
    assert_eq!(search_modal(&h).map(|p| p.tried), Some(5));
    assert!(h.text().contains("Seeds tried: 5 of 40"));
    assert!(h.text().contains("Esc cancels"));
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    assert_eq!(h.app.screen(), Screen::GameSelect);
    assert_eq!(h.solver.borrow().pending(), 0);
    h.solver.borrow_mut().release(100);
    tick(&mut h);
    assert!(h.app.modal().is_none());
    assert_eq!(h.app.screen(), Screen::GameSelect);
    assert!(h.storage.borrow().history.is_empty());
}

#[test]
fn a_click_on_the_cancel_button_cancels_too() {
    let mut h = harness_with(true, 120, 40);
    h.solver.borrow_mut().held = true;
    h.start_first_game();
    h.advance(1);
    let (column, row) = h.find("Cancel").unwrap_or_default();
    h.click(column + 1, row);
    assert!(h.app.modal().is_none());
    assert!(h.storage.borrow().history.is_empty());
}

#[test]
fn cancelling_a_search_started_over_a_running_game_keeps_that_game() {
    let mut h = harness_with(false, 120, 40);
    h.start_first_game();
    assert_eq!(seed_of_board(&h), Some(42));
    h.solver.borrow_mut().held = true;
    let settings = Settings {
        winnable_only: true,
        ..h.app.settings().clone()
    };
    h.app.apply(Effect::Apply(settings));
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: None,
        undo_allowed: true,
    });
    h.advance(1);
    assert!(search_modal(&h).is_some());
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(seed_of_board(&h), Some(42));
    assert_eq!(h.storage.borrow().history.len(), 1);
}

#[test]
fn the_search_is_capped_and_offers_the_best_candidate_as_unknown() {
    let mut h = harness_with(true, 120, 40);
    h.start_first_game();
    assert_eq!(h.solver.borrow().submitted.len(), 40);
    let progress = search_modal(&h);
    assert_eq!(progress.map(|p| (p.tried, p.capped)), Some((40, true)));
    let text = h.text();
    assert!(
        text.contains("No winnable deal was found in 40 seeds"),
        "{text}"
    );
    for button in ["Play as unknown", "Keep searching", "Cancel"] {
        assert!(text.contains(button), "{button}");
    }
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());
    assert_eq!(seed_of_board(&h), Some(42));
    assert_eq!(h.app.board().deal(), DealCheck::Known(Proof::Unknown));
    assert!(h.text().contains("This deal: ? unknown"));
    assert_eq!(h.solver.borrow().submitted.len(), 40);
}

#[test]
fn keeping_on_searching_tries_another_batch_and_finds_a_later_seed() {
    let mut h = harness_with(true, 120, 40);
    h.solver.borrow_mut().accept_nth = Some(45);
    h.start_first_game();
    assert!(search_modal(&h).is_some_and(|p| p.capped));
    h.press(KeyCode::Tab);
    h.press(KeyCode::Enter);
    h.advance(1);
    assert_eq!(h.solver.borrow().submitted.len(), 80);
    assert!(h.app.modal().is_none());
    assert_eq!(seed_of_board(&h), Some(86));
    assert_eq!(h.app.board().deal(), DealCheck::Known(Proof::Winnable));
}

#[test]
fn without_an_undecided_seed_the_dialog_offers_no_unknown_game() {
    let mut h = harness_with(true, 120, 40);
    for seed in 42..82 {
        h.solver
            .borrow_mut()
            .verdicts
            .insert(seed, Proof::Unwinnable);
    }
    h.start_first_game();
    assert!(search_modal(&h).is_some_and(|p| p.capped && !p.can_play_unproven));
    let text = h.text();
    assert!(!text.contains("Play as unknown"));
    assert!(text.contains("Keep searching"));
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    assert!(h.storage.borrow().history.is_empty());
}

#[test]
fn a_new_game_from_the_board_searches_too_and_keeps_the_undo_mode() {
    let mut h = harness_with(true, 120, 40);
    h.solver.borrow_mut().accept_nth = Some(1);
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: None,
        undo_allowed: false,
    });
    tick(&mut h);
    assert_eq!(seed_of_board(&h), Some(42));
    assert!(!h.app.board().undo_allowed());
}

#[test]
fn the_marker_is_in_the_header_on_a_compact_screen_and_in_the_game_box_on_a_wide_one() {
    for (width, height) in [(100, 30), (130, 40), (200, 60)] {
        let mut h = harness_with(true, width, height);
        h.solver.borrow_mut().accept_nth = Some(1);
        h.start_first_game();
        let text = h.text();
        assert_eq!(
            text.matches("This deal: √ winnable").count(),
            1,
            "{width}x{height}"
        );
    }
}

#[test]
fn the_search_dialog_and_the_marker_are_translated() {
    let polish = || {
        let storage = MemoryStorage {
            settings: Some(Settings {
                locale: crate::i18n::Locale::PlPl,
                winnable_only: true,
                ..Settings::default()
            }),
            ..MemoryStorage::default()
        };
        Harness::with(storage, TRUE_COLOR, 120, 40)
    };
    let mut capped = polish();
    capped.start_first_game();
    let text = capped.text();
    assert!(
        text.contains("Nie znaleziono rozdania do wygrania w 40 ziarnach"),
        "{text}"
    );
    assert!(text.contains("Zagraj jako nieznane"), "{text}");
    let mut found = polish();
    found.solver.borrow_mut().accept_nth = Some(1);
    found.start_first_game();
    assert!(found.text().contains("Rozdanie: √ do wygrania"));
}

#[test]
fn a_quick_search_never_opens_its_dialog() {
    let mut h = harness_with(true, 120, 40);
    h.solver.borrow_mut().accept_nth = Some(1);
    h.start_first_game();
    assert!(search_modal(&h).is_none());
    assert_eq!(seed_of_board(&h), Some(42));
    assert_eq!(h.app.board().deal(), DealCheck::Known(Proof::Winnable));
    advance_ms(&mut h, 2000);
    assert!(search_modal(&h).is_none());
}

#[test]
fn a_found_deal_brings_its_win_to_the_board() {
    let mut h = harness_with(true, 120, 40);
    {
        let mut solver = h.solver.borrow_mut();
        solver.verdicts.insert(42, Proof::Winnable);
        solver.deal_moves.insert(42, vec![Move::Stock; 148]);
        solver.deal_level = Some(Difficulty::Hard);
    }
    h.start_first_game();
    assert_eq!(seed_of_board(&h), Some(42));
    let win = Win {
        level: Some(Difficulty::Hard),
        length: 148,
    };
    assert_eq!(h.app.board().win(Question::Deal), Some(win));
}

#[test]
fn the_progress_dialog_opens_after_half_a_second() {
    let mut h = harness_with(true, 120, 40);
    h.solver.borrow_mut().held = true;
    h.start_first_game();
    advance_ms(&mut h, 400);
    assert!(search_modal(&h).is_none());
    advance_ms(&mut h, 99);
    assert!(search_modal(&h).is_none());
    advance_ms(&mut h, 1);
    assert!(search_modal(&h).is_some());
}

#[test]
fn a_deal_found_just_after_the_dialog_opened_keeps_it_readable() {
    let mut h = harness_with(true, 120, 40);
    h.solver.borrow_mut().held = true;
    h.solver.borrow_mut().verdicts.insert(42, Proof::Winnable);
    h.start_first_game();
    advance_ms(&mut h, 500);
    assert!(search_modal(&h).is_some());
    h.solver.borrow_mut().release(1);
    tick(&mut h);
    assert!(search_modal(&h).is_some());
    assert_eq!(seed_of_board(&h), None);
    advance_ms(&mut h, 999);
    assert!(search_modal(&h).is_some());
    advance_ms(&mut h, 1);
    assert!(search_modal(&h).is_none());
    assert_eq!(seed_of_board(&h), Some(42));
}

#[test]
fn esc_cancels_a_search_before_its_dialog_opens() {
    let mut h = harness_with(true, 120, 40);
    h.solver.borrow_mut().held = true;
    h.start_first_game();
    assert_eq!(h.app.screen(), Screen::GameSelect);
    assert!(h.app.solver.search.is_some());
    assert!(h.app.modal().is_none());
    h.press(KeyCode::Esc);
    assert!(h.app.solver.search.is_none());
    assert!(h.app.modal().is_none());
    assert_eq!(h.app.screen(), Screen::GameSelect);
    assert_eq!(h.solver.borrow().pending(), 0);
    advance_ms(&mut h, 1000);
    assert!(h.app.modal().is_none());
    assert!(h.storage.borrow().history.is_empty());
}

#[test]
fn a_key_or_click_between_the_start_and_the_dialog_does_not_reach_the_game() {
    let mut h = harness_with(false, 120, 40);
    h.start_first_game();
    let before = h
        .app
        .board()
        .session()
        .map(|session| (session.seed(), session.moves_made()));
    h.solver.borrow_mut().held = true;
    let settings = Settings {
        winnable_only: true,
        ..h.app.settings().clone()
    };
    h.app.apply(Effect::Apply(settings));
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: None,
        undo_allowed: true,
    });
    assert!(h.app.modal().is_none());
    h.press(KeyCode::Enter);
    h.press(KeyCode::Down);
    h.press(KeyCode::Right);
    h.type_char('u');
    h.click(10, 10);
    assert!(h.app.modal().is_none());
    assert!(!h.app.board().carrying());
    assert_eq!(
        h.app
            .board()
            .session()
            .map(|session| (session.seed(), session.moves_made())),
        before
    );
    h.press(KeyCode::Esc);
    assert!(h.app.solver.search.is_none());
    assert_eq!(
        h.app
            .board()
            .session()
            .map(|session| (session.seed(), session.moves_made())),
        before
    );
}

#[test]
fn chosen_origin_obeys_its_check_decision_without_rechecking() {
    use crate::app::deals::Origin;
    use oxysol_core::GameOptions;

    let mut h = Harness::new();
    h.app.begin_game(
        KLONDIKE,
        7,
        GameOptions::DEFAULT,
        true,
        Origin::Chosen { check: false },
    );
    assert_eq!(h.solver.borrow().submitted.len(), 0);
    assert_eq!(h.app.board().deal(), DealCheck::Unchecked);

    h.app.begin_game(
        KLONDIKE,
        8,
        GameOptions::DEFAULT,
        true,
        Origin::Chosen { check: true },
    );
    assert_eq!(h.solver.borrow().submitted.len(), 1);
    assert_eq!(h.app.board().deal(), DealCheck::Checking);
}

#[test]
fn stub_solver_receives_game_options_on_queries() {
    use crate::app::deals::Origin;
    use crate::effect::CheckTarget;
    use crate::storage::GameId;
    use oxysol_core::{GameOptions, StockPasses};

    let mut h = harness_with(true, 120, 40);
    let klondike_opts = GameOptions {
        klondike_passes: StockPasses::Three,
        klondike_any_empty: true,
        ..GameOptions::DEFAULT
    };
    let mixed_opts = GameOptions {
        golf_wrap: true,
        ..klondike_opts
    };

    h.solver.borrow_mut().accept_nth = Some(1);
    h.app.begin_search(KLONDIKE, mixed_opts, true);
    assert_eq!(h.solver.borrow().submitted.len(), 40);
    assert!(
        h.solver
            .borrow()
            .submitted
            .iter()
            .all(|query| query.options == klondike_opts)
    );
    tick(&mut h);
    assert_eq!(
        h.app.board().session().map(Session::options),
        Some(klondike_opts)
    );

    h.solver.borrow_mut().submitted.clear();
    h.app.start_check(KLONDIKE, 9, klondike_opts);
    assert_eq!(
        h.solver
            .borrow()
            .submitted
            .last()
            .map(|query| query.options),
        Some(klondike_opts)
    );

    h.solver.borrow_mut().submitted.clear();
    h.app.start_stats_check(vec![CheckTarget {
        game: GameId(1),
        variant: KLONDIKE,
        seed: 11,
        options: klondike_opts,
    }]);
    assert_eq!(
        h.solver
            .borrow()
            .submitted
            .last()
            .map(|query| query.options),
        Some(klondike_opts)
    );

    h.solver.borrow_mut().submitted.clear();
    h.app
        .begin_game(KLONDIKE, 12, klondike_opts, true, Origin::Fresh);
    h.type_char('s');
    assert_eq!(h.app.board().session().map(Session::moves_made), Some(1));
    h.app.ask_winnable();
    assert_eq!(h.solver.borrow().submitted.len(), 2);
    assert!(
        h.solver
            .borrow()
            .submitted
            .iter()
            .all(|query| query.options == klondike_opts)
    );
}

#[test]
fn a_stopped_answer_is_ignored_by_search_and_deal_check() {
    let mut h = harness_with(true, 120, 40);
    h.solver.borrow_mut().held = true;
    h.start_first_game();
    let search_id = h.solver.borrow().submitted[0].id;
    h.solver.borrow_mut().deliver(Answer {
        stopped: true,
        ..Answer::unknown(search_id)
    });
    h.advance(1);
    assert_eq!(search_modal(&h).map(|p| p.tried), Some(0));
    assert!(h.storage.borrow().history.is_empty());

    h.press(KeyCode::Esc);
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(7),
        undo_allowed: true,
    });
    let check_id = h
        .solver
        .borrow()
        .submitted
        .last()
        .map(|q| q.id)
        .unwrap_or(0);
    h.solver.borrow_mut().deliver(Answer {
        stopped: true,
        ..Answer::unknown(check_id)
    });
    tick(&mut h);
    assert_eq!(h.app.board().deal(), DealCheck::Checking);
    assert_eq!(proofs(&h), vec![None]);
}

#[test]
fn winnable_search_logs_summary_on_cancel() {
    let mut h = harness_with(true, 120, 40);
    h.solver.borrow_mut().held = true;
    h.start_first_game();
    h.advance(1);

    let recorded = crate::test_support::capture_logs(|| h.press(KeyCode::Esc));

    let summary = recorded
        .iter()
        .find(|e| e.level == tracing::Level::INFO && e.message.contains("winnable search finished"))
        .expect("winnable search summary");
    assert_eq!(summary.field("outcome"), Some("cancelled"), "{summary:?}");
    assert!(summary.field("tried").is_some(), "{summary:?}");
    assert!(summary.field("elapsed_ms").is_some(), "{summary:?}");
}
