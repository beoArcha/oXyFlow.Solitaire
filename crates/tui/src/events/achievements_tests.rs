use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use oxysol_core::achievements::{REGISTRY, ids, keys, started_key, won_key};
use oxysol_core::{DrawCount, FreeCellRules, Variant};
use tracing::Level;

use super::tests::LogCapture;
use super::*;
use crate::storage::Storage;
use crate::storage::memory::MemoryStorage;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const FREECELL: Variant = Variant::FreeCell(FreeCellRules::Classic);
const FIXED_TIME_MS: i64 = 1_700_000_000_000;

fn shared_storage(storage: MemoryStorage) -> SharedStorage {
    Rc::new(RefCell::new(Box::new(storage)))
}

fn achievement_dispatcher(storage: &SharedStorage) -> Dispatcher {
    let mut dispatcher = Dispatcher::new();
    dispatcher.register(Box::new(CounterObserver::new(Rc::clone(storage))));
    dispatcher.register(Box::new(AchievementObserver::with_clock(
        Rc::clone(storage),
        Box::new(|| FIXED_TIME_MS),
    )));
    dispatcher
}

#[test]
fn counter_observer_applies_expected_changes_for_every_event() {
    let storage = shared_storage(MemoryStorage::new());
    let mut dispatcher = Dispatcher::new();
    dispatcher.register(Box::new(CounterObserver::new(Rc::clone(&storage))));
    let mut out = Outbox::default();

    dispatcher.dispatch(&AppEvent::GameStarted { variant: KLONDIKE }, &mut out);
    dispatcher.dispatch(
        &AppEvent::GameWon {
            variant: KLONDIKE,
            restarted: false,
            without_help: false,
        },
        &mut out,
    );
    dispatcher.dispatch(&AppEvent::GameRestarted { variant: FREECELL }, &mut out);
    dispatcher.dispatch(
        &AppEvent::GameWon {
            variant: FREECELL,
            restarted: true,
            without_help: false,
        },
        &mut out,
    );
    dispatcher.dispatch(
        &AppEvent::GameAbandoned {
            variant: KLONDIKE,
            moved: false,
        },
        &mut out,
    );
    let after_unmoved_abandon = storage.borrow().counters().expect("read counters");
    assert_eq!(after_unmoved_abandon.get(keys::WIN_STREAK), 2);

    dispatcher.dispatch(
        &AppEvent::GameAbandoned {
            variant: KLONDIKE,
            moved: true,
        },
        &mut out,
    );
    let final_counters = storage.borrow().counters().expect("read final counters");
    assert_eq!(final_counters.get(keys::GAMES_STARTED), 1);
    assert_eq!(final_counters.get(&started_key(KLONDIKE)), 1);
    assert_eq!(final_counters.get(&started_key(FREECELL)), 0);
    assert_eq!(final_counters.get(keys::WINS), 2);
    assert_eq!(final_counters.get(&won_key(KLONDIKE)), 1);
    assert_eq!(final_counters.get(&won_key(FREECELL)), 1);
    assert_eq!(final_counters.get(keys::RESTARTS), 1);
    assert_eq!(final_counters.get(keys::WINS_AFTER_RESTART), 1);
    assert_eq!(final_counters.get(keys::WIN_STREAK), 0);
    assert_eq!(final_counters.get(keys::BEST_WIN_STREAK), 2);
    assert!(out.take_notices().is_empty());
}

#[test]
fn first_game_restart_and_win_each_earn_once_with_one_notice() {
    let storage = shared_storage(MemoryStorage::new());
    let mut dispatcher = achievement_dispatcher(&storage);
    let mut out = Outbox::default();

    dispatcher.dispatch(&AppEvent::GameStarted { variant: KLONDIKE }, &mut out);
    dispatcher.dispatch(&AppEvent::GameStarted { variant: FREECELL }, &mut out);
    let start_notices = out.take_notices();
    assert_eq!(start_notices.len(), 1);
    assert_eq!(start_notices[0].icon, Icon::new("☺", ":)"));
    assert!(start_notices[0].text().contains("First game"));

    dispatcher.dispatch(&AppEvent::GameRestarted { variant: KLONDIKE }, &mut out);
    dispatcher.dispatch(&AppEvent::GameRestarted { variant: KLONDIKE }, &mut out);
    let restart_notices = out.take_notices();
    assert_eq!(restart_notices.len(), 1);
    assert_eq!(restart_notices[0].icon, Icon::new("◊", "<>"));
    assert!(restart_notices[0].text().contains("First restart"));

    dispatcher.dispatch(
        &AppEvent::GameWon {
            variant: KLONDIKE,
            restarted: false,
            without_help: false,
        },
        &mut out,
    );
    dispatcher.dispatch(
        &AppEvent::GameWon {
            variant: FREECELL,
            restarted: false,
            without_help: false,
        },
        &mut out,
    );
    let win_notices = out.take_notices();
    assert_eq!(win_notices.len(), 1);
    assert_eq!(win_notices[0].icon, Icon::new("☼", "*"));
    assert!(win_notices[0].text().contains("First win"));

    dispatcher.dispatch(
        &AppEvent::GameWon {
            variant: KLONDIKE,
            restarted: true,
            without_help: false,
        },
        &mut out,
    );
    let restart_win_notices = out.take_notices();
    assert_eq!(restart_win_notices.len(), 2);
    assert_eq!(restart_win_notices[0].icon, Icon::new("‼", "!!"));
    assert_eq!(restart_win_notices[1].icon, Icon::new("►", "3>"));

    let earned = storage.borrow().earned_achievements().expect("read earned");
    let ids_earned: Vec<&str> = earned.iter().map(|entry| entry.id.as_str()).collect();
    assert_eq!(
        ids_earned,
        vec![
            ids::FIRST_GAME,
            ids::FIRST_RESTART,
            ids::FIRST_WIN,
            ids::WIN_AFTER_RESTART,
            ids::WIN_STREAK_3,
        ]
    );
    assert!(
        earned
            .iter()
            .all(|entry| entry.earned_at_ms == FIXED_TIME_MS)
    );
}

#[test]
fn ten_wins_and_pre_earned_achievements_behave_correctly() {
    let mut initial = MemoryStorage::new();
    initial.counters.set(keys::GAMES_STARTED, 9);
    initial.counters.set(keys::WINS, 9);
    initial
        .record_achievement(ids::FIRST_GAME, 100)
        .expect("seed first game");
    initial
        .record_achievement(ids::FIRST_WIN, 200)
        .expect("seed first win");
    let storage = shared_storage(initial);
    let mut dispatcher = achievement_dispatcher(&storage);
    let mut out = Outbox::default();

    dispatcher.dispatch(
        &AppEvent::GameWon {
            variant: KLONDIKE,
            restarted: false,
            without_help: false,
        },
        &mut out,
    );
    let notices = out.take_notices();
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].icon, Icon::new("∞", "10"));
    assert!(notices[0].text().contains("Ten wins"));

    dispatcher.dispatch(
        &AppEvent::GameWon {
            variant: KLONDIKE,
            restarted: false,
            without_help: false,
        },
        &mut out,
    );
    assert!(out.take_notices().is_empty());
}

#[test]
fn storage_errors_are_logged_once_and_game_continues() {
    let entries = Arc::new(Mutex::new(Vec::new()));
    let subscriber = LogCapture {
        entries: Arc::clone(&entries),
    };
    let mut mem = MemoryStorage::new();
    mem.failing = true;
    let storage = shared_storage(mem);
    let scenario = || {
        let mut dispatcher = achievement_dispatcher(&storage);
        let mut out = Outbox::default();
        dispatcher.dispatch(&AppEvent::GameStarted { variant: KLONDIKE }, &mut out);
        dispatcher.dispatch(&AppEvent::GameStarted { variant: FREECELL }, &mut out);
        assert!(out.take_notices().is_empty());
    };
    tracing::subscriber::with_default(subscriber, || {
        scenario();
        entries.lock().expect("lock log entries").clear();
        tracing::callsite::rebuild_interest_cache();
        scenario();
    });
    let recorded = entries.lock().expect("lock log entries").clone();
    let warns: Vec<_> = recorded
        .iter()
        .filter(|(level, _)| *level == Level::WARN)
        .collect();
    assert_eq!(warns.len(), 2, "{warns:?}");
}

#[test]
fn earning_an_achievement_logs_info() {
    let entries = Arc::new(Mutex::new(Vec::new()));
    let subscriber = LogCapture {
        entries: Arc::clone(&entries),
    };
    let run = || {
        let storage = shared_storage(MemoryStorage::new());
        let mut dispatcher = achievement_dispatcher(&storage);
        let mut out = Outbox::default();
        dispatcher.dispatch(&AppEvent::GameStarted { variant: KLONDIKE }, &mut out);
    };
    tracing::subscriber::with_default(subscriber, || {
        run();
        entries.lock().expect("lock log entries").clear();
        tracing::callsite::rebuild_interest_cache();
        run();
    });
    let recorded = entries.lock().expect("lock log entries").clone();
    let infos: Vec<_> = recorded
        .iter()
        .filter(|(level, msg)| *level == Level::INFO && msg.contains("achievement earned"))
        .collect();
    assert_eq!(infos.len(), 1, "{infos:?}");
}

#[test]
fn a_win_without_help_increments_its_counter_and_earns() {
    let storage = shared_storage(MemoryStorage::new());
    let mut dispatcher = achievement_dispatcher(&storage);
    let mut out = Outbox::default();

    dispatcher.dispatch(
        &AppEvent::GameWon {
            variant: KLONDIKE,
            restarted: false,
            without_help: false,
        },
        &mut out,
    );
    assert_eq!(
        storage
            .borrow()
            .counters()
            .expect("read counters")
            .get(keys::WINS_WITHOUT_HELP),
        0
    );

    dispatcher.dispatch(
        &AppEvent::GameWon {
            variant: KLONDIKE,
            restarted: false,
            without_help: true,
        },
        &mut out,
    );
    assert_eq!(
        storage
            .borrow()
            .counters()
            .expect("read counters")
            .get(keys::WINS_WITHOUT_HELP),
        1
    );
    assert!(
        storage
            .borrow()
            .earned_achievements()
            .expect("read earned")
            .iter()
            .any(|entry| entry.id == ids::WIN_WITHOUT_HELP)
    );
}

#[test]
fn every_registry_entry_has_name_and_condition_keys() {
    for entry in REGISTRY {
        assert!(achievement_name_key(entry.id()).is_some(), "{}", entry.id());
        assert!(
            achievement_condition_key(entry.id()).is_some(),
            "{}",
            entry.id()
        );
    }
}
