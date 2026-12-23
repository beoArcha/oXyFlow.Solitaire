use oxysol_core::{DrawCount, PyramidRules, Variant};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::Style;

use super::tests::{base_snapshot, codes};
use super::{LayoutWarning, LintCode, LintInput, Severity, check};
use crate::app::snapshot::{OverlayKind, RectSnapshot, UiSnapshot};
use crate::headless::trace::{Fallback, LayoutTrace};
use crate::headless::{Headless, HeadlessConfig};
use crate::input::Input;
use crate::layout::InterfaceSize;
use crate::settings::{CardSizeSetting, Settings};
use crate::test_support::TRUE_COLOR;

const VIEWPORT: Rect = Rect::new(0, 0, 110, 30);
const HEADER: Rect = Rect::new(0, 0, 110, 1);
const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const NOTE: &str = "Cards: Small (auto)";

fn lint(header: &str, note: &str, ui: &UiSnapshot) -> Vec<LayoutWarning> {
    let mut trace = LayoutTrace::new(VIEWPORT);
    trace.fallbacks.push(Fallback {
        setting: "card size",
        note: note.to_owned(),
        place: HEADER,
    });
    let mut buffer = Buffer::empty(VIEWPORT);
    buffer.set_string(0, 0, header, Style::new());
    check(&LintInput {
        trace: &trace,
        snapshot: ui,
        buffer: &buffer,
        prev_snapshot: None,
        frame_id: 1,
    })
}

#[test]
fn a_header_that_dropped_the_fallback_note_is_a_warning() {
    let header = "Klondike, Draw 1 | seed 12345 | Time 0:00 | Moves: 0 | Stock: 24";

    let warnings = lint(header, NOTE, &base_snapshot());

    assert_eq!(codes(&warnings), [LintCode::HiddenFallback]);
    assert_eq!(warnings[0].severity, Severity::Warning);
    assert_eq!(warnings[0].rect, RectSnapshot::from(HEADER));
}

#[test]
fn a_header_with_the_whole_fallback_note_is_clean() {
    for (header, note) in [
        ("Klondike | Moves: 0 | Cards: Small (auto)", NOTE),
        ("Moves: 0 | カード: 小 (自動)", "カード: 小 (自動)"),
    ] {
        let warnings = lint(header, note, &base_snapshot());

        assert_eq!(codes(&warnings), [], "{note}");
    }
}

#[test]
fn a_fallback_note_under_an_open_window_is_not_missed() {
    let mut covered = base_snapshot();
    covered.active_overlay = Some(OverlayKind::Pause);

    let warnings = lint("", NOTE, &covered);

    assert_eq!(codes(&warnings), []);
}

fn game(variant: Variant, settings: Settings, (cols, rows): (u16, u16)) -> Headless {
    let mut headless = Headless::new(HeadlessConfig {
        cols,
        rows,
        settings: Some(settings),
        ..HeadlessConfig::default()
    })
    .unwrap();
    headless.start_game(variant, Some(12345), true);
    headless
}

fn press(headless: &mut Headless, code: KeyCode) {
    let key = KeyEvent::new(code, KeyModifiers::NONE);
    headless.step(Input::Key(key)).unwrap();
}

fn settings_that_fall_back(headless: &Headless) -> Vec<&'static str> {
    let fallbacks = headless.trace().fallbacks.iter();
    fallbacks.map(|fallback| fallback.setting).collect()
}

#[test]
fn the_board_tells_the_linter_when_the_chosen_cards_do_not_fit() {
    let with_cards = |card_size| Settings {
        card_size,
        ..Settings::for_caps(&TRUE_COLOR)
    };

    let huge = game(KLONDIKE, with_cards(CardSizeSetting::Huge), (110, 30));
    let small = game(KLONDIKE, with_cards(CardSizeSetting::Small), (110, 30));

    assert_eq!(settings_that_fall_back(&huge), ["card size"]);
    assert_eq!(codes(huge.warnings()), []);
    assert!(settings_that_fall_back(&small).is_empty());
}

fn settings_row_that_falls_back() -> Headless {
    let settings = Settings {
        interface_size: InterfaceSize::XL,
        ..Settings::for_caps(&TRUE_COLOR)
    };
    let relaxed = Variant::Pyramid(PyramidRules::Relaxed);
    let mut headless = game(relaxed, settings, (100, 30));
    press(&mut headless, KeyCode::Esc);
    let mut warnings = Vec::new();
    headless.open_action("settings", &mut warnings).unwrap();
    headless.open_action("screen", &mut warnings).unwrap();
    assert_eq!(codes(&warnings), []);
    headless
}

#[test]
fn the_settings_row_that_names_the_smaller_interface_size_is_clean() {
    let headless = settings_row_that_falls_back();

    let fallbacks = &headless.trace().fallbacks;

    assert_eq!(settings_that_fall_back(&headless), ["interface size"]);
    assert_eq!(fallbacks[0].note, "XL (using L)");
    assert_eq!(codes(headless.warnings()), []);
}

#[test]
fn a_settings_row_with_only_the_chosen_interface_size_is_a_warning() {
    let headless = settings_row_that_falls_back();
    let place = headless.trace().fallbacks[0].place;
    let mut buffer = headless.buffer().clone();
    let row: String = (place.left()..place.right())
        .map(|x| buffer[(x, place.y)].symbol())
        .collect();
    let lost = row.replace("XL (using L)", "XL          ");
    assert_ne!(lost, row);
    buffer.set_string(place.x, place.y, lost, Style::new());

    let warnings = check(&LintInput {
        trace: headless.trace(),
        snapshot: &headless.snapshot(),
        buffer: &buffer,
        prev_snapshot: None,
        frame_id: 1,
    });

    assert_eq!(codes(&warnings), [LintCode::HiddenFallback]);
}
