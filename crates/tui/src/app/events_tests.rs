use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use oxysol_core::solver::{SolveBudget, Verdict, solve};
use oxysol_core::{DrawCount, GameOptions, Session, Variant};
use ratatui::crossterm::event::KeyCode;
use tracing::field::{Field, Visit};
use tracing::span;
use tracing::{Level, Metadata};

use super::*;
use crate::events::{AppEvent, Icon, NOTICE_DURATION, Notice, Observer, Outbox};
use crate::i18n::{Locale, set_locale, t, tf};
use crate::settings::{GlyphMode, Settings};
use crate::storage::Storage;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const KLONDIKE_SEED: u64 = 71;
const TEST_ICON: Icon = Icon::new("☺", ":)");
const SECOND_ICON: Icon = Icon::new("☼", "*");

struct RecordingObserver {
    name: &'static str,
    log: Rc<RefCell<Vec<(&'static str, AppEvent)>>>,
    emit: Option<Notice>,
}

impl Observer for RecordingObserver {
    fn on_event(&mut self, event: &AppEvent, out: &mut Outbox) {
        self.log.borrow_mut().push((self.name, *event));
        if let Some(notice) = &self.emit {
            out.push_notice(notice.clone());
        }
    }
}

struct MultiNoticeObserver {
    notices: Vec<Notice>,
}

impl Observer for MultiNoticeObserver {
    fn on_event(&mut self, event: &AppEvent, out: &mut Outbox) {
        if matches!(event, AppEvent::GameStarted { .. }) {
            for notice in &self.notices {
                out.push_notice(notice.clone());
            }
        }
    }
}

struct SeedCopyNoticeObserver;

impl Observer for SeedCopyNoticeObserver {
    fn on_event(&mut self, event: &AppEvent, out: &mut Outbox) {
        if matches!(event, AppEvent::GameStarted { .. }) {
            out.push_notice(
                Notice::new(TEST_ICON, "board.status.seed_copied").with_arg("seed", "42"),
            );
        }
    }
}

#[derive(Default)]
struct TraceCapture {
    entries: Arc<Mutex<Vec<(Level, String)>>>,
}

struct MessageVisitor(String);

impl Visit for MessageVisitor {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            self.0 = format!("{value:?}");
        }
    }
}

impl tracing::Subscriber for TraceCapture {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _span: &span::Attributes<'_>) -> span::Id {
        span::Id::from_u64(1)
    }

    fn record(&self, _span: &span::Id, _values: &span::Record<'_>) {}

    fn record_follows_from(&self, _span: &span::Id, _follows: &span::Id) {}

    fn event(&self, event: &tracing::Event<'_>) {
        let mut visitor = MessageVisitor(String::new());
        event.record(&mut visitor);
        if let Ok(mut guard) = self.entries.lock() {
            guard.push((*event.metadata().level(), visitor.0));
        }
    }

    fn enter(&self, _span: &span::Id) {}

    fn exit(&self, _span: &span::Id) {}
}

fn start_klondike(h: &mut Harness) {
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
}

fn harness_one_move_from_win(undo_allowed: bool, restarts_before: u32) -> Harness {
    let Verdict::Winnable { moves } =
        solve(KLONDIKE, KLONDIKE_SEED, SolveBudget::default_for(KLONDIKE))
    else {
        unreachable!("pinned seed is winnable");
    };
    let Some((_, prefix)) = moves.split_last() else {
        unreachable!("pinned seed has moves");
    };
    let mut storage = MemoryStorage::new();
    let id = match storage.start_game(KLONDIKE, KLONDIKE_SEED, GameOptions::DEFAULT, undo_allowed) {
        Ok(id) => id,
        Err(error) => unreachable!("memory storage does not fail: {error}"),
    };
    for _ in 0..restarts_before {
        if let Err(error) = storage.record_restart(id) {
            unreachable!("memory storage does not fail: {error}");
        }
    }
    let mut session = Session::new(KLONDIKE, KLONDIKE_SEED);
    for mv in prefix {
        assert_eq!(session.apply(*mv), Ok(()));
    }
    assert!(!session.game().is_won());
    assert!(session.forced_finish().is_some());
    storage.game = Some(SavedGame {
        id,
        record: session.record(),
        elapsed_ms: 0,
        undo_allowed,
    });
    let mut h = Harness::with(storage, TRUE_COLOR, 100, 30);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    h
}

#[test]
fn observers_run_in_registration_order_for_app_events() {
    let mut h = Harness::new();
    let log = Rc::new(RefCell::new(Vec::new()));
    h.app.register_observer(Box::new(RecordingObserver {
        name: "one",
        log: Rc::clone(&log),
        emit: None,
    }));
    h.app.register_observer(Box::new(RecordingObserver {
        name: "two",
        log: Rc::clone(&log),
        emit: None,
    }));
    start_klondike(&mut h);
    let expected = AppEvent::GameStarted { variant: KLONDIKE };
    assert_eq!(*log.borrow(), vec![("one", expected), ("two", expected)]);
}

#[test]
fn multiple_apply_calls_in_one_input_dispatch_each_event_once() {
    let mut h = Harness::new();
    let log = Rc::new(RefCell::new(Vec::new()));
    h.app.register_observer(Box::new(RecordingObserver {
        name: "obs",
        log: Rc::clone(&log),
        emit: None,
    }));
    start_klondike(&mut h);
    h.type_char('s');
    h.type_char('R');
    h.press(KeyCode::Left);
    h.press(KeyCode::Enter);
    h.type_char('n');
    h.press(KeyCode::Left);
    h.press(KeyCode::Enter);

    let events: Vec<AppEvent> = log.borrow().iter().map(|(_, event)| *event).collect();
    assert_eq!(
        events,
        vec![
            AppEvent::GameStarted { variant: KLONDIKE },
            AppEvent::GameRestarted { variant: KLONDIKE },
            AppEvent::GameAbandoned {
                variant: KLONDIKE,
                moved: false,
            },
            AppEvent::GameStarted { variant: KLONDIKE },
        ]
    );
}

#[test]
fn win_made_by_last_move_produces_exactly_one_won_event() {
    for undo_allowed in [true, false] {
        let mut h = harness_one_move_from_win(undo_allowed, 0);
        let log = Rc::new(RefCell::new(Vec::new()));
        h.app.register_observer(Box::new(RecordingObserver {
            name: "win",
            log: Rc::clone(&log),
            emit: None,
        }));
        h.advance(1);
        assert!(h.app.board().is_won());
        let events: Vec<AppEvent> = log.borrow().iter().map(|(_, event)| *event).collect();
        assert_eq!(
            events,
            vec![AppEvent::GameWon {
                variant: KLONDIKE,
                restarted: false,
                without_help: true,
            }]
        );
    }
}

#[test]
fn restart_before_win_is_recorded_regardless_of_undo_mode() {
    for undo_allowed in [true, false] {
        let mut h = harness_one_move_from_win(undo_allowed, 1);
        let log = Rc::new(RefCell::new(Vec::new()));
        h.app.register_observer(Box::new(RecordingObserver {
            name: "win",
            log: Rc::clone(&log),
            emit: None,
        }));
        h.advance(1);
        let events: Vec<AppEvent> = log.borrow().iter().map(|(_, event)| *event).collect();
        assert_eq!(
            events,
            vec![AppEvent::GameWon {
                variant: KLONDIKE,
                restarted: true,
                without_help: true,
            }]
        );
    }
}

fn with_first_game_earned(settings: Option<Settings>) -> MemoryStorage {
    let mut storage = MemoryStorage {
        settings,
        ..MemoryStorage::new()
    };
    storage
        .record_achievement(oxysol_core::achievements::ids::FIRST_GAME, 1)
        .expect("seed first game");
    storage
}

#[test]
fn two_notices_show_in_order_and_expire_on_the_menu_and_board() {
    let mut h = Harness::with(with_first_game_earned(None), TRUE_COLOR, 120, 40);
    let first = Notice::new(TEST_ICON, "board.status.seed_copied").with_arg("seed", "11");
    let second = Notice::new(SECOND_ICON, "board.status.seed_copied").with_arg("seed", "22");
    h.app.register_observer(Box::new(MultiNoticeObserver {
        notices: vec![first.clone(), second.clone()],
    }));
    start_klondike(&mut h);
    assert_eq!(h.app.active_notice(), Some(&first));
    assert!(h.text().contains(&first.formatted(true)));

    h.now += NOTICE_DURATION - Duration::from_millis(1);
    h.send(Input::Tick);
    assert_eq!(h.app.active_notice(), Some(&first));

    h.now += Duration::from_millis(1);
    h.send(Input::Tick);
    assert_eq!(h.app.active_notice(), Some(&second));
    assert!(h.text().contains(&second.formatted(true)));

    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    let menu_text = h.text();
    assert!(menu_text.contains(&second.formatted(true)));
    let version = tf(
        "menu.version",
        &[("version", crate::test_support::TEST_VERSION)],
    );
    assert!(!menu_text.contains(&version));

    h.now += NOTICE_DURATION;
    h.send(Input::Tick);
    assert_eq!(h.app.active_notice(), None);
    let after = h.text();
    assert!(!after.contains(&second.formatted(true)));
    assert!(after.contains(&version));
}

#[test]
fn board_and_menu_show_notice_at_100x30_and_160x50_in_every_offered_locale() {
    for locale in Locale::offered() {
        for (cols, rows) in [(100, 30), (160, 50)] {
            for caps in [TRUE_COLOR, PLAIN] {
                let storage = with_first_game_earned(Some(Settings {
                    locale,
                    glyph_mode: if caps.unicode {
                        GlyphMode::Unicode
                    } else {
                        GlyphMode::Ascii
                    },
                    ..Settings::default()
                }));
                let mut h = Harness::with(storage, caps, cols, rows);
                set_locale(locale);
                h.app.register_observer(Box::new(SeedCopyNoticeObserver));
                start_klondike(&mut h);

                let expected = Notice::new(TEST_ICON, "board.status.seed_copied")
                    .with_arg("seed", "42")
                    .formatted(caps.unicode);
                let board_text = h.text();
                assert!(
                    board_text.contains(&expected),
                    "{locale:?} {cols}x{rows} unicode={}: board missing {expected:?} in {board_text}",
                    caps.unicode
                );
                let now_prefix = tf("board.action.now", &[("text", "")]);
                let now_row = h
                    .lines()
                    .into_iter()
                    .find(|line| line.starts_with(&now_prefix))
                    .expect("board has Now: row");
                assert!(
                    now_row.contains(&expected),
                    "{locale:?} {cols}x{rows}: notice not on Now row: {now_row:?}"
                );

                h.press(KeyCode::Esc);
                assert_eq!(h.app.screen(), Screen::MainMenu);
                let menu_text = h.text();
                assert!(
                    menu_text.contains(&expected),
                    "{locale:?} {cols}x{rows} unicode={}: menu missing {expected:?} in {menu_text}",
                    caps.unicode
                );
                let open_label = t("menu.footer.open").into_owned();
                assert!(
                    menu_text.contains(&open_label),
                    "{locale:?} {cols}x{rows}: menu footer lost {open_label:?}"
                );
            }
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn narrow_board_lets_notice_give_way_before_cutting_now_text() {
    let mut h = Harness::with(with_first_game_earned(None), TRUE_COLOR, 120, 40);
    h.app.register_observer(Box::new(RecordingObserver {
        name: "long",
        log: Rc::new(RefCell::new(Vec::new())),
        emit: Some(
            Notice::new(TEST_ICON, "board.status.seed_copied")
                .with_arg("seed", "123456789012345678901234567890"),
        ),
    }));
    start_klondike(&mut h);
    h.resize(100, 30);
    for _ in 0..10 {
        h.press(KeyCode::Tab);
        h.press(KeyCode::Enter);
        if h.app.board().carrying() {
            break;
        }
    }
    assert!(h.app.board().carrying(), "picked up a card to carry");
    let now_row = h
        .lines()
        .into_iter()
        .find(|line| line.starts_with("Now: "))
        .expect("board has Now: row");
    assert!(
        now_row.contains("Carrying:")
            && !now_row.contains("...  ")
            && !now_row.contains("Now: Carrying: ..."),
        "Now text was cut into a fragment: {now_row:?}"
    );
    let prefix_end = now_row.find("☺").unwrap_or(now_row.len());
    let now_part = now_row[..prefix_end].trim_end();
    assert!(
        !now_part.ends_with("..."),
        "Now text gave way instead of the notice: {now_row:?}"
    );
}

#[test]
fn app_log_observer_records_one_debug_line_per_event_and_info_per_shown_notice() {
    let entries = Arc::new(Mutex::new(Vec::new()));
    let subscriber = TraceCapture {
        entries: Arc::clone(&entries),
    };
    let scenario = || {
        let mut h = Harness::new();
        h.app.register_observer(Box::new(SeedCopyNoticeObserver));
        start_klondike(&mut h);
        h.type_char('s');
        h.type_char('R');
        h.press(KeyCode::Left);
        h.press(KeyCode::Enter);
    };
    tracing::subscriber::with_default(subscriber, || {
        scenario();
        entries.lock().expect("lock trace entries").clear();
        tracing::callsite::rebuild_interest_cache();
        scenario();
    });
    let recorded = entries.lock().expect("lock trace entries").clone();
    let event_debugs: Vec<_> = recorded
        .iter()
        .filter(|(level, msg)| {
            *level == Level::DEBUG
                && (msg.contains("game started") || msg.contains("game restarted"))
        })
        .collect();
    let notice_infos: Vec<_> = recorded
        .iter()
        .filter(|(level, msg)| *level == Level::INFO && msg.contains("notice shown"))
        .collect();
    assert_eq!(event_debugs.len(), 2, "{event_debugs:?}");
    assert_eq!(notice_infos.len(), 1, "{notice_infos:?}");
}

#[test]
fn resume_and_unusable_save_do_not_emit_start_or_abandon() {
    let mut h = harness_one_move_from_win(true, 0);
    let log = Rc::new(RefCell::new(Vec::new()));
    h.app.register_observer(Box::new(RecordingObserver {
        name: "obs",
        log: Rc::clone(&log),
        emit: None,
    }));
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(log.borrow().is_empty(), "{:?}", log.borrow());

    let mut bad_record = Session::new(KLONDIKE, KLONDIKE_SEED).record();
    bad_record.cursor = 99;
    let mut storage = MemoryStorage::new();
    storage.game = Some(SavedGame {
        id: crate::storage::GameId(1),
        record: bad_record,
        elapsed_ms: 0,
        undo_allowed: true,
    });
    let mut bad = Harness::with(storage, TRUE_COLOR, 100, 30);
    let bad_log = Rc::new(RefCell::new(Vec::new()));
    bad.app.register_observer(Box::new(RecordingObserver {
        name: "bad",
        log: Rc::clone(&bad_log),
        emit: None,
    }));
    bad.press(KeyCode::Enter);
    assert!(bad_log.borrow().is_empty(), "{:?}", bad_log.borrow());
}

#[test]
fn a_win_from_a_moves_window_button_emits_once_and_runs_apply_once() {
    use crate::action::{BoardCommand, BoardInput};
    use crate::screens::Effect;
    use crate::storage::Outcome;
    use crate::widgets::moves::MoveEntry;
    use crate::widgets::overlay::MovesWindow;

    let mut h = harness_one_move_from_win(true, 0);
    let mut settings = h.app.settings().clone();
    settings.auto_finish = false;
    h.app.apply(Effect::Apply(settings));
    h.lines();

    let log = Rc::new(RefCell::new(Vec::new()));
    h.app.register_observer(Box::new(RecordingObserver {
        name: "win",
        log: Rc::clone(&log),
        emit: None,
    }));
    h.app.apply(Effect::Open(Modal::Moves(MovesWindow::new(vec![
        MoveEntry {
            action: BoardInput::Command(BoardCommand::Finish),
            label: "Finish".to_owned(),
            key: String::new(),
            active: true,
            reason: None,
        },
    ]))));
    let before_apply = h.app.apply_calls();
    h.press(KeyCode::Enter);
    assert_eq!(h.app.apply_calls(), before_apply + 1);
    assert!(h.app.board().is_won());
    assert!(matches!(h.app.modal(), Some(Modal::Win(_))));
    let events: Vec<AppEvent> = log.borrow().iter().map(|(_, event)| *event).collect();
    assert_eq!(
        events,
        vec![AppEvent::GameWon {
            variant: KLONDIKE,
            restarted: false,
            without_help: true,
        }]
    );
    let storage = h.storage.borrow();
    assert!(storage.game.is_none());
    assert!(matches!(
        storage.history[0].finished,
        Some((Outcome::Won, _))
    ));
}

#[test]
fn a_board_move_without_effect_still_saves_via_sync_board() {
    let mut h = Harness::new();
    start_klondike(&mut h);
    let before_apply = h.app.apply_calls();
    h.type_char('s');
    assert_eq!(h.app.apply_calls(), before_apply);
    assert_eq!(
        h.storage.borrow().game.as_ref().map(|g| g.record.cursor),
        Some(1)
    );
}

#[path = "events_tests/achievements.rs"]
mod achievements;
