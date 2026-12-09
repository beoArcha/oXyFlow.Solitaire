use std::time::Instant;

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind};

use super::LintCode;
use crate::app::Zone;
use crate::audio::AudioStatus;
use crate::headless::{Headless, HeadlessConfig};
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
fn docked_help_focused_over_board_reports_dual_active_focus() {
    let mut headless = Headless::new(config(160, 50)).unwrap();
    headless.start_game(Variant::Klondike(DrawCount::One), Some(12345), true);
    headless.step(char_key('?')).unwrap();
    headless.step(char_key('d')).unwrap();
    headless.step(key(KeyCode::F(6))).unwrap();
    assert!(
        has_code(&headless, LintCode::DualActiveFocus),
        "{:?}",
        headless.warnings()
    );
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
