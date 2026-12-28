//! Menu sounds seen from the application: one cue per input that moves the focus or activates a
//! row, a button, a value or a dialog, and none for inputs that change nothing or reach the board.

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use super::*;
use crate::audio::{AudioChannel, SoundCue};
use crate::dialog::DialogRequest;
use crate::i18n::t;
use crate::input::Input;
use crate::screens::Effect;
use crate::test_support::Harness;
use crate::widgets::overlay::TextDialog;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const MENU_ITEM_STEPS: usize = 4;
const MENU_LAST_ITEM_STEPS: usize = 7;
const QUICK_ROWS_UPPER_BOUND: usize = 30;

pub(super) fn cues_of(h: &mut Harness, step: impl FnOnce(&mut Harness)) -> Vec<SoundCue> {
    h.audio.borrow_mut().cues.clear();
    step(h);
    h.audio.borrow().cues.clone()
}

pub(super) fn key(h: &mut Harness, code: KeyCode) -> Vec<SoundCue> {
    cues_of(h, |h| h.press(code))
}

pub(super) fn mouse(h: &mut Harness, kind: MouseEventKind, column: u16, row: u16) -> Vec<SoundCue> {
    cues_of(h, |h| {
        h.send(Input::Mouse(MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        }));
    })
}

pub(super) fn click_label(h: &mut Harness, label: &str) -> Vec<SoundCue> {
    let (column, row) = h.find(label).expect("label on screen");
    mouse(h, MouseEventKind::Down(MouseButton::Left), column, row)
}

pub(super) fn playing() -> Harness {
    let mut h = Harness::new();
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(5),
        undo_allowed: true,
    });
    h.lines();
    h
}

fn main_menu_at_settings() -> Harness {
    let mut h = Harness::new();
    for _ in 0..MENU_ITEM_STEPS {
        h.press(KeyCode::Down);
    }
    h
}

pub(super) fn settings_screen() -> Harness {
    let mut h = main_menu_at_settings();
    assert_eq!(key(&mut h, KeyCode::Enter), [SoundCue::MenuOpen]);
    h
}

#[test]
fn both_menu_cues_belong_to_the_effects_channel() {
    assert_eq!(SoundCue::MenuMove.channel(), AudioChannel::Effects);
    assert_eq!(SoundCue::MenuSelect.channel(), AudioChannel::Effects);
}

#[test]
fn main_menu_arrows_move_the_focus_one_row_at_a_time_and_wrap_at_the_end() {
    let mut h = Harness::new();
    for _ in 0..=MENU_LAST_ITEM_STEPS {
        assert_eq!(key(&mut h, KeyCode::Down), [SoundCue::MenuMove]);
    }
}

#[test]
fn enter_on_a_main_menu_row_opens_it_with_one_cue() {
    let mut h = main_menu_at_settings();
    assert_eq!(key(&mut h, KeyCode::Enter), [SoundCue::MenuOpen]);
    assert_eq!(h.app.screen(), Screen::Settings);
}

#[test]
fn a_click_on_another_row_plays_only_the_open() {
    let mut h = Harness::new();
    assert_eq!(
        click_label(&mut h, &t("common.menu.settings")),
        [SoundCue::MenuOpen]
    );
    assert_eq!(h.app.screen(), Screen::Settings);
}

#[test]
fn inputs_that_change_nothing_play_nothing() {
    let mut h = Harness::new();
    let release = KeyEvent::new_with_kind(KeyCode::Down, KeyModifiers::NONE, KeyEventKind::Release);
    assert_eq!(cues_of(&mut h, |h| h.send(Input::Key(release))), []);
    assert_eq!(mouse(&mut h, MouseEventKind::Moved, 3, 30), []);
    assert_eq!(
        mouse(&mut h, MouseEventKind::Down(MouseButton::Left), 119, 39),
        []
    );
    assert_eq!(key(&mut h, KeyCode::Char('z')), []);
}

#[test]
fn settings_moves_tabs_and_changes_values_with_one_cue_each() {
    let mut h = settings_screen();
    assert_eq!(key(&mut h, KeyCode::Down), [SoundCue::MenuMove]);
    assert_eq!(key(&mut h, KeyCode::Up), [SoundCue::MenuMove]);
    assert_eq!(
        key(&mut h, KeyCode::Right),
        [SoundCue::MenuStep(AudioChannel::Effects)]
    );
    assert_eq!(key(&mut h, KeyCode::Tab), [SoundCue::MenuOpen]);
    assert_eq!(key(&mut h, KeyCode::Left), [SoundCue::MenuToggle]);
}

#[test]
fn a_value_at_its_limit_and_a_help_scroll_at_its_end_play_nothing() {
    let mut h = playing();
    h.type_char('o');
    assert_eq!(
        key(&mut h, KeyCode::Home),
        [SoundCue::MenuStep(AudioChannel::Effects)]
    );
    assert_eq!(key(&mut h, KeyCode::Left), []);
    h.press(KeyCode::Esc);
    h.app.apply(Effect::Open(DialogRequest::Help));
    for _ in 0..QUICK_ROWS_UPPER_BOUND {
        h.press(KeyCode::PageDown);
    }
    assert_eq!(key(&mut h, KeyCode::PageDown), []);
}

#[test]
fn statistics_opens_with_one_cue_and_an_empty_list_plays_nothing() {
    let mut h = Harness::new();
    for _ in 0..2 {
        h.press(KeyCode::Down);
    }
    assert_eq!(key(&mut h, KeyCode::Enter), [SoundCue::MenuOpen]);
    assert_eq!(h.app.screen(), Screen::Stats);
    assert_eq!(key(&mut h, KeyCode::Down), []);
    assert_eq!(key(&mut h, KeyCode::Tab), [SoundCue::MenuMove]);
}

#[test]
fn game_selection_moves_toggles_and_starts_a_game_with_one_cue_each() {
    let mut h = Harness::new();
    assert_eq!(key(&mut h, KeyCode::Enter), [SoundCue::MenuOpen]);
    assert_eq!(h.app.screen(), Screen::GameSelect);
    assert_eq!(key(&mut h, KeyCode::Down), [SoundCue::MenuMove]);
    assert_eq!(key(&mut h, KeyCode::Char('u')), [SoundCue::MenuToggle]);
    assert_eq!(key(&mut h, KeyCode::Enter), [SoundCue::MenuSelect]);
    assert_eq!(h.app.screen(), Screen::Board);
}

#[test]
fn quick_options_open_silently_from_the_board_and_then_follow_the_menu_rules() {
    let mut h = playing();
    assert_eq!(key(&mut h, KeyCode::Char('o')), []);
    assert!(matches!(h.app.modal(), Some(Modal::Quick(_))));
    assert_eq!(key(&mut h, KeyCode::Down), [SoundCue::MenuMove]);
    assert_eq!(key(&mut h, KeyCode::Up), [SoundCue::MenuMove]);
    assert_eq!(key(&mut h, KeyCode::Enter), [SoundCue::MenuToggle]);
}

#[test]
fn a_drag_on_the_quick_sound_track_plays_once_per_changed_step() {
    let mut h = playing();
    h.type_char('o');
    let (_, row) = h.find(&t("settings.row.master")).expect("sound row");
    let line = h.lines().remove(usize::from(row));
    let start = line.find('[').expect("track");
    let left = u16::try_from(line[..start].chars().count()).expect("column") + 1;
    let end = line.find(']').expect("track");
    let right = u16::try_from(line[..end].chars().count()).expect("column") - 1;
    assert_eq!(
        mouse(&mut h, MouseEventKind::Down(MouseButton::Left), left, row),
        [SoundCue::MenuStep(AudioChannel::Effects)]
    );
    assert_eq!(
        mouse(&mut h, MouseEventKind::Drag(MouseButton::Left), left, row),
        []
    );
    assert_eq!(
        mouse(&mut h, MouseEventKind::Drag(MouseButton::Left), right, row),
        [SoundCue::MenuStep(AudioChannel::Effects)]
    );
    assert_eq!(
        mouse(&mut h, MouseEventKind::Drag(MouseButton::Left), right, row),
        []
    );
}

#[test]
fn a_confirmation_moves_its_buttons_and_closes_with_a_back() {
    let mut h = playing();
    h.app.apply(Effect::Open(DialogRequest::confirm(
        "board.confirm.quit",
        Effect::None,
    )));
    assert_eq!(key(&mut h, KeyCode::Left), [SoundCue::MenuMove]);
    assert_eq!(key(&mut h, KeyCode::Right), [SoundCue::MenuMove]);
    assert_eq!(key(&mut h, KeyCode::Esc), [SoundCue::MenuBack]);
    assert!(h.app.modal().is_none());
}

#[test]
fn board_moves_and_opening_the_pause_dialog_play_no_menu_cue() {
    let mut h = playing();
    h.type_char('s');
    assert_eq!(key(&mut h, KeyCode::Down), []);
    assert_eq!(key(&mut h, KeyCode::Right), []);
    assert_eq!(key(&mut h, KeyCode::Char('p')), []);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Text(TextDialog::Pause { .. }))
    ));
    assert_eq!(key(&mut h, KeyCode::Down), [SoundCue::MenuMove]);
    assert_eq!(key(&mut h, KeyCode::Enter), [SoundCue::MenuOpen]);
}

#[test]
fn scrolling_the_help_window_plays_nothing() {
    let mut h = Harness::new();
    h.app.apply(Effect::Open(DialogRequest::Help));
    assert_eq!(key(&mut h, KeyCode::Down), []);
    assert_eq!(key(&mut h, KeyCode::PageDown), []);
}

#[test]
fn the_language_selector_and_the_banner_buttons_move_one_cue_each() {
    let mut h = Harness::new();
    assert_eq!(key(&mut h, KeyCode::Up), [SoundCue::MenuMove]);
    assert_eq!(key(&mut h, KeyCode::Down), [SoundCue::MenuMove]);
    assert_eq!(key(&mut h, KeyCode::Left), [SoundCue::MenuMove]);
    assert_eq!(key(&mut h, KeyCode::Right), [SoundCue::MenuMove]);
}

#[test]
fn the_language_list_opens_and_closes_with_its_cues_and_its_rows_move_with_a_move() {
    let mut h = Harness::new();
    assert_eq!(key(&mut h, KeyCode::Up), [SoundCue::MenuMove]);
    assert_eq!(key(&mut h, KeyCode::Enter), [SoundCue::MenuOpen]);
    assert_eq!(key(&mut h, KeyCode::Down), [SoundCue::MenuMove]);
    assert_eq!(key(&mut h, KeyCode::Esc), [SoundCue::MenuBack]);
}

#[test]
fn statistics_buttons_move_one_cue_each() {
    let mut h = Harness::new();
    for _ in 0..2 {
        h.press(KeyCode::Down);
    }
    assert_eq!(key(&mut h, KeyCode::Enter), [SoundCue::MenuOpen]);
    assert_eq!(key(&mut h, KeyCode::Tab), [SoundCue::MenuMove]);
    assert_eq!(key(&mut h, KeyCode::Tab), [SoundCue::MenuMove]);
    assert_eq!(key(&mut h, KeyCode::BackTab), [SoundCue::MenuMove]);
}

#[test]
fn the_seed_pages_open_with_an_open_and_their_stops_move_with_a_move() {
    let mut h = Harness::new();
    h.press(KeyCode::Down);
    assert_eq!(key(&mut h, KeyCode::Enter), [SoundCue::MenuOpen]);
    assert_eq!(key(&mut h, KeyCode::Tab), [SoundCue::MenuMove]);
    assert_eq!(key(&mut h, KeyCode::Tab), [SoundCue::MenuMove]);
}
