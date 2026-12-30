//! The command line start: the game, the seed and the language handed to `App::new`, and the
//! settings save that must not keep the run-only language.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use oxysol_core::{DrawCount, GameOptions, Move, Session, StockPasses, Variant};
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;

use super::*;
use crate::effect::Effect;
use crate::events::{AppEvent, Observer, Outbox};
use crate::i18n::{self, Locale};
use crate::input::Input;
use crate::settings::Settings;
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::storage::{GameId, Outcome, SavedGame};
use crate::test_support::Harness;
use crate::theme::ThemeId;
use crate::widgets::overlay::TextDialog;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const FREECELL: Variant = Variant::FreeCell(oxysol_core::FreeCellRules::Classic);

struct CaptureEvents(Rc<RefCell<Vec<AppEvent>>>);

impl Observer for CaptureEvents {
    fn on_event(&mut self, event: &AppEvent, _out: &mut Outbox) {
        self.0.borrow_mut().push(*event);
    }
}

fn saved_with_move() -> MemoryStorage {
    let mut session = Session::new(KLONDIKE, 9);
    assert_eq!(session.apply(Move::Stock), Ok(()));
    MemoryStorage {
        saved: crate::storage::memory::SavedDeals::with_game(SavedGame {
            id: GameId(1),
            record: session.record(),
            elapsed_ms: 4_000,
            undo_allowed: true,
        }),
        history: vec![HistoryRow::open(1, KLONDIKE, 9)],
        ..MemoryStorage::new()
    }
}

fn asks_before_giving_up(modal: Option<&Modal>) -> bool {
    matches!(
        modal,
        Some(Modal::Text(TextDialog::Confirm { prompt, .. }))
            if *prompt == "menu.confirm.start_over_saved"
    )
}

#[test]
fn the_start_game_is_dealt_with_the_seed_and_takes_the_session_to_the_board() {
    let mut h = Harness::starting_with(MemoryStorage::new(), Some(KLONDIKE), Some(5), None);
    assert_eq!(h.app.screen(), Screen::Board);
    let session = h.app.board().session();
    assert_eq!(session.map(Session::variant), Some(KLONDIKE));
    assert_eq!(session.map(Session::seed), Some(5));
    assert_eq!(h.storage.borrow().history.len(), 1);
    assert_eq!(h.storage.borrow().history[0].seed, 5);
    assert_eq!(h.storage.borrow().history[0].variant, KLONDIKE);
    let text = h.text();
    assert!(text.contains("seed 5"), "{text}");
    assert!(text.contains("Moves: 0"), "{text}");
}

#[test]
fn the_start_game_without_a_seed_takes_a_fresh_seed() {
    let mut h = Harness::starting_with(MemoryStorage::new(), Some(KLONDIKE), None, None);
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(h.app.board().session().map(Session::seed), Some(42));
    assert_eq!(h.storage.borrow().history[0].seed, 42);
    let text = h.text();
    assert!(text.contains("seed 42"), "{text}");
}

#[test]
fn the_start_game_uses_the_saved_options_and_undo_mode() {
    let storage = MemoryStorage {
        settings: Some(Settings {
            game_options: GameOptions {
                klondike_passes: StockPasses::One,
                ..GameOptions::DEFAULT
            },
            undo_allowed: false,
            ..Settings::default()
        }),
        ..MemoryStorage::new()
    };
    let h = Harness::starting_with(storage, Some(KLONDIKE), Some(5), None);
    let Some(session) = h.app.board().session() else {
        panic!("the board has the start game");
    };
    assert_eq!(session.options().klondike_passes, StockPasses::One);
    assert!(!h.app.board().undo_allowed());
    assert_eq!(
        h.storage.borrow().history[0].options.klondike_passes,
        StockPasses::One
    );
    assert!(!h.storage.borrow().history[0].undo_allowed);
}

#[test]
fn winnable_only_with_a_chosen_seed_deals_that_seed_without_a_search() {
    let storage = MemoryStorage {
        settings: Some(Settings {
            winnable_only: true,
            ..Settings::default()
        }),
        ..MemoryStorage::new()
    };
    let h = Harness::starting_with(storage, Some(KLONDIKE), Some(5), None);
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(h.app.board().session().map(Session::seed), Some(5));
    assert!(h.app.modal().is_none());
    assert_eq!(h.solver.borrow().submitted.len(), 1);
    assert_eq!(h.storage.borrow().history[0].seed, 5);
}

#[test]
fn starting_another_game_leaves_a_saved_game_waiting_and_sends_started_to_late_observers() {
    let old_record = Session::new(KLONDIKE, 9).record();
    let storage = MemoryStorage {
        saved: crate::storage::memory::SavedDeals::with_game(SavedGame {
            id: GameId(1),
            record: old_record,
            elapsed_ms: 4_000,
            undo_allowed: true,
        }),
        history: vec![HistoryRow::open(1, KLONDIKE, 9)],
        ..MemoryStorage::new()
    };
    let mut h = Harness::starting_with(storage, Some(FREECELL), Some(3), None);
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(h.app.modal().is_none());
    assert_eq!(h.storage.borrow().history[0].finished, None);
    assert!(h.storage.borrow().saved.get(KLONDIKE).is_some());
    assert_eq!(h.storage.borrow().history.len(), 2);
    assert_eq!(
        h.app.board().session().map(Session::variant),
        Some(FREECELL)
    );
    assert_eq!(h.app.board().session().map(Session::seed), Some(3));

    let events = Rc::new(RefCell::new(Vec::new()));
    h.app
        .register_observer(Box::new(CaptureEvents(Rc::clone(&events))));
    h.send(Input::Tick);
    let seen = events.borrow().clone();
    assert!(
        !seen
            .iter()
            .any(|event| matches!(event, AppEvent::GameAbandoned { .. })),
        "{seen:?}"
    );
    assert!(
        seen.contains(&AppEvent::GameStarted { variant: FREECELL }),
        "{seen:?}"
    );
}

#[test]
fn the_board_uses_the_first_resize_area() {
    let mut h = Harness::starting_with(MemoryStorage::new(), Some(KLONDIKE), Some(5), None);
    h.resize(100, 30);
    let text = h.text();
    assert!(!text.contains("Terminal too small"), "{text}");
    assert!(text.contains("Klondike, Draw 1"), "{text}");
    assert!(text.contains("seed 5"), "{text}");
    assert!(text.contains("Moves: 0"), "{text}");
}

#[test]
fn a_startup_alert_stands_over_the_new_board_and_pauses_its_clock() {
    let storage = MemoryStorage {
        settings_load_fails: true,
        ..MemoryStorage::new()
    };
    let mut h = Harness::starting_with(storage, Some(KLONDIKE), Some(5), None);
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(
        h.app.modal(),
        Some(&Modal::Text(TextDialog::Alert {
            message: "common.error.settings_load",
        }))
    );
    assert!(h.app.board().session().is_some());
    assert!(!h.app.board().clock_running());

    h.advance(10);
    assert!(!h.app.board().clock_running());
    assert_eq!(h.app.board().elapsed(h.now), Duration::ZERO);

    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());
    assert!(h.app.board().clock_running());
    h.advance(5);
    assert_eq!(h.app.board().elapsed(h.now), Duration::from_secs(5));
}

#[test]
fn a_winnable_search_at_the_start_shows_its_progress_and_cancels_to_the_menu() {
    let storage = MemoryStorage {
        settings: Some(Settings {
            winnable_only: true,
            ..Settings::default()
        }),
        ..MemoryStorage::new()
    };
    let mut h = Harness::starting_with(storage, Some(KLONDIKE), None, None);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert_eq!(h.solver.borrow().submitted.len(), 40);
    h.solver.borrow_mut().held = true;
    h.advance(1);
    let text = h.text();
    assert!(text.contains("Seeds tried: 0 of 40"), "{text}");
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(h.storage.borrow().history.is_empty());
    assert_eq!(h.solver.borrow().pending(), 0);
}

#[test]
fn a_later_game_picker_does_not_hold_the_command_line_seed() {
    let mut h = Harness::starting_with(MemoryStorage::new(), Some(KLONDIKE), Some(5), None);
    assert_eq!(h.app.board().session().map(Session::seed), Some(5));
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::GameSelect);
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    let seed = h.app.board().session().map(Session::seed);
    assert_ne!(seed, Some(5));
    assert_eq!(seed, Some(43));
    assert_eq!(
        h.storage.borrow().history.last().map(|row| row.seed),
        Some(43)
    );
}

#[test]
fn lang_shows_the_run_language_and_other_settings_do_not_save_it() {
    i18n::set_locale(Locale::EnUs);
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale: Locale::PlPl,
            ..Settings::default()
        }),
        ..MemoryStorage::new()
    };
    let mut h = Harness::starting_with(storage, None, None, Some(Locale::DeDe));
    assert_eq!(h.app.settings().locale, Locale::DeDe);
    assert_eq!(i18n::locale(), Locale::DeDe);
    h.app.apply(Effect::Goto(Screen::Settings));
    let text = h.text();
    assert!(
        text.contains(Locale::DeDe.own_name()),
        "the Language row shows the run language: {text}"
    );

    let other = Settings {
        theme: ThemeId::Light,
        ..h.app.settings().clone()
    };
    h.app.apply(Effect::Apply(other));
    let saved = h.storage.borrow().settings.clone();
    assert!(
        saved
            .as_ref()
            .is_some_and(|settings| settings.locale == Locale::PlPl)
    );
    assert!(
        saved
            .as_ref()
            .is_some_and(|settings| settings.theme == ThemeId::Light)
    );
    assert_eq!(h.app.settings().locale, Locale::DeDe);
    assert_eq!(i18n::locale(), Locale::DeDe);

    let chosen = Settings {
        locale: Locale::FrFr,
        ..h.app.settings().clone()
    };
    h.app.apply(Effect::Apply(chosen));
    assert!(
        h.storage
            .borrow()
            .settings
            .as_ref()
            .is_some_and(|settings| settings.locale == Locale::FrFr)
    );
    assert_eq!(h.app.settings().locale, Locale::FrFr);
    assert_eq!(i18n::locale(), Locale::FrFr);

    let later = Settings {
        theme: ThemeId::HighContrast,
        ..h.app.settings().clone()
    };
    h.app.apply(Effect::Apply(later));
    assert!(
        h.storage
            .borrow()
            .settings
            .as_ref()
            .is_some_and(|settings| settings.locale == Locale::FrFr)
    );
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn a_failed_settings_load_does_not_save_the_run_language_over_the_default() {
    i18n::set_locale(Locale::EnUs);
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale: Locale::PlPl,
            ..Settings::default()
        }),
        settings_load_fails: true,
        ..MemoryStorage::new()
    };
    let mut h = Harness::starting_with(storage, None, None, Some(Locale::DeDe));
    assert_eq!(h.app.settings().locale, Locale::DeDe);
    let other = Settings {
        theme: ThemeId::Light,
        ..h.app.settings().clone()
    };
    h.app.apply(Effect::Apply(other));
    let saved = h.storage.borrow().settings.clone();
    assert!(
        saved.is_some_and(|settings| settings.locale == Locale::EnUs),
        "the failed load keeps the source default, never the run override"
    );
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn a_saved_game_with_a_move_asks_before_the_command_line_game_starts() {
    let mut h = Harness::starting_with(saved_with_move(), Some(KLONDIKE), Some(3), None);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(asks_before_giving_up(h.app.modal()));
    assert!(h.storage.borrow().saved.latest().is_some());
    assert_eq!(h.storage.borrow().history[0].finished, None);

    h.press(KeyCode::Left);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(h.app.modal().is_none());
    let session = h.app.board().session();
    assert_eq!(session.map(Session::variant), Some(KLONDIKE));
    assert_eq!(session.map(Session::seed), Some(3));
    assert_eq!(
        h.storage.borrow().history[0].finished,
        Some((Outcome::Abandoned, 4_000))
    );
    assert_eq!(h.storage.borrow().history.len(), 2);
    assert_eq!(h.storage.borrow().history[1].variant, KLONDIKE);
    assert_eq!(h.storage.borrow().history[1].seed, 3);
}

#[test]
fn declining_keeps_the_saved_game_and_continue_resumes_it() {
    for key in [KeyCode::Enter, KeyCode::Esc] {
        let mut h = Harness::starting_with(saved_with_move(), Some(KLONDIKE), Some(3), None);
        assert!(asks_before_giving_up(h.app.modal()));
        h.press(key);
        assert!(h.app.modal().is_none(), "{key:?}");
        assert_eq!(h.app.screen(), Screen::MainMenu, "{key:?}");
        {
            let stored = h.storage.borrow();
            assert_eq!(
                stored.saved.latest().map(|game| game.record.cursor),
                Some(1),
                "{key:?}"
            );
            assert_eq!(stored.history.len(), 1, "{key:?}");
            assert_eq!(stored.history[0].finished, None, "{key:?}");
        }
        h.open_menu_entry("resume");
        assert_eq!(h.app.screen(), Screen::Board, "{key:?}");
        let session = h.app.board().session();
        assert_eq!(session.map(Session::variant), Some(KLONDIKE), "{key:?}");
        assert_eq!(session.map(Session::seed), Some(9), "{key:?}");
        assert_eq!(session.map(Session::moves_made), Some(1), "{key:?}");
    }
}

#[test]
fn no_question_without_a_saved_game_or_when_no_move_was_made() {
    let fresh = Harness::starting_with(MemoryStorage::new(), Some(KLONDIKE), Some(5), None);
    assert_eq!(fresh.app.screen(), Screen::Board);
    assert!(fresh.app.modal().is_none());

    let no_moves = MemoryStorage {
        saved: crate::storage::memory::SavedDeals::with_game(SavedGame {
            id: GameId(1),
            record: Session::new(KLONDIKE, 9).record(),
            elapsed_ms: 4_000,
            undo_allowed: true,
        }),
        history: vec![HistoryRow::open(1, KLONDIKE, 9)],
        ..MemoryStorage::new()
    };
    let h = Harness::starting_with(no_moves, Some(KLONDIKE), Some(3), None);
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(h.app.modal().is_none());
    assert_eq!(
        h.app.board().session().map(Session::variant),
        Some(KLONDIKE)
    );
    assert_eq!(h.app.board().session().map(Session::seed), Some(3));
    assert_eq!(
        h.storage.borrow().history[0].finished,
        Some((Outcome::Abandoned, 4_000))
    );
}

#[test]
fn before_yes_nothing_is_written_and_no_abandoned_event_is_sent() {
    let storage = saved_with_move();
    let game = storage.saved.latest().cloned();
    let history = storage.history.clone();
    let mut h = Harness::starting_with(storage, Some(KLONDIKE), Some(3), None);
    let events = Rc::new(RefCell::new(Vec::new()));
    h.app
        .register_observer(Box::new(CaptureEvents(Rc::clone(&events))));
    h.send(Input::Tick);
    assert!(asks_before_giving_up(h.app.modal()));
    assert!(events.borrow().is_empty(), "{:?}", events.borrow());
    let stored = h.storage.borrow();
    assert_eq!(stored.saved.latest().cloned(), game);
    assert_eq!(stored.history, history);
    drop(stored);

    h.press(KeyCode::Left);
    h.press(KeyCode::Enter);
    let seen = events.borrow().clone();
    assert!(
        seen.contains(&AppEvent::GameAbandoned {
            variant: KLONDIKE,
            moved: true,
        }),
        "{seen:?}"
    );
    assert!(
        seen.contains(&AppEvent::GameStarted { variant: KLONDIKE }),
        "{seen:?}"
    );
}

#[test]
fn a_startup_alert_and_the_saved_game_question_both_appear() {
    let mut storage = saved_with_move();
    storage.settings_load_fails = true;
    let mut h = Harness::starting_with(storage, Some(KLONDIKE), Some(3), None);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert_eq!(
        h.app.modal(),
        Some(&Modal::Text(TextDialog::Alert {
            message: "common.error.settings_load",
        }))
    );
    h.press(KeyCode::Enter);
    assert!(asks_before_giving_up(h.app.modal()));
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert_eq!(h.storage.borrow().history[0].finished, None);
    h.press(KeyCode::Right);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(
        h.app.board().session().map(Session::variant),
        Some(KLONDIKE)
    );
    assert_eq!(h.app.board().session().map(Session::seed), Some(3));
}

#[test]
fn the_saved_game_question_fits_at_100_by_30_in_every_offered_locale() {
    for locale in Locale::offered() {
        let mut h =
            Harness::starting_with(saved_with_move(), Some(KLONDIKE), Some(3), Some(locale));
        h.resize(100, 30);
        assert!(asks_before_giving_up(h.app.modal()), "{locale:?}");
        let Some(Modal::Text(dialog)) = h.app.modal() else {
            unreachable!("the confirm dialog is open");
        };
        let area = Rect::new(0, 0, 100, 30);
        let geometry = dialog.geometry_for(area, h.app.settings().interface_size);
        assert!(
            geometry.frame.right() <= area.right() && geometry.frame.bottom() <= area.bottom(),
            "{locale:?} does not fit the screen"
        );
        let lines = h.lines();
        assert!(lines.len() <= 30, "{locale:?}");
        assert!(
            lines.iter().all(|line| line.chars().count() <= 100),
            "{locale:?} overflow"
        );
        let text = lines.join("\n");
        assert!(
            text.contains(&*i18n::t("common.dialog.confirm_title")),
            "{locale:?}: {text}"
        );
        assert!(
            text.contains(&*i18n::t("common.dialog.yes")),
            "{locale:?}: {text}"
        );
        assert!(
            text.contains(&*i18n::t("common.dialog.no")),
            "{locale:?}: {text}"
        );
    }
    i18n::set_locale(Locale::EnUs);
}
