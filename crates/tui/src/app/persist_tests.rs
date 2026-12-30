use super::*;
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::storage::{GameId, Outcome, SavedGame, Storage};
use crate::test_support::{Harness, TRUE_COLOR};
use crate::widgets::overlay::TextDialog;
use oxysol_core::{DrawCount, Move, Session, Variant};
use ratatui::crossterm::event::KeyCode;
use std::time::Duration;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);

fn started() -> Harness {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    h
}

fn saved_cursor(h: &Harness) -> Option<usize> {
    h.storage
        .borrow()
        .saved
        .latest()
        .map(|game| game.record.cursor)
}

fn is_alert(h: &Harness) -> bool {
    matches!(h.app.modal(), Some(Modal::Text(TextDialog::Alert { .. })))
}

#[test]
fn a_new_game_is_saved_at_once_and_after_every_move() {
    let mut h = started();
    assert_eq!(saved_cursor(&h), Some(0));
    h.type_char('s');
    assert_eq!(saved_cursor(&h), Some(1));
    h.type_char('u');
    assert_eq!(saved_cursor(&h), Some(0));
    let game = h.storage.borrow().saved.latest().cloned();
    assert!(game.is_some_and(|g| g.id == GameId(1) && g.record.seed == 42));
}

#[test]
fn leaving_the_board_saves_the_playing_time() {
    let mut h = started();
    h.advance(75);
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    let elapsed = h.storage.borrow().saved.latest().map(|g| g.elapsed_ms);
    assert_eq!(elapsed, Some(75_000));
}

#[test]
fn resume_from_the_menu_continues_the_same_game() {
    let mut h = started();
    h.type_char('s');
    h.advance(20);
    h.press(KeyCode::Esc);
    h.app.apply(Effect::Resume);
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(
        h.app
            .board()
            .session()
            .is_some_and(|s| s.record().cursor == 1)
    );
    assert_eq!(h.app.board().elapsed(h.now), Duration::from_secs(20));
}

#[test]
fn quitting_mid_game_keeps_the_save_and_the_history_row_open() {
    let mut h = started();
    h.type_char('s');
    h.advance(5);
    h.app.apply(Effect::Quit);
    assert!(h.app.should_quit());
    let storage = h.storage.borrow();
    assert_eq!(storage.saved.latest().map(|g| g.elapsed_ms), Some(5_000));
    assert_eq!(storage.history[0].finished, None);
}

#[test]
fn dealing_the_same_game_over_a_save_abandons_it_and_keeps_other_games() {
    let mut h = started();
    h.type_char('s');
    h.advance(12);
    h.app.apply(Effect::GiveUp(Box::new(Effect::Start {
        variant: KLONDIKE,
        seed: Some(3),
        undo_allowed: true,
    })));
    let storage = h.storage.borrow();
    assert_eq!(storage.history.len(), 2);
    assert_eq!(
        storage.history[0].finished,
        Some((Outcome::Abandoned, 12_000))
    );
    assert_eq!(storage.history[1].finished, None);
    assert!(
        storage
            .saved
            .latest()
            .is_some_and(|g| g.id == GameId(2) && g.record.seed == 3)
    );
}

#[test]
fn starting_another_game_leaves_the_first_waiting_deal_open() {
    let mut h = started();
    h.type_char('s');
    h.advance(12);
    let freecell = Variant::FreeCell(oxysol_core::FreeCellRules::Classic);
    h.app.apply(Effect::Start {
        variant: freecell,
        seed: Some(3),
        undo_allowed: true,
    });
    assert!(h.app.modal().is_none());
    let storage = h.storage.borrow();
    assert_eq!(storage.history.len(), 2);
    assert_eq!(storage.history[0].finished, None);
    assert_eq!(storage.history[1].finished, None);
    assert!(
        storage
            .saved
            .get(KLONDIKE)
            .is_some_and(|g| g.id == GameId(1) && g.elapsed_ms == 12_000 && g.record.cursor == 1)
    );
    assert!(
        storage
            .saved
            .get(freecell)
            .is_some_and(|g| g.id == GameId(2) && g.record.seed == 3)
    );
}

#[test]
fn an_abandoned_game_records_its_moves_with_undo_taking_a_move_back() {
    let mut h = started();
    h.type_char('s');
    h.type_char('s');
    h.type_char('s');
    h.type_char('u');
    h.app.apply(Effect::GiveUp(Box::new(Effect::Start {
        variant: KLONDIKE,
        seed: Some(3),
        undo_allowed: true,
    })));
    let storage = h.storage.borrow();
    assert_eq!(storage.history[0].moves, Some(2));
    assert!(storage.history[0].undo_allowed);
    assert!(storage.history[1].undo_allowed);
    assert_eq!(storage.history[1].moves, None);
}

#[test]
fn a_game_without_moves_is_abandoned_with_a_move_count_of_zero() {
    let mut h = started();
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(3),
        undo_allowed: true,
    });
    assert_eq!(h.storage.borrow().history[0].moves, Some(0));
}

#[test]
fn a_saved_game_from_an_earlier_run_is_abandoned_by_a_new_game() {
    let record = Session::new(KLONDIKE, 9).record();
    let storage = MemoryStorage {
        saved: crate::storage::memory::SavedDeals::with_game(SavedGame {
            id: GameId(1),
            record,
            elapsed_ms: 4_000,
            undo_allowed: true,
        }),
        history: vec![HistoryRow::open(1, KLONDIKE, 9)],
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(1),
        undo_allowed: true,
    });
    let stored = h.storage.borrow();
    assert_eq!(
        stored.history[0].finished,
        Some((Outcome::Abandoned, 4_000))
    );
    assert_eq!(stored.history.len(), 2);
}

#[test]
fn a_failing_write_alerts_once_and_the_game_continues() {
    let mut h = started();
    h.storage.borrow_mut().failing = true;
    h.type_char('s');
    assert!(is_alert(&h));
    assert!(
        h.app
            .board()
            .session()
            .is_some_and(|s| s.record().cursor == 1)
    );
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());
    h.type_char('u');
    h.type_char('s');
    assert!(h.app.modal().is_none());
    assert!(
        h.app
            .board()
            .session()
            .is_some_and(|s| s.record().cursor == 1)
    );
}

#[test]
fn a_write_that_recovers_and_fails_again_alerts_twice() {
    let mut h = started();
    h.storage.borrow_mut().failing = true;
    h.type_char('s');
    assert!(is_alert(&h), "{}", h.text());
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());
    h.storage.borrow_mut().failing = false;
    h.type_char('u');
    assert!(h.app.modal().is_none(), "{}", h.text());
    h.storage.borrow_mut().failing = true;
    h.type_char('s');
    assert!(is_alert(&h), "{}", h.text());
}

#[test]
fn a_persistently_failing_assist_write_alerts_once_while_saves_succeed() {
    let mut h = started();
    h.storage.borrow_mut().failing = true;
    h.type_char('s');
    assert!(is_alert(&h), "{}", h.text());
    h.press(KeyCode::Enter);
    h.storage.borrow_mut().failing = false;
    h.type_char('u');
    assert!(h.app.modal().is_none(), "{}", h.text());
    h.storage.borrow_mut().failing_assist = true;
    h.type_char('s');
    assert!(is_alert(&h), "{}", h.text());
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());
    h.type_char('u');
    assert!(h.app.modal().is_none(), "{}", h.text());
    h.type_char('s');
    assert!(h.app.modal().is_none(), "{}", h.text());
    h.type_char('u');
    assert!(h.app.modal().is_none(), "{}", h.text());
}

#[test]
fn a_failing_deal_record_alerts_once_and_nothing_else_is_written() {
    let mut h = Harness::new();
    h.storage.borrow_mut().failing = true;
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    assert!(is_alert(&h));
    assert!(!h.app.board().clock_running());
    h.press(KeyCode::Enter);
    h.type_char('s');
    assert!(h.app.modal().is_none());
    assert!(h.storage.borrow().saved.is_empty());
}

#[test]
fn an_unrestorable_save_is_removed_and_closed_in_the_history() {
    let mut record =
        Session::new(Variant::FreeCell(oxysol_core::FreeCellRules::Classic), 99).record();
    record.moves.push(Move::Stock);
    record.cursor = 1;
    let storage = MemoryStorage {
        saved: crate::storage::memory::SavedDeals::with_game(SavedGame {
            id: GameId(1),
            record,
            elapsed_ms: 8_000,
            undo_allowed: true,
        }),
        history: vec![HistoryRow::open(
            1,
            Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
            99,
        )],
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.app.apply(Effect::Resume);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(is_alert(&h));
    let stored = h.storage.borrow();
    assert!(stored.saved.is_empty());
    assert_eq!(
        stored.history[0].finished,
        Some((Outcome::Abandoned, 8_000))
    );
}

#[test]
fn abandoning_a_saved_game_for_a_new_one_logs_game_finished_at_info() {
    let variant = Variant::FreeCell(oxysol_core::FreeCellRules::Classic);
    let storage = MemoryStorage {
        saved: crate::storage::memory::SavedDeals::with_game(SavedGame {
            id: GameId(12),
            record: Session::new(variant, 5).record(),
            elapsed_ms: 4_000,
            undo_allowed: true,
        }),
        history: vec![HistoryRow::open(12, variant, 5)],
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);

    let recorded = crate::test_support::capture_logs(|| {
        h.app.apply(Effect::Start {
            variant,
            seed: Some(9),
            undo_allowed: true,
        });
    });

    let finished = recorded
        .iter()
        .find(|e| e.level == tracing::Level::INFO && e.message.contains("game finished"))
        .expect("game finished event");
    assert_eq!(finished.field("id"), Some("12"), "{finished:?}");
    assert_eq!(finished.field("outcome"), Some("Abandoned"), "{finished:?}");
}

#[test]
fn a_failed_write_of_the_settings_logs_the_error_itself() {
    let mut h = Harness::new();
    h.storage.borrow_mut().failing = true;
    let mut changed = h.app.settings().clone();
    changed.auto_finish = !changed.auto_finish;

    let events = crate::test_support::capture_logs(|| h.app.apply_settings(changed));

    let warning = events
        .iter()
        .find(|event| event.message.starts_with("settings could not be saved"))
        .expect("settings warning");
    assert_eq!(
        warning.error_chain,
        ["storage backend failed: injected failure"]
    );
}

#[test]
fn abandoning_a_saved_deal_of_the_same_game_resets_streak_and_keeps_other_games() {
    use oxysol_core::achievements::keys;

    let spider = Variant::Spider(oxysol_core::SuitCount::One);
    let mut spider_session = Session::new(spider, 55);
    assert_eq!(spider_session.apply(Move::Stock), Ok(()));
    let mut storage = MemoryStorage::new();
    let spider_id = storage
        .start_game(spider, 55, oxysol_core::GameOptions::DEFAULT, false)
        .expect("spider starts");
    storage
        .record_restart(spider_id)
        .expect("spider restart recorded");
    let spider_saved = SavedGame {
        id: spider_id,
        record: spider_session.record(),
        elapsed_ms: 33_000,
        undo_allowed: false,
    };
    storage.save_game(&spider_saved).expect("spider saves");
    storage.counters.set(keys::WIN_STREAK, 2);

    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(77),
        undo_allowed: true,
    });
    assert!(h.app.modal().is_none(), "different game asks nothing");
    h.app.dispatch_events();
    assert_eq!(h.storage.borrow().counters.get(keys::WIN_STREAK), 2);
    assert_eq!(
        h.storage.borrow().load_saved_game(spider).ok().flatten(),
        Some(spider_saved)
    );

    h.app.apply(Effect::Start {
        variant: spider,
        seed: Some(88),
        undo_allowed: true,
    });
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Text(TextDialog::Confirm { .. }))
    ));
    h.app.apply(Effect::GiveUp(Box::new(Effect::Start {
        variant: spider,
        seed: Some(88),
        undo_allowed: true,
    })));
    h.app.dispatch_events();
    assert_eq!(
        h.storage.borrow().counters.get(keys::WIN_STREAK),
        0,
        "abandoning the moved waiting deal resets streak as before"
    );
    assert_eq!(
        h.storage
            .borrow()
            .game_counters(spider_id)
            .expect("spider counters")
            .map(|c| c.restarts),
        Some(1)
    );
    assert!(h.storage.borrow().saved.get(KLONDIKE).is_some());
}

#[test]
fn two_games_stopped_a_win_in_a_third_then_the_first_started_without_a_restart() {
    use oxysol_core::achievements::keys;
    use oxysol_core::solver::{SolveBudget, Verdict, solve};

    let spider = Variant::Spider(oxysol_core::SuitCount::One);
    let klondike = KLONDIKE;
    let freecell = Variant::FreeCell(oxysol_core::FreeCellRules::Classic);
    let win_seed = 71;
    let Verdict::Winnable { moves } = solve(klondike, win_seed, SolveBudget::default_for(klondike))
    else {
        unreachable!("pinned Klondike seed is winnable");
    };

    let mut h = Harness::new();
    h.app.apply(Effect::Start {
        variant: spider,
        seed: Some(11),
        undo_allowed: true,
    });
    h.type_char('s');
    h.advance(20);
    h.press(KeyCode::Esc);

    h.app.apply(Effect::Start {
        variant: freecell,
        seed: Some(22),
        undo_allowed: true,
    });
    h.advance(15);
    h.press(KeyCode::Esc);

    let mut winning = Session::new(klondike, win_seed);
    for mv in &moves {
        if winning.forced_finish().is_some() {
            break;
        }
        assert_eq!(winning.apply(*mv), Ok(()));
    }
    assert!(winning.forced_finish().is_some());
    let third_id = h
        .storage
        .borrow_mut()
        .start_game(klondike, win_seed, oxysol_core::GameOptions::DEFAULT, true)
        .expect("third game starts");
    let third_saved = SavedGame {
        id: third_id,
        record: winning.record(),
        elapsed_ms: 9_000,
        undo_allowed: true,
    };
    h.storage
        .borrow_mut()
        .save_game(&third_saved)
        .expect("third game saves");
    h.app.apply(Effect::Resume);
    let mut settings = h.app.settings().clone();
    settings.auto_finish = false;
    h.app.apply(Effect::Apply(settings));
    h.lines();
    h.type_char('f');
    h.app.dispatch_events();
    assert!(h.app.board().is_won());
    assert_eq!(h.storage.borrow().counters.get(keys::WINS), 1);

    h.press(KeyCode::Right);
    h.press(KeyCode::Right);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(h.text().contains("Resume: FreeCell"), "{}", h.text());

    h.app.apply(Effect::Goto(Screen::GameSelect));
    assert_eq!(h.app.screen(), Screen::GameSelect);
    h.app.apply(Effect::Start {
        variant: spider,
        seed: Some(99),
        undo_allowed: true,
    });
    assert!(
        matches!(h.app.modal(), Some(Modal::Text(TextDialog::Confirm { .. }))),
        "first game must still be known after winning the third game"
    );
    h.press(KeyCode::Esc);

    h.app.apply(Effect::Start {
        variant: spider,
        seed: None,
        undo_allowed: true,
    });
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(h.app.board().session().map(Session::variant), Some(spider));
    assert_eq!(h.app.board().session().map(Session::seed), Some(11));
    assert_eq!(h.app.board().session().map(Session::moves_made), Some(1));
    assert_eq!(h.app.board().elapsed(h.now), Duration::from_secs(20));
    assert!(h.storage.borrow().saved.get(freecell).is_some());
}

#[test]
fn finishing_one_game_leaves_another_waiting_deal_and_keeps_streak_and_counters() {
    use oxysol_core::achievements::keys;

    let spider = Variant::Spider(oxysol_core::SuitCount::One);
    let mut h = Harness::new();
    let spider_id = h
        .storage
        .borrow_mut()
        .start_game(spider, 55, oxysol_core::GameOptions::DEFAULT, true)
        .expect("spider starts");
    let spider_saved = SavedGame {
        id: spider_id,
        record: Session::new(spider, 55).record(),
        elapsed_ms: 11_000,
        undo_allowed: true,
    };

    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(77),
        undo_allowed: true,
    });
    h.app.dispatch_events();
    assert_eq!(h.storage.borrow().counters.get(keys::GAMES_STARTED), 1);

    h.storage
        .borrow_mut()
        .save_game(&spider_saved)
        .expect("another window saves spider");
    let klondike_id = h.app.board().game_id().expect("klondike id");
    h.app.save_board();
    h.storage
        .borrow_mut()
        .finish_game(klondike_id, Outcome::Won, 5_000, 52)
        .expect("win klondike");
    h.app.emit(crate::events::AppEvent::GameWon {
        variant: KLONDIKE,
        restarted: false,
        without_help: true,
    });
    h.app.dispatch_events();
    h.storage
        .borrow_mut()
        .clear_saved_game(KLONDIKE, klondike_id)
        .expect("clear only klondike");

    let storage = h.storage.borrow();
    assert_eq!(storage.counters.get(keys::WINS), 1);
    assert_eq!(storage.counters.get(keys::WIN_STREAK), 1);
    assert_eq!(storage.counters.get(keys::BEST_WIN_STREAK), 1);
    assert_eq!(
        storage.load_game().expect("spider surfaces as latest"),
        Some(spider_saved)
    );
}

#[test]
fn winning_an_older_deal_keeps_a_newer_deal_of_the_same_game_without_alerting() {
    use oxysol_core::solver::{SolveBudget, Verdict, solve};

    let win_seed = 71;
    let Verdict::Winnable { moves } = solve(KLONDIKE, win_seed, SolveBudget::default_for(KLONDIKE))
    else {
        unreachable!("pinned Klondike seed is winnable");
    };
    let mut winning = Session::new(KLONDIKE, win_seed);
    for mv in &moves {
        if winning.forced_finish().is_some() {
            break;
        }
        assert_eq!(winning.apply(*mv), Ok(()));
    }
    assert!(winning.forced_finish().is_some());

    let mut storage = MemoryStorage::new();
    let deal_a_id = storage
        .start_game(KLONDIKE, win_seed, oxysol_core::GameOptions::DEFAULT, true)
        .expect("deal A starts");
    let deal_a = SavedGame {
        id: deal_a_id,
        record: winning.record(),
        elapsed_ms: 4_000,
        undo_allowed: true,
    };
    storage.save_game(&deal_a).expect("deal A saves");

    let mut h = Harness::with(storage, crate::test_support::TRUE_COLOR, 120, 40);
    let mut settings = h.app.settings().clone();
    settings.auto_finish = false;
    h.app.apply(Effect::Apply(settings));
    h.app.apply(Effect::Resume);
    h.lines();

    let deal_b_id = h
        .storage
        .borrow_mut()
        .start_game(KLONDIKE, 99, oxysol_core::GameOptions::DEFAULT, true)
        .expect("deal B starts");
    assert!(deal_b_id.0 > deal_a_id.0);
    let deal_b = SavedGame {
        id: deal_b_id,
        record: Session::new(KLONDIKE, 99).record(),
        elapsed_ms: 1_000,
        undo_allowed: true,
    };
    h.storage
        .borrow_mut()
        .save_game(&deal_b)
        .expect("deal B saves");

    h.type_char('u');
    assert_eq!(
        h.app.board().session().map(Session::moves_made),
        Some(winning.moves_made() - 1)
    );
    assert!(h.app.modal().is_none(), "no alert when saving older deal A");
    assert_eq!(
        h.storage.borrow().saved.get(KLONDIKE),
        Some(&deal_b),
        "deal B keeps the slot after A saves on undo"
    );

    h.type_char('r');
    assert_eq!(
        h.app.board().session().map(Session::moves_made),
        Some(winning.moves_made())
    );
    assert!(h.app.modal().is_none(), "no alert when saving older deal A");
    assert_eq!(
        h.storage.borrow().saved.get(KLONDIKE),
        Some(&deal_b),
        "deal B keeps the slot after A saves on redo"
    );

    h.lines();
    h.type_char('f');
    h.app.dispatch_events();
    assert!(h.app.board().is_won(), "{}", h.text());
    assert_eq!(
        h.storage.borrow().saved.get(KLONDIKE),
        Some(&deal_b),
        "deal B keeps the slot after A is won"
    );
    let history = h.storage.borrow().history.clone();
    assert_eq!(history[0].id, deal_a_id);
    assert_eq!(history[0].finished.map(|(o, _)| o), Some(Outcome::Won));
}

#[test]
fn winning_restarting_playing_and_winning_again_clears_the_waiting_deal() {
    use oxysol_core::solver::{SolveBudget, Verdict, solve};

    let win_seed = 71;
    let Verdict::Winnable { moves } = solve(KLONDIKE, win_seed, SolveBudget::default_for(KLONDIKE))
    else {
        unreachable!("pinned Klondike seed is winnable");
    };

    let mut h = Harness::new();
    let mut settings = h.app.settings().clone();
    settings.auto_finish = false;
    h.app.apply(Effect::Apply(settings));
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(win_seed),
        undo_allowed: true,
    });
    let game_id = h.app.board().game_id().expect("game id recorded");
    for mv in &moves {
        assert_eq!(h.app.screens.board.apply_test_move(*mv), Ok(()));
        h.app.sync_board();
    }
    h.app.dispatch_events();
    assert!(h.app.board().is_won());
    assert!(h.app.saves.saved_for(KLONDIKE).is_none());
    assert!(h.storage.borrow().saved.get(KLONDIKE).is_none());

    h.app.apply(Effect::Restart);
    assert!(!h.app.board().is_won());
    assert_eq!(h.app.board().game_id(), Some(game_id));

    for (index, mv) in moves.iter().enumerate() {
        assert_eq!(h.app.screens.board.apply_test_move(*mv), Ok(()));
        h.app.sync_board();
        if index == 0 {
            assert_eq!(
                h.storage.borrow().saved.get(KLONDIKE).map(|g| g.id),
                Some(game_id),
                "first move after restart saves the game again"
            );
        }
    }
    h.app.dispatch_events();
    assert!(h.app.board().is_won());
    assert!(
        h.app.saves.saved_for(KLONDIKE).is_none(),
        "winning again after restart must clear the in-memory waiting deal"
    );
    assert!(
        h.storage.borrow().saved.get(KLONDIKE).is_none(),
        "winning again after restart must clear the stored waiting deal"
    );
    let history = h.storage.borrow().history.clone();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].id, game_id);
    assert_eq!(history[0].finished.map(|(o, _)| o), Some(Outcome::Won));
}
