use std::time::Instant;

use oxysol_core::{DrawCount, FreeCellRules, SuitCount, Variant};
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;

use super::LintCode;
use crate::app::Zone;
use crate::app::snapshot::ScreenKind;
use crate::audio::AudioStatus;
use crate::headless::{Headless, HeadlessConfig};
use crate::i18n::{Locale, set_locale};
use crate::input::Input;
use crate::layout::{InterfaceSize, chrome_panels_for};
use crate::settings::{CardSizeSetting, Settings};
use crate::test_support::{TEST_VERSION, TRUE_COLOR, both_panels, sound_styles};
use crate::trace::TraceRole;

fn config(cols: u16, rows: u16) -> HeadlessConfig {
    HeadlessConfig {
        cols,
        rows,
        caps: TRUE_COLOR,
        settings: Some(both_panels()),
        saved: None,
        audio_status: AudioStatus::NotBuilt,
        pieces: Vec::new(),
        start_seed: None,
        start_ascii: false,
        seed_start: 12345,
        celebration_seed: 1,
        sound_styles: sound_styles(),
        version: TEST_VERSION,
        zone: Zone::Utc,
        base_time: Some(Instant::now()),
        start_date: None,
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

fn click(column: u16, row: u16) -> Input {
    Input::Mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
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
fn the_moves_panel_is_no_primary_pane_beside_docked_help_that_has_the_keys() {
    let mut h = Headless::new(config(200, 60)).unwrap();
    on_board(&mut h);
    for _ in 0..6 {
        h.step(key(KeyCode::Right)).unwrap();
    }
    h.step(key(KeyCode::Tab)).unwrap();
    assert_eq!(pane(&h, "moves_panel"), Some(true));
    dock_help(&mut h);
    h.step(key(KeyCode::F(6))).unwrap();
    assert_eq!(pane(&h, "moves_panel"), Some(false));
    assert!(
        !has_code(&h, LintCode::DualActiveFocus),
        "{:?}",
        h.warnings()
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

/// A reported size: a game, a language, an interface size, a card size and a terminal size.
struct ReportedCase {
    name: &'static str,
    variant: Variant,
    locale: Locale,
    interface_size: InterfaceSize,
    card_size: CardSizeSetting,
    cols: u16,
    rows: u16,
}

fn reported_game(case: &ReportedCase) -> Headless {
    set_locale(case.locale);
    let mut headless = Headless::new(HeadlessConfig {
        cols: case.cols,
        rows: case.rows,
        settings: Some(Settings {
            locale: case.locale,
            interface_size: case.interface_size,
            card_size: case.card_size,
            ..Settings::default()
        }),
        ..HeadlessConfig::default()
    })
    .unwrap();
    headless.start_game(case.variant, Some(12345), true);
    headless
}

fn reported_width(case: &ReportedCase) -> usize {
    let area = Rect::new(0, 0, case.cols, case.rows);
    usize::from(
        chrome_panels_for(area, true, true, false, case.interface_size)
            .possible
            .width,
    )
}

/// The controls row `from_bottom` rows above the last one, across `width` columns.
fn controls_row(headless: &Headless, width: usize, from_bottom: usize) -> String {
    let lines = headless.lines();
    lines[lines.len() - 1 - from_bottom]
        .chars()
        .take(width)
        .collect()
}

/// Whether the cell at `width - 1` of `row` is blank.
fn last_cell_is_blank(row: &str, width: usize) -> bool {
    row.chars().nth(width.saturating_sub(1)) == Some(' ')
}

fn reported_cases() -> [ReportedCase; 5] {
    [
        ReportedCase {
            name: "Spider, default settings, 130x40",
            variant: Variant::Spider(SuitCount::Four),
            locale: Locale::EnUs,
            interface_size: InterfaceSize::M,
            card_size: CardSizeSetting::Auto,
            cols: 130,
            rows: 40,
        },
        ReportedCase {
            name: "Spider 1 suit, XL with Huge cards, 138x40",
            variant: Variant::Spider(SuitCount::One),
            locale: Locale::EnUs,
            interface_size: InterfaceSize::XL,
            card_size: CardSizeSetting::Huge,
            cols: 138,
            rows: 40,
        },
        ReportedCase {
            name: "Spider 2 suits, S, 126x40",
            variant: Variant::Spider(SuitCount::Two),
            locale: Locale::EnUs,
            interface_size: InterfaceSize::S,
            card_size: CardSizeSetting::Auto,
            cols: 126,
            rows: 40,
        },
        ReportedCase {
            name: "Eight Off, M, Ukrainian, 200x60",
            variant: Variant::FreeCell(FreeCellRules::EightOff),
            locale: Locale::UkUa,
            interface_size: InterfaceSize::M,
            card_size: CardSizeSetting::Auto,
            cols: 200,
            rows: 60,
        },
        ReportedCase {
            name: "Eight Off, M, Swedish, 200x60",
            variant: Variant::FreeCell(FreeCellRules::EightOff),
            locale: Locale::SvSe,
            interface_size: InterfaceSize::M,
            card_size: CardSizeSetting::Auto,
            cols: 200,
            rows: 60,
        },
    ]
}

#[test]
fn the_do_and_now_rows_keep_a_free_cell_before_the_right_panel_at_the_reported_sizes() {
    for case in &reported_cases() {
        let headless = reported_game(case);
        let width = reported_width(case);
        let do_row = controls_row(&headless, width, 0);
        let now_row = controls_row(&headless, width, 1);
        assert!(
            last_cell_is_blank(&do_row, width),
            "{}: last cell of the Do: row is not blank in {do_row:?}; warnings: {:?}",
            case.name,
            headless.warnings()
        );
        assert!(
            last_cell_is_blank(&now_row, width),
            "{}: last cell of the Now: row is not blank in {now_row:?}; warnings: {:?}",
            case.name,
            headless.warnings()
        );
        assert!(
            !has_code(&headless, LintCode::TextTouchesBorder),
            "{}: {:?} in {do_row:?}",
            case.name,
            headless.warnings()
        );
    }
    set_locale(Locale::EnUs);
}

#[test]
fn a_click_on_the_last_visible_do_entry_still_runs_it() {
    let case = &reported_cases()[0];
    let mut headless = reported_game(case);
    assert_eq!(
        headless.snapshot().screen,
        ScreenKind::Board,
        "{}",
        case.name
    );
    let width = reported_width(case);
    let do_row = controls_row(&headless, width, 0);
    let last = do_row
        .trim_end()
        .rsplit(" | ")
        .next()
        .unwrap_or_default()
        .to_owned();
    assert!(!last.is_empty(), "{}: no entry in {do_row:?}", case.name);
    let lines = headless.lines();
    let line = &lines[lines.len() - 1];
    let Some(byte) = line.find(&last) else {
        panic!("{}: {last:?} is not drawn in {do_row:?}", case.name);
    };
    let column = u16::try_from(line[..byte].chars().count()).unwrap_or(u16::MAX);
    let row = u16::try_from(lines.len() - 1).unwrap_or(u16::MAX);
    headless.step(click(column + 1, row)).unwrap();
    assert_eq!(
        headless.snapshot().screen,
        ScreenKind::MainMenu,
        "{}: clicking {last:?} in {do_row:?}",
        case.name
    );
    set_locale(Locale::EnUs);
}
