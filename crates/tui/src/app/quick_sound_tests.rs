//! The Sound and Music rows of the quick options dialog seen from the application: both change
//! the settings at once for every game, keep the aids of the running game out of the saved
//! settings, and keep their remembered level while off, also across a restart.

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

use super::*;
use crate::action::Action;
use crate::audio::{AudioOptions, AudioSettings, SILENT};
use crate::i18n::{Locale, set_locale, t, tf};
use crate::input::{Input, primary_key};
use crate::layout::InterfaceSize;
use crate::settings::{Aid, AuraMode, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const SOUND: usize = Aid::ALL.len();
const MUSIC: usize = SOUND + 1;

fn game(settings: Settings, size: (u16, u16)) -> Harness {
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, size.0, size.1);
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(5),
        undo_allowed: true,
    });
    h.lines();
    h
}

fn dialog_focus(h: &Harness) -> Option<usize> {
    match h.app.modal() {
        Some(Modal::Quick(state)) => Some(state.focus),
        _ => None,
    }
}

fn open(h: &mut Harness) {
    h.type_char('o');
    assert!(dialog_focus(h).is_some(), "{}", h.text());
}

fn focus(h: &mut Harness, index: usize) {
    for _ in 0..index {
        h.press(KeyCode::Down);
    }
    assert_eq!(dialog_focus(h), Some(index));
}

fn saved(h: &Harness) -> Option<Settings> {
    h.storage.borrow().settings.clone()
}

fn configured(h: &Harness) -> Option<AudioSettings> {
    h.audio.borrow().configured.last().cloned()
}

fn mouse(h: &mut Harness, kind: MouseEventKind, column: u16, row: u16) {
    h.send(Input::Mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }));
}

fn down_at(h: &mut Harness, column: u16, row: u16) {
    mouse(h, MouseEventKind::Down(MouseButton::Left), column, row);
}

fn drag_to(h: &mut Harness, column: u16, row: u16) {
    mouse(h, MouseEventKind::Drag(MouseButton::Left), column, row);
}

fn up_at(h: &mut Harness, column: u16, row: u16) {
    mouse(h, MouseEventKind::Up(MouseButton::Left), column, row);
}

fn track_ends(h: &mut Harness, label_key: &str) -> (u16, u16, u16) {
    let label = t(label_key).into_owned();
    let (_, row) = h.find(&label).expect("sound row");
    let lines = h.lines();
    let line = &lines[usize::from(row)];
    let start = line.find('[').expect("track");
    let end = line.find(']').expect("track");
    let left = u16::try_from(line[..start].chars().count()).expect("columns") + 1;
    let right = u16::try_from(line[..end].chars().count()).expect("columns") - 1;
    (left, right, row)
}

#[test]
fn sound_off_saves_at_once_and_left_or_right_switches_on_at_remembered_level() {
    let mut h = game(Settings::default(), (100, 30));
    open(&mut h);
    let playing = configured(&h).expect("audio configured");
    focus(&mut h, SOUND);
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 70);
    assert_eq!(
        configured(&h).map(|s| s.audio),
        Some(AudioOptions {
            enabled: false,
            master: SILENT,
            ..playing.audio
        })
    );
    h.press(KeyCode::Right);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 70);
    h.press(KeyCode::Char(' '));
    assert!(!h.app.settings().audio.enabled);
    h.press(KeyCode::Left);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 70);
}

#[test]
fn music_row_toggles_steps_and_keeps_remembered_level_when_off() {
    let mut h = game(Settings::default(), (100, 30));
    open(&mut h);
    focus(&mut h, MUSIC);
    assert!(!h.app.settings().audio.music.enabled);
    assert_eq!(h.app.settings().audio.music.level, 100);
    h.press(KeyCode::Left);
    assert!(h.app.settings().audio.music.enabled);
    assert_eq!(h.app.settings().audio.music.level, 100);
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().audio.music.level, 95);
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().audio.music.enabled);
    assert_eq!(h.app.settings().audio.music.level, 95);
    let music_line = h
        .lines()
        .into_iter()
        .find(|line| line.contains(&*t("settings.row.music_enabled")))
        .expect("music line");
    assert!(
        music_line.contains("Off  [░░░░░░░░░░░░░░░░░░░░░]  95%"),
        "{music_line}"
    );
}

#[test]
fn the_level_returns_after_closing_the_window_and_a_restart() {
    let mut h = game(Settings::default(), (100, 30));
    open(&mut h);
    focus(&mut h, SOUND);
    h.press(KeyCode::Left);
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 65);
    h.press(KeyCode::Esc);
    let stored = saved(&h).expect("saved settings");

    let mut restarted = game(stored, (100, 30));
    open(&mut restarted);
    let sound_line = restarted
        .lines()
        .into_iter()
        .find(|line| line.contains(&*t("board.options.sound")))
        .expect("sound line");
    assert!(
        sound_line.contains("Off  [░░░░░░░░░░░░░░░░░░░░░]  65%"),
        "{sound_line}"
    );
    focus(&mut restarted, SOUND);
    restarted.press(KeyCode::Enter);
    assert!(restarted.app.settings().audio.enabled);
    assert_eq!(restarted.app.settings().audio.master, 65);
    assert_eq!(configured(&restarted).map(|s| s.audio.master), Some(65));
}

#[test]
fn home_end_and_track_clicks_switch_on_also_at_zero_and_digits_do_not_open_typing() {
    let mut h = game(Settings::default(), (100, 30));
    open(&mut h);
    focus(&mut h, SOUND);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Home);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, SILENT);
    h.press(KeyCode::End);
    assert_eq!(h.app.settings().audio.master, 100);

    h.type_char('5');
    assert!(!h.text().contains("[5_]"));
    assert_eq!(h.app.settings().audio.master, 100);
    let (pct_col, pct_row) = h.find("100%").expect("percentage");
    h.click(pct_col, pct_row);
    assert!(!h.text().contains("[100_]"));
    assert!(h.app.settings().audio.enabled);

    h.press(KeyCode::Enter);
    assert!(!h.app.settings().audio.enabled);
    let (left_col, right_col, row) = track_ends(&mut h, "board.options.sound");
    down_at(&mut h, left_col, row);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, SILENT);
    drag_to(&mut h, right_col, row);
    up_at(&mut h, right_col, row);
    assert_eq!(h.app.settings().audio.master, 100);
}

#[test]
fn label_click_toggles_and_same_step_drag_writes_nothing() {
    let mut h = game(Settings::default(), (100, 30));
    open(&mut h);
    let (col, row) = h.find(&t("board.options.sound")).expect("sound");
    h.click(col, row);
    assert!(!h.app.settings().audio.enabled);

    let (left_col, _, row) = track_ends(&mut h, "board.options.sound");
    down_at(&mut h, left_col, row);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, SILENT);

    h.storage.borrow_mut().settings = None;
    drag_to(&mut h, left_col, row);
    assert_eq!(h.storage.borrow().settings, None);
    up_at(&mut h, left_col, row);
    assert_eq!(h.storage.borrow().settings, None);
}

#[test]
fn a_sound_change_keeps_the_aids_of_the_running_game_out_of_the_saved_settings() {
    let mut h = game(Settings::default(), (100, 30));
    open(&mut h);
    h.press(KeyCode::Enter);
    let running = h.app.aids();
    assert_eq!(running.aura, AuraMode::FocusOnly);
    focus(&mut h, MUSIC);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().audio.music.level, 95);
    assert_eq!(h.app.aids(), running);
    assert_eq!(h.app.settings().aids(), Settings::default().aids());
    let stored = saved(&h).expect("saved settings");
    assert_eq!(stored.aids(), Settings::default().aids());
    assert_eq!(stored.audio.music.level, 95);
}

#[test]
fn quick_options_fit_100_by_30_in_every_locale_and_interface_size_and_ascii_works() {
    for locale in Locale::ALL {
        set_locale(locale);
        let close = tf(
            "help.rules.close",
            &[("key", &primary_key(Action::Back).unwrap_or_default())],
        );
        for size in InterfaceSize::ALL {
            let settings = Settings {
                locale,
                interface_size: size,
                ..Settings::default()
            };
            let mut h = game(settings, (100, 30));
            open(&mut h);
            let lines = h.lines();
            assert!(lines.len() <= 30, "{locale:?} {size:?}");
            assert!(
                lines.iter().all(|line| line.chars().count() <= 100),
                "{locale:?} {size:?}"
            );
            let text = lines.join("\n");
            assert!(
                text.contains(&*t("board.options.sound")),
                "{locale:?} {size:?}"
            );
            assert!(
                text.contains(&*t("settings.row.music_enabled")),
                "{locale:?} {size:?}"
            );
            assert!(text.contains("]  70%"), "{locale:?} {size:?}");
            assert!(text.contains(&close), "{locale:?} {size:?}");
        }
    }
    set_locale(Locale::EnUs);
    let mut ascii = Harness::with(MemoryStorage::default(), PLAIN, 100, 30);
    ascii.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(5),
        undo_allowed: true,
    });
    open(&mut ascii);
    let text = ascii.text();
    assert!(text.contains(":::::::::::::::::::::"), "{text}");
    assert!(text.is_ascii(), "{text}");
}
