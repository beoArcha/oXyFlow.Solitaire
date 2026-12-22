use std::time::Instant;

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind};

use super::LintCode;
use crate::app::Zone;
use crate::audio::AudioStatus;
use crate::headless::trace::TraceRole;
use crate::headless::{Headless, HeadlessConfig};
use crate::i18n::Locale;
use crate::input::Input;
use crate::test_support::{TEST_VERSION, TRUE_COLOR, sound_styles};

fn config(cols: u16, rows: u16) -> HeadlessConfig {
    HeadlessConfig {
        cols,
        rows,
        caps: TRUE_COLOR,
        settings: None,
        saved: None,
        audio_status: AudioStatus::NotBuilt,
        start_seed: None,
        start_game: None,
        start_locale: None,
        seed_start: 12345,
        celebration_seed: 1,
        sound_styles: sound_styles(),
        version: TEST_VERSION,
        zone: Zone::Utc,
        base_time: Some(Instant::now()),
    }
}

fn key(code: KeyCode) -> Input {
    Input::Key(KeyEvent::new(code, KeyModifiers::NONE))
}

fn char_key(c: char) -> Input {
    key(KeyCode::Char(c))
}

fn hover(column: u16, row: u16) -> Input {
    Input::Mouse(MouseEvent {
        kind: MouseEventKind::Moved,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    })
}

fn has_code(headless: &Headless, code: LintCode) -> bool {
    headless
        .warnings()
        .iter()
        .any(|warning| warning.code == code)
}

#[test]
fn reference_o69_help_tabs_switch_without_modal_geometry_jump() {
    let mut headless = Headless::new(config(100, 30)).unwrap();
    headless.step(char_key('?')).unwrap();
    assert!(headless.warnings().is_empty(), "{:?}", headless.warnings());
    for _ in 0..3 {
        headless.step(key(KeyCode::Tab)).unwrap();
        assert!(
            !has_code(&headless, LintCode::ModalGeometryJump),
            "{:?}",
            headless.warnings()
        );
    }
}

#[test]
fn reference_o70_language_tooltip_hides_without_leak_when_help_opens() {
    let mut headless = Headless::new(config(120, 40)).unwrap();
    headless.step(key(KeyCode::BackTab)).unwrap();
    assert!(headless.snapshot().tooltip_visible);
    headless.step(char_key('?')).unwrap();
    assert!(!headless.snapshot().tooltip_visible);
    assert!(
        !has_code(&headless, LintCode::OverlayTooltipLeak),
        "{:?}",
        headless.warnings()
    );
}

#[test]
fn reference_o73_main_menu_and_docked_help_avoid_dual_active_focus() {
    let mut headless = Headless::new(config(160, 50)).unwrap();
    headless.step(char_key('?')).unwrap();
    headless.step(char_key('d')).unwrap();
    headless.step(key(KeyCode::F(6))).unwrap();
    assert!(headless.warnings().is_empty(), "{:?}", headless.warnings());
}

#[test]
fn docked_help_focused_over_board_avoids_dual_active_focus() {
    let mut headless = Headless::new(config(160, 50)).unwrap();
    headless.start_game(Variant::Klondike(DrawCount::One), Some(12345), true);
    headless.step(char_key('?')).unwrap();
    headless.step(char_key('d')).unwrap();
    headless.step(key(KeyCode::F(6))).unwrap();
    assert!(
        !has_code(&headless, LintCode::DualActiveFocus),
        "{:?}",
        headless.warnings()
    );
}

#[test]
fn the_focused_moves_panel_is_the_only_primary_pane() {
    let mut h = Headless::new(config(200, 60)).unwrap();
    on_board(&mut h);
    assert_eq!(pane(&h, "board_pane"), Some(true));
    assert_eq!(pane(&h, "moves_panel"), Some(false));
    for _ in 0..6 {
        h.step(key(KeyCode::Right)).unwrap();
    }
    h.step(key(KeyCode::Tab)).unwrap();
    assert_eq!(pane(&h, "board_pane"), Some(false));
    assert_eq!(pane(&h, "moves_panel"), Some(true));
    let panel_traces: Vec<_> = h
        .last_trace
        .entries
        .iter()
        .filter(|entry| entry.role == TraceRole::Pane && entry.tag == "moves_panel")
        .collect();
    assert_eq!(
        panel_traces.len(),
        1,
        "the panel emits one pane trace for all of its entries"
    );
    let primary: Vec<&str> = h
        .last_trace
        .entries
        .iter()
        .filter(|entry| entry.role == TraceRole::Pane && entry.primary_focus)
        .map(|entry| entry.tag)
        .collect();
    assert_eq!(primary, ["moves_panel"], "exactly one pane has focus");
    assert!(
        !has_code(&h, LintCode::DualActiveFocus),
        "{:?}",
        h.warnings()
    );
}

fn dock_help(h: &mut Headless) {
    h.step(char_key('?')).unwrap();
    h.step(char_key('d')).unwrap();
}

fn down(h: &mut Headless, times: usize) {
    for _ in 0..times {
        h.step(key(KeyCode::Down)).unwrap();
    }
}

fn pane(h: &Headless, tag: &str) -> Option<bool> {
    h.last_trace
        .entries
        .iter()
        .find(|entry| entry.role == TraceRole::Pane && entry.tag == tag)
        .map(|entry| entry.primary_focus)
}

fn on_board(h: &mut Headless) {
    h.start_game(Variant::Klondike(DrawCount::One), Some(12345), true);
}

fn setup_board(h: &mut Headless) {
    on_board(h);
    dock_help(h);
}

fn setup_game_select(h: &mut Headless) {
    dock_help(h);
    h.step(key(KeyCode::Enter)).unwrap();
}

fn setup_picker_in_menu(h: &mut Headless) {
    dock_help(h);
    down(h, 1);
    h.step(key(KeyCode::Enter)).unwrap();
}

fn setup_seed_options(h: &mut Headless) {
    setup_picker_in_menu(h);
    h.step(key(KeyCode::Enter)).unwrap();
}

fn setup_seed_typing(h: &mut Headless) {
    setup_seed_options(h);
    h.step(key(KeyCode::Enter)).unwrap();
}

fn setup_settings(h: &mut Headless) {
    dock_help(h);
    down(h, 4);
    h.step(key(KeyCode::Enter)).unwrap();
}

fn setup_stats(h: &mut Headless) {
    on_board(h);
    dock_help(h);
    h.step(key(KeyCode::Esc)).unwrap();
    h.step(key(KeyCode::Esc)).unwrap();
    dock_help(h);
    down(h, 3);
    h.step(key(KeyCode::Enter)).unwrap();
}

fn setup_achievements(h: &mut Headless) {
    dock_help(h);
    down(h, 3);
    h.step(key(KeyCode::Enter)).unwrap();
}

type Scenario = (&'static str, fn(&mut Headless), &'static str);

#[test]
fn every_screen_with_docked_help_focused_has_no_dual_active_focus() {
    let scenarios: [Scenario; 9] = [
        ("main menu", dock_help, "menu_list"),
        ("board", setup_board, "board_pane"),
        ("game select", setup_game_select, "game_select"),
        ("picker in menu", setup_picker_in_menu, "game_select"),
        ("seed options", setup_seed_options, "menu_list"),
        ("seed typing", setup_seed_typing, "seed_typing"),
        ("settings", setup_settings, "settings"),
        ("statistics", setup_stats, "stats"),
        ("achievements", setup_achievements, "achievements"),
    ];
    for (name, setup, tag) in scenarios {
        let mut h = Headless::new(config(160, 50)).unwrap();
        setup(&mut h);
        assert_eq!(
            pane(&h, tag),
            Some(true),
            "{name}: pane before docking the focus"
        );
        assert!(
            !has_code(&h, LintCode::DualActiveFocus),
            "{name}: {:?}",
            h.warnings()
        );
        h.step(key(KeyCode::F(6))).unwrap();
        assert!(
            h.snapshot()
                .dock_mode
                .is_some_and(|dock| dock.docked && dock.focused),
            "{name}: dock focused: {:?}",
            h.snapshot().dock_mode
        );
        assert_eq!(pane(&h, "dock_help"), Some(true), "{name}: dock pane");
        assert_eq!(pane(&h, tag), Some(false), "{name}: screen pane muted");
        assert!(
            !has_code(&h, LintCode::DualActiveFocus),
            "{name} with the dock focused: {:?}",
            h.warnings()
        );
    }
}

#[test]
fn reference_o84_board_now_and_do_rows_do_not_collide_under_error() {
    let mut headless = Headless::new(config(100, 30)).unwrap();
    headless.start_game(Variant::Klondike(DrawCount::One), Some(12345), true);
    headless.step(key(KeyCode::Right)).unwrap();
    headless.step(key(KeyCode::Right)).unwrap();
    headless.step(key(KeyCode::Enter)).unwrap();
    headless.step(key(KeyCode::Right)).unwrap();
    headless.step(key(KeyCode::Enter)).unwrap();
    assert!(
        !has_code(&headless, LintCode::StatusFooterCollision),
        "{:?}",
        headless.warnings()
    );
    assert!(
        !has_code(&headless, LintCode::RectClipOrOverflow),
        "{:?}",
        headless.warnings()
    );
}

#[test]
fn language_tooltip_with_mouse_on_the_selector_is_not_a_sticky_hover() {
    let mut headless = Headless::new(config(120, 40)).unwrap();
    headless.step(hover(2, 1)).unwrap();
    assert!(headless.snapshot().tooltip_visible);
    assert!(headless.warnings().is_empty(), "{:?}", headless.warnings());
    headless.step(key(KeyCode::Down)).unwrap();
    assert!(
        headless.snapshot().tooltip_visible,
        "the tooltip stays while the mouse is still on the selector"
    );
    assert!(
        headless.text_frame().contains(Locale::EnUs.own_name()),
        "the tooltip names the language"
    );
    assert!(
        !has_code(&headless, LintCode::StickyHoverAfterKey),
        "{:?}",
        headless.warnings()
    );
    assert!(headless.warnings().is_empty(), "{:?}", headless.warnings());
}

#[test]
fn hover_cleared_by_key_produces_no_sticky_hover_warning() {
    let mut headless = Headless::new(config(120, 40)).unwrap();
    headless.start_game(Variant::Klondike(DrawCount::One), Some(12345), true);
    let line = headless.lines().pop().unwrap_or_default();
    let col = line
        .find("?: keys")
        .map(|byte| u16::try_from(line[..byte].chars().count()).unwrap_or(0))
        .unwrap_or(0);
    let row = headless.buffer().area.height - 1;
    headless.step(hover(col + 1, row)).unwrap();
    assert!(headless.warnings().is_empty(), "{:?}", headless.warnings());
    headless.step(char_key('v')).unwrap();
    assert!(
        !has_code(&headless, LintCode::StickyHoverAfterKey),
        "{:?}",
        headless.warnings()
    );
}
