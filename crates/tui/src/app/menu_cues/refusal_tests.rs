//! Refused inputs: each plays `MenuUnavailable` once, on the screen or dialog that refused it.

use ratatui::crossterm::event::{KeyEvent, KeyModifiers, MouseButton, MouseEventKind};

use super::super::menu_cues_tests::{click_label, cues_of, key, mouse, playing, settings_screen};
use super::*;
use crate::action::{BoardCommand, BoardInput};
use crate::app::{ConsoleFont, DisplayDeps, FontStep, Zone};
use crate::dialog::DialogRequest;
use crate::i18n::t;
use crate::screens::Effect;
use crate::screens::stats::StatsScreen;
use crate::settings::DockSide;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};
use crate::widgets::moves::MoveEntry;
use crate::widgets::overlay::{MovesWindow, WinState};
use ratatui::crossterm::event::KeyCode;

const STATISTICS_STEPS: usize = 2;
const SEED_STEPS: usize = 1;
const ACTIVE_ENTRY: &str = "Active entry";
const INACTIVE_ENTRY: &str = "Inactive entry";

struct ObeyingFont;

impl ConsoleFont for ObeyingFont {
    fn step(&mut self, _step: FontStep) -> bool {
        true
    }
}

fn menu_item(h: &mut Harness, steps: usize) {
    for _ in 0..steps {
        h.press(KeyCode::Down);
    }
    h.press(KeyCode::Enter);
}

fn with_docked_help(steps: usize) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            help_dock: DockSide::Right,
            ..Settings::default()
        }),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 160, 50);
    menu_item(&mut h, steps);
    h.app.apply(Effect::Open(DialogRequest::Help));
    h.lines();
    assert!(!h.app.modal_takes_keys());
    h
}

fn open_empty_played_list(h: &mut Harness) -> Vec<SoundCue> {
    h.press(KeyCode::Enter);
    h.press(KeyCode::Down);
    key(h, KeyCode::Enter)
}

fn moves_window() -> Harness {
    let entry = |label: &str, action, active| MoveEntry {
        action,
        label: label.to_owned(),
        key: String::new(),
        active,
        reason: None,
    };
    let mut h = playing();
    h.app.open_modal(Modal::Moves(MovesWindow::new(vec![
        entry(ACTIVE_ENTRY, BoardInput::Command(BoardCommand::Stock), true),
        entry(
            INACTIVE_ENTRY,
            BoardInput::Command(BoardCommand::Undo),
            false,
        ),
    ])));
    h
}

fn win_without_sound() -> Harness {
    let mut h = playing();
    h.app.apply(Effect::Open(DialogRequest::Win));
    if let Some(Modal::Win(dialog)) = &mut h.app.modal {
        let win = &mut dialog.win;
        *win = WinState {
            audio_status: win.audio_status,
            ..WinState::default()
        };
    }
    h
}

#[test]
fn a_screen_beside_a_docked_window_is_heard_when_it_refuses() {
    let mut h = with_docked_help(STATISTICS_STEPS);
    assert_eq!(key(&mut h, KeyCode::Char('w')), [SoundCue::MenuUnavailable]);
    assert_eq!(key(&mut h, KeyCode::F(6)), []);
    assert_eq!(key(&mut h, KeyCode::PageDown), []);

    let mut h = with_docked_help(SEED_STEPS);
    assert_eq!(open_empty_played_list(&mut h), [SoundCue::MenuUnavailable]);
}

#[test]
fn a_click_beside_a_docked_window_is_heard_when_the_screen_refuses_it() {
    let mut h = with_docked_help(SEED_STEPS);
    open_empty_played_list(&mut h);
    let played = t("menu.seed.played");
    assert_eq!(click_label(&mut h, &played), [SoundCue::MenuUnavailable]);
    h.press(KeyCode::F(6));
    assert!(h.app.modal_takes_keys());
    let cues = click_label(&mut h, &played);
    assert_eq!(cues.len(), 1, "{cues:?}");
    assert!(!h.app.modal_takes_keys());
    assert_eq!(key(&mut h, KeyCode::Char('z')), []);
}

#[test]
fn a_new_history_forgets_an_old_refusal() {
    let mut stats = StatsScreen::new(Zone::Utc, oxysol_core::Catalog::STANDARD);
    let key = KeyEvent::new(KeyCode::Char('w'), KeyModifiers::NONE);
    stats.handle(&key, None);
    stats.show(Vec::new());
    assert!(!stats.take_refused());
}

#[test]
fn a_refusal_of_the_seed_screen_is_heard_once() {
    let display = DisplayDeps {
        font: Box::new(ObeyingFont),
        ..DisplayDeps::none()
    };
    let mut h = Harness::with_display(MemoryStorage::new(), display);
    menu_item(&mut h, SEED_STEPS);
    assert_eq!(open_empty_played_list(&mut h), [SoundCue::MenuUnavailable]);
    let larger = KeyEvent::new(KeyCode::Char('+'), KeyModifiers::CONTROL);
    assert_eq!(cues_of(&mut h, |h| h.send(Input::Key(larger))), []);
    assert!(h.find(&t("menu.seed.played_none")).is_some());

    let (column, row) = h.find(&t("menu.seed.played")).expect("option");
    let press = MouseEventKind::Down(MouseButton::Left);
    let release = MouseEventKind::Up(MouseButton::Left);
    assert_eq!(
        mouse(&mut h, press, column, row),
        [SoundCue::MenuUnavailable]
    );
    assert_eq!(mouse(&mut h, release, column, row), []);
}

#[test]
fn the_moves_window_selects_refuses_and_goes_back() {
    let mut h = moves_window();
    assert_eq!(key(&mut h, KeyCode::Down), [SoundCue::MenuMove]);
    assert_eq!(key(&mut h, KeyCode::Enter), [SoundCue::MenuUnavailable]);
    assert_eq!(
        click_label(&mut h, INACTIVE_ENTRY),
        [SoundCue::MenuUnavailable]
    );
    assert_eq!(key(&mut h, KeyCode::Esc), [SoundCue::MenuBack]);

    let mut h = moves_window();
    let cues = key(&mut h, KeyCode::Enter);
    assert_eq!(cues.first(), Some(&SoundCue::MenuSelect));
    let mut h = moves_window();
    let cues = click_label(&mut h, ACTIVE_ENTRY);
    assert_eq!(cues.first(), Some(&SoundCue::MenuSelect));
}

#[test]
fn the_last_genre_cannot_be_switched_off() {
    let mut h = settings_screen();
    let mut settings = h.app.settings().clone();
    settings.audio.game_music.enabled = true;
    settings.audio.genres.jazz = true;
    settings.audio.genres.pop = false;
    settings.audio.genres.electro = false;
    settings.audio.genres.calm = false;
    h.app.apply(Effect::Apply(settings));
    click_label(&mut h, &t("settings.tab.sound"));
    let jazz = t("audio.genre.jazz");
    click_label(&mut h, &jazz);
    assert_eq!(key(&mut h, KeyCode::Enter), [SoundCue::MenuUnavailable]);
    let (_, row) = h.find(&jazz).expect("jazz row");
    let line = h.lines().swap_remove(usize::from(row));
    let on = line.rfind("On").expect("jazz value");
    let col = u16::try_from(on).unwrap_or_default();
    assert_eq!(
        mouse(&mut h, MouseEventKind::Down(MouseButton::Left), col, row),
        [SoundCue::MenuUnavailable]
    );
    assert!(h.app.settings().audio.genres.jazz);
}

#[test]
fn a_click_on_the_blocked_music_row_of_the_quick_options_is_unavailable() {
    let mut h = playing();
    let mut settings = h.app.settings().clone();
    settings.audio.enabled = false;
    h.app.apply(Effect::Apply(settings));
    h.type_char('o');
    let music = t("settings.row.music_enabled");
    assert_eq!(click_label(&mut h, &music), [SoundCue::MenuUnavailable]);
}

#[test]
fn the_win_dialog_without_sound_has_no_sound_controls_to_refuse() {
    let mut h = win_without_sound();
    for code in ['x', 'X', '+', '-'] {
        assert!(
            key(&mut h, KeyCode::Char(code)).is_empty(),
            "{code} does nothing without sound"
        );
    }
    for label in [
        "common.dialog.win_mute_now_plain",
        "common.dialog.win_mute_always_plain",
        "settings.row.win_enabled",
    ] {
        assert!(h.find(&t(label)).is_none(), "{label} is not drawn");
    }
    assert!(h.find(&t("common.dialog.win_sound_off")).is_some());
}
