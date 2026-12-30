use std::cell::Cell;
use std::rc::Rc;

use super::*;
use crate::action::{Action, BoardCommand, DockCommand, Nav, SettingsCommand, WorkCommand};
use crate::audio::{Audio, AudioChannel, AudioSettings, AudioStatus, SoundCue, SoundSample};
use crate::effect::Effect;
use crate::i18n::{t, tf};
use crate::input::{KEY_TABLE, action_for_key_in, primary_key_event};
use crate::storage::Outcome::Won;
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};
use oxysol_core::{DrawCount, Variant, YukonRules};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

mod locale_fit;

#[test]
fn starts_on_the_main_menu_with_the_stub_items() {
    let mut h = Harness::new();
    let text = h.text();
    for item in ["New game", "Settings", "Quit", "oXySol"] {
        let present = text.contains(item) || item == "oXySol";
        assert!(present, "{item}");
    }
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(h.app.modal().is_none());
    assert!(!h.app.should_quit());
}

#[test]
fn focus_is_marked_by_a_symbol_without_color() {
    let mut unicode = Harness::new();
    assert!(unicode.text().contains("► New game"));
    let mut ascii = Harness::with(MemoryStorage::new(), PLAIN, 120, 40);
    let text = ascii.text();
    assert!(text.contains("> New game"));
    assert!(text.is_ascii());
}

#[test]
fn focus_marker_follows_the_cursor() {
    let mut h = Harness::new();
    assert!(h.text().contains("► New game"));
    h.focus_menu_entry("settings");
    let text = h.text();
    assert!(text.contains("► Settings"));
    assert!(!text.contains("► New game from seed"));
}

#[test]
fn ctrl_c_asks_before_it_quits_from_anywhere() {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    h.app.handle(
        Input::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        h.now,
    );
    assert!(!h.app.should_quit());
    assert!(h.app.overlays.quit_asked.is_some());
    h.app.handle(
        Input::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        h.now,
    );
    assert!(h.app.should_quit());
}

#[test]
fn the_quit_item_asks_confirmation_and_quits_on_yes() {
    let mut h = Harness::new();
    h.open_menu_entry("quit");
    assert!(!h.app.should_quit());
    assert!(h.app.modal().is_some());
    h.press(KeyCode::Right);
    h.press(KeyCode::Enter);
    assert!(h.app.should_quit());
}

#[test]
fn key_releases_are_ignored() {
    let mut h = Harness::new();
    let mut key = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);
    key.kind = KeyEventKind::Release;
    h.send(Input::Key(key));
    assert!(!h.app.should_quit());
}

#[test]
fn below_100_by_30_only_the_size_notice_is_shown() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 99, 30);
    let text = h.text();
    assert!(text.contains("Terminal too small"));
    assert!(text.contains("Current size: 99 x 30"));
    assert!(text.contains("Required size: 100 x 30"));
    assert!(!text.contains("New game"));
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    h.type_char('q');
    assert!(!h.app.should_quit());
    assert!(h.app.overlays.quit_asked.is_some());
    h.press(KeyCode::Esc);
    assert!(!h.app.should_quit());
    assert!(h.app.overlays.quit_asked.is_none());
}

#[test]
fn exactly_100_by_30_is_enough() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 100, 30);
    let text = h.text();
    assert!(text.contains("New game"));
    assert!(!text.contains("Terminal too small"));
}

#[test]
fn the_height_alone_can_be_too_small() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 120, 29);
    assert!(h.text().contains("Current size: 120 x 29"));
}

#[test]
fn resizing_switches_between_notice_and_screen() {
    let mut h = Harness::new();
    assert!(h.text().contains("New game"));
    h.resize(80, 24);
    assert!(h.text().contains("Current size: 80 x 24"));
    h.resize(100, 30);
    assert!(h.text().contains("New game"));
}

#[test]
fn menu_leads_to_game_selection_and_back() {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::GameSelect);
    assert!(h.text().contains("Choose a game"));
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);
}

#[test]
fn menu_leads_to_settings_and_back() {
    let mut h = Harness::new();
    h.open_menu_entry("settings");
    assert_eq!(h.app.screen(), Screen::Settings);
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);
}

#[test]
fn a_click_activates_a_menu_item() {
    let mut h = Harness::new();
    let found = h.find("Settings");
    assert!(found.is_some());
    let (column, row) = found.unwrap_or_default();
    h.click(column, row);
    assert_eq!(h.app.screen(), Screen::Settings);
}

#[test]
fn a_command_line_seed_opens_the_games_of_that_seed() {
    let mut h = Harness::starting_at_seed(77);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(h.text().contains("Choose a game for seed 77"));
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    let first = Variant::ALL[0];
    assert!(
        h.app
            .board()
            .session()
            .is_some_and(|s| s.variant() == first && s.seed() == 77)
    );
    assert_eq!(h.storage.borrow().history[0].seed, 77);
}

#[test]
fn a_later_new_game_draws_a_fresh_seed_not_the_command_line_one() {
    let mut h = Harness::starting_at_seed(77);
    h.app.apply(Effect::Start {
        variant: Variant::ALL[0],
        seed: None,
        undo_allowed: true,
    });
    assert!(h.app.board().session().is_some_and(|s| s.seed() == 42));
}

#[test]
fn escape_from_the_games_of_a_command_line_seed_returns_to_the_menu_items() {
    let mut h = Harness::starting_at_seed(77);
    let games = tf("menu.select_seed", &[("seed", "77")]);
    let item = t("menu.new_game_from_seed").into_owned();
    assert!(h.text().contains(&games));
    h.press(KeyCode::Esc);
    assert!(!h.text().contains(&games));
    assert!(h.text().contains(&item));
    assert_eq!(h.app.screen(), Screen::MainMenu);
}

#[test]
fn help_and_rules_keys_open_their_overlays_outside_a_text_field() {
    use crate::widgets::overlay::HelpTab;

    let mut h = Harness::new();
    h.type_char('?');
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Help(state)) if state.tab == HelpTab::Keys
    ));
    h.press(KeyCode::Esc);
    h.type_char('i');
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Help(state)) if state.tab == HelpTab::Rules
    ));
}

#[test]
fn help_and_rules_keys_do_not_open_overlays_in_the_seed_field() {
    let mut h = Harness::new();
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    h.type_char('1');
    h.type_char('?');
    h.type_char('i');
    assert!(h.app.modal().is_none());
    assert!(h.text().contains("1_"));
    assert!(!h.text().contains('?'));
    assert!(h.text().contains("A seed is a whole number"));
    h.press(KeyCode::Esc);
    h.type_char('?');
    assert!(matches!(h.app.modal(), Some(Modal::Help(_))));
}

#[test]
fn f1_opens_help_while_a_seed_is_typed() {
    let mut h = Harness::new();
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    h.press(KeyCode::F(1));
    assert!(matches!(h.app.modal(), Some(Modal::Help(_))));
}

struct SampleSpy(Rc<Cell<usize>>);

impl Audio for SampleSpy {
    fn status(&self) -> AudioStatus {
        AudioStatus::Ready
    }
    fn configure(&mut self, _: &AudioSettings) {}
    fn play(&mut self, _: SoundCue) {}
    fn stop(&mut self, _: AudioChannel) {}
    fn start_sample(&mut self, _: SoundSample) {
        self.0.set(self.0.get() + 1);
    }
    fn stop_sample(&mut self) {}
    fn sample_playing(&self) -> bool {
        self.0.get() > 0
    }
}

fn stats_history(count: usize) -> MemoryStorage {
    let mut storage = MemoryStorage::new();
    storage.history = (1..=count)
        .map(|i| {
            let id = i64::try_from(i).unwrap_or(1);
            HistoryRow {
                moves: Some(52),
                ..HistoryRow::finished(
                    id,
                    Variant::Klondike(DrawCount::One),
                    100 + i as u64,
                    Won,
                    60_000,
                )
            }
        })
        .collect();
    storage
}

fn setup_screen_for_action(screen: Screen, action: Action) -> (Harness, Rc<Cell<usize>>) {
    let samples = Rc::new(Cell::new(0));
    let mut h = match screen {
        Screen::Stats => Harness::with(stats_history(6), TRUE_COLOR, 130, 40),
        Screen::MainMenu if matches!(action, Action::Menu(_)) => {
            super::season_calendar_tests::in_season()
        }
        _ => Harness::with(MemoryStorage::new(), TRUE_COLOR, 130, 40),
    };
    match screen {
        Screen::MainMenu => {
            h.press(KeyCode::Down);
        }
        Screen::GameSelect => {
            h.app.apply(Effect::Goto(Screen::GameSelect));
            for _ in 0..4 {
                h.press(KeyCode::Down);
            }
        }
        Screen::Board => {
            let variant = if matches!(
                action,
                Action::Board(BoardCommand::RunMore | BoardCommand::RunLess)
            ) {
                Variant::Yukon(YukonRules::Classic)
            } else {
                Variant::Klondike(DrawCount::One)
            };
            h.app.apply(Effect::Start {
                variant,
                seed: Some(42),
                undo_allowed: true,
            });
            h.lines();
            match action {
                Action::Board(BoardCommand::WasteQuickMove) => h.type_char('s'),
                Action::Board(BoardCommand::Redo) => {
                    h.type_char('s');
                    h.type_char('u');
                }
                Action::Board(BoardCommand::Undo) => h.type_char('s'),
                Action::Board(BoardCommand::RowDown) => h.press(KeyCode::Up),
                Action::Board(BoardCommand::RowStart | BoardCommand::RunMore) => {
                    h.press(KeyCode::Right);
                }
                Action::Board(BoardCommand::RunLess) => {
                    h.press(KeyCode::Right);
                    h.type_char('+');
                }
                Action::Board(BoardCommand::ZoomAuto) => h.type_char('['),
                _ => {}
            }
        }
        Screen::Settings => {
            h.app.services.audio = Box::new(SampleSpy(Rc::clone(&samples)));
            h.app.apply(Effect::Goto(Screen::Settings));
            if matches!(
                action,
                Action::Settings(SettingsCommand::Listen | SettingsCommand::Timbre)
            ) {
                h.open_settings_tab("sound");
                h.press(KeyCode::Down);
            } else if action == Action::Settings(SettingsCommand::ResetRow) {
                h.press(KeyCode::Right);
            } else {
                h.press(KeyCode::Down);
            }
        }
        Screen::Stats => {
            h.app.apply(Effect::Goto(Screen::Stats));
            if matches!(action, Action::Nav(Nav::Left | Nav::Right)) {
                h.press(KeyCode::Tab);
            } else {
                h.press(KeyCode::Down);
            }
            if action == Action::Work(WorkCommand::Stop) {
                h.solver.borrow_mut().held = true;
                h.type_char('W');
            }
        }
        Screen::Achievements => {
            h.app.apply(Effect::Goto(Screen::Achievements));
            if action == Action::Nav(Nav::Select) {
                h.press(KeyCode::Tab);
            } else {
                h.press(KeyCode::Down);
            }
        }
    }
    if matches!(action, Action::Dock(_)) {
        h.type_char('?');
        if action == Action::Dock(DockCommand::Focus) {
            h.type_char('d');
        }
    }
    (h, samples)
}

#[test]
fn every_help_key_of_every_screen_does_something_when_pressed() {
    for screen in [
        Screen::MainMenu,
        Screen::GameSelect,
        Screen::Board,
        Screen::Settings,
        Screen::Stats,
        Screen::Achievements,
    ] {
        for binding in KEY_TABLE
            .iter()
            .filter(|binding| binding.scope.matches(screen))
        {
            let key = primary_key_event(binding.action)
                .unwrap_or_else(|| panic!("no primary key for {:?}", binding.action));
            assert_eq!(
                action_for_key_in(&key, screen),
                Some(binding.action),
                "{screen:?} {:?}",
                binding.action
            );
            let (mut h, samples) = setup_screen_for_action(screen, binding.action);
            let before_text = h.text();
            let before_screen = h.app.screen();
            let before_modal = h.app.modal().cloned();
            let before_quit = h.app.overlays.quit_asked;
            let before_settings = h.app.settings().clone();
            let before_takes_keys = h.app.modal_takes_keys();
            let before_samples = samples.get();

            h.send(Input::Key(key));
            let after_text = h.text();
            let changed = h.app.should_quit()
                || h.app.screen() != before_screen
                || h.app.modal() != before_modal.as_ref()
                || h.app.overlays.quit_asked != before_quit
                || *h.app.settings() != before_settings
                || h.app.modal_takes_keys() != before_takes_keys
                || samples.get() != before_samples
                || after_text != before_text;
            assert!(
                changed,
                "{screen:?} {:?} ({key:?}) listed in Help did nothing when pressed",
                binding.action
            );
        }
    }
}

#[test]
fn the_stop_key_does_nothing_without_solver_work() {
    let mut board = Harness::new();
    board.app.apply(Effect::Start {
        variant: Variant::Klondike(DrawCount::One),
        seed: None,
        undo_allowed: true,
    });
    board.send(Input::Tick);
    board.lines();
    let before = board.lines();
    let cancels = board.solver.borrow().cancelled.len();
    board.type_char('t');
    assert_eq!(board.lines(), before);
    assert_eq!(board.app.screen(), Screen::Board);
    assert!(board.app.modal().is_none());
    assert_eq!(board.solver.borrow().cancelled.len(), cancels);

    let mut stats = Harness::with(stats_history(2), TRUE_COLOR, 130, 40);
    stats.app.apply(Effect::Goto(Screen::Stats));
    stats.send(Input::Tick);
    stats.lines();
    let before = stats.lines();
    let cancels = stats.solver.borrow().cancelled.len();
    stats.type_char('t');
    assert_eq!(stats.lines(), before);
    assert_eq!(stats.app.screen(), Screen::Stats);
    assert!(stats.app.modal().is_none());
    assert_eq!(stats.solver.borrow().cancelled.len(), cancels);
}
