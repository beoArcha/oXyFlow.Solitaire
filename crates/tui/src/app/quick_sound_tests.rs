//! The sound rows of the quick options dialog seen from the application: the switch and the volume
//! change the settings at once for every game, keep the aids of the running game out of the saved
//! settings, and the remembered level survives closing the dialog.

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

use super::*;
use crate::action::Action;
use crate::audio::AudioOptions;
use crate::i18n::{t, tf};
use crate::input::{Input, primary_key};
use crate::layout::InterfaceSize;
use crate::settings::{Aid, AuraMode, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const SOUND: usize = Aid::ALL.len();
const VOLUME: usize = SOUND + 1;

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

fn saved_master(h: &Harness) -> Option<u8> {
    h.storage
        .borrow()
        .settings
        .as_ref()
        .map(|settings| settings.audio.master)
}

fn configured_master(h: &Harness) -> Option<u8> {
    h.audio
        .borrow()
        .configured
        .last()
        .map(|settings| settings.audio.master)
}

fn zero_volume() -> Settings {
    Settings {
        audio: AudioOptions {
            master: 0,
            ..AudioOptions::default()
        },
        ..Settings::default()
    }
}

fn send_mouse(h: &mut Harness, kind: MouseEventKind, column: u16, row: u16) {
    h.send(Input::Mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }));
}

fn left(button: MouseButton) -> MouseEventKind {
    MouseEventKind::Down(button)
}

fn drag() -> MouseEventKind {
    MouseEventKind::Drag(MouseButton::Left)
}

fn up() -> MouseEventKind {
    MouseEventKind::Up(MouseButton::Left)
}

fn track_ends(h: &mut Harness) -> (u16, u16, u16) {
    let label = t("settings.row.master").into_owned();
    let (_, row) = h.find(&label).expect("volume row");
    let lines = h.lines();
    let line = &lines[usize::from(row)];
    let start = line.find('[').expect("slider track");
    let end = line.find(']').expect("slider track");
    let left = u16::try_from(line[..start].chars().count()).expect("columns") + 1;
    let right = u16::try_from(line[..end].chars().count()).expect("columns") - 1;
    (left, right, row)
}

#[test]
fn sound_off_by_keyboard_saves_at_once_and_switching_on_restores_the_level() {
    let mut h = game(Settings::default(), (100, 30));
    open(&mut h);
    focus(&mut h, SOUND);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().audio.master, 0);
    assert_eq!(saved_master(&h), Some(0));
    assert_eq!(configured_master(&h), Some(0));
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().audio.master, 70);
    assert_eq!(saved_master(&h), Some(70));
    assert_eq!(configured_master(&h), Some(70));
}

#[test]
fn the_level_returns_after_closing_and_reopening_the_window() {
    let mut h = game(Settings::default(), (100, 30));
    open(&mut h);
    focus(&mut h, SOUND);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().audio.master, 0);
    h.press(KeyCode::Esc);
    open(&mut h);
    focus(&mut h, SOUND);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().audio.master, 70);
}

#[test]
fn a_saved_zero_volume_switches_on_to_the_default_level() {
    let mut h = game(zero_volume(), (100, 30));
    open(&mut h);
    let text = h.text();
    assert!(
        text.contains(&t("settings.value.off").into_owned()),
        "{text}"
    );
    focus(&mut h, SOUND);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().audio.master, 70);
}

#[test]
fn the_volume_follows_the_arrows_and_reaching_zero_shows_the_sound_off() {
    let mut h = game(Settings::default(), (100, 30));
    open(&mut h);
    focus(&mut h, VOLUME);
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().audio.master, 75);
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().audio.master, 70);
    h.press(KeyCode::Home);
    assert_eq!(h.app.settings().audio.master, 0);
    let text = h.text();
    assert!(
        text.contains(&t("settings.value.off").into_owned()),
        "{text}"
    );
    h.press(KeyCode::Up);
    assert_eq!(dialog_focus(&h), Some(SOUND));
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().audio.master, 70);
    h.press(KeyCode::Down);
    h.press(KeyCode::End);
    assert_eq!(h.app.settings().audio.master, 100);
}

#[test]
fn stepping_or_dragging_down_to_zero_keeps_the_earlier_level_for_switching_on() {
    let mut h = game(Settings::default(), (100, 30));
    open(&mut h);
    focus(&mut h, VOLUME);
    for _ in 0..14 {
        h.press(KeyCode::Left);
    }
    assert_eq!(h.app.settings().audio.master, 0);
    h.press(KeyCode::Up);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().audio.master, 70);

    let (left_column, right_column, row) = track_ends(&mut h);
    send_mouse(&mut h, left(MouseButton::Left), right_column, row);
    for column in (left_column..right_column).rev() {
        send_mouse(&mut h, drag(), column, row);
    }
    send_mouse(&mut h, up(), left_column, row);
    assert_eq!(h.app.settings().audio.master, 0);
    h.press(KeyCode::Up);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().audio.master, 70);
}

#[test]
fn switching_off_remembers_the_level_set_by_the_slider() {
    let mut h = game(Settings::default(), (100, 30));
    open(&mut h);
    focus(&mut h, VOLUME);
    h.press(KeyCode::Left);
    h.press(KeyCode::Up);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().audio.master, 0);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().audio.master, 65);
}

#[test]
fn enter_on_the_volume_row_keeps_the_window_open() {
    let mut h = game(Settings::default(), (100, 30));
    open(&mut h);
    focus(&mut h, VOLUME);
    h.press(KeyCode::Enter);
    assert_eq!(dialog_focus(&h), Some(VOLUME));
    assert_eq!(h.app.settings().audio.master, 70);
}

#[test]
fn a_click_toggles_the_sound_and_a_drag_moves_the_volume_until_the_release() {
    let mut h = game(Settings::default(), (100, 30));
    open(&mut h);
    let sound = t("board.options.sound").into_owned();
    let (column, row) = h.find(&sound).expect("sound row");
    h.click(column + 1, row);
    assert_eq!(h.app.settings().audio.master, 0);
    assert_eq!(dialog_focus(&h), Some(SOUND));

    let (left_column, right_column, volume_row) = track_ends(&mut h);
    send_mouse(&mut h, left(MouseButton::Left), left_column, volume_row);
    assert_eq!(h.app.settings().audio.master, 0);
    send_mouse(&mut h, drag(), right_column, volume_row);
    assert_eq!(h.app.settings().audio.master, 100);
    let middle = left_column + (right_column - left_column) / 2;
    let away = volume_row.saturating_sub(4);
    send_mouse(&mut h, drag(), middle, away);
    let dragged = h.app.settings().audio.master;
    assert!(dragged > 0 && dragged < 100, "{dragged}");
    send_mouse(&mut h, up(), middle, away);
    send_mouse(&mut h, drag(), left_column, volume_row);
    assert_eq!(h.app.settings().audio.master, dragged);
}

#[test]
fn a_sound_change_keeps_the_aids_of_the_running_game_out_of_the_saved_settings() {
    let mut h = game(Settings::default(), (100, 30));
    open(&mut h);
    h.press(KeyCode::Enter);
    let running = h.app.aids();
    assert_eq!(running.aura, AuraMode::FocusOnly);
    focus(&mut h, VOLUME);
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().audio.master, 75);
    assert_eq!(h.app.aids(), running);
    assert_eq!(h.app.settings().aids(), Settings::default().aids());
    let saved = h.storage.borrow().settings.clone().expect("saved settings");
    assert_eq!(saved.aids(), Settings::default().aids());
    assert_eq!(saved.audio.master, 75);
}

#[test]
fn the_window_with_both_buttons_fits_at_100_by_30_for_every_interface_size() {
    let close = tf(
        "help.rules.close",
        &[("key", &primary_key(Action::Back).unwrap_or_default())],
    );
    let needles = [
        t("board.options.title").into_owned(),
        t("board.options.sound").into_owned(),
        t("settings.row.master").into_owned(),
        t("board.options.save").into_owned(),
        close,
    ];
    for size in InterfaceSize::ALL {
        let settings = Settings {
            interface_size: size,
            ..Settings::default()
        };
        let mut h = game(settings, (100, 30));
        open(&mut h);
        let text = h.text();
        for needle in &needles {
            assert!(text.contains(needle), "{size:?}: {needle}\n{text}");
        }
        assert!(
            text.contains(&t("board.options.note").into_owned()),
            "{size:?}"
        );
    }
}
