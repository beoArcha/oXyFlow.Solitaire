//! The Close button with its key and the scroll bar on the windows other than Rules: the Keys tab,
//! the Command line tab and the guide window (the Rules window is tested in `how_to_play`).

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

use super::tabs::HelpTab;
use super::{guide_window, help};
use crate::app::Modal;
use crate::caps::TerminalCaps;
use crate::glyphs::is_wgl4;
use crate::i18n::{self, Locale};
use crate::input::Input;
use crate::screens::Effect;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};

const AREA: Rect = Rect::new(0, 0, 100, 30);
const CLOSE: [(Locale, &str); 2] = [
    (Locale::EnUs, "Close [Esc]"),
    (Locale::PlPl, "Zamknij [Esc]"),
];

#[derive(Clone, Copy, Debug)]
enum Window {
    Keys,
    CommandLine,
    Guide,
}

fn harness(caps: TerminalCaps) -> Harness {
    Harness::with(MemoryStorage::new(), caps, AREA.width, AREA.height)
}

fn open(window: Window, locale: Locale, caps: TerminalCaps) -> Harness {
    let mut h = harness(caps);
    i18n::set_locale(locale);
    match window {
        Window::Keys => {
            h.app.apply(Effect::Start {
                variant: Variant::Klondike(DrawCount::Three),
                seed: Some(5),
                undo_allowed: true,
            });
            h.type_char('?');
        }
        Window::CommandLine => {
            h.type_char('?');
            h.press(KeyCode::Left);
        }
        Window::Guide => {
            h.app.apply(Effect::Start {
                variant: Variant::Klondike(DrawCount::Three),
                seed: Some(5),
                undo_allowed: true,
            });
            h.type_char('g');
        }
    }
    h.lines();
    h
}

fn track(window: Window) -> Rect {
    let body = match window {
        Window::Guide => guide_window::geometry(AREA).body,
        Window::Keys | Window::CommandLine => help::geometry(AREA).body,
    };
    let (y, height) = match window {
        Window::Guide => (body.y, 17),
        Window::CommandLine => (body.y + 1, 21),
        Window::Keys => (body.y + 1, 21),
    };
    Rect::new(body.right() - 1, y, 1, height)
}

fn bar(h: &mut Harness, track: Rect) -> Vec<String> {
    let lines = h.lines();
    (track.y..track.bottom())
        .map(|row| {
            lines[usize::from(row)]
                .chars()
                .nth(usize::from(track.x))
                .map_or_else(String::new, |symbol| symbol.to_string())
        })
        .collect()
}

fn scroll_of(h: &Harness) -> u16 {
    match h.app.modal() {
        Some(Modal::Help(state)) if state.tab == HelpTab::CommandLine => state.command_line.scroll,
        Some(Modal::Guide(state)) => state.scroll,
        other => panic!("not a scrolling window: {other:?}"),
    }
}

fn mouse(h: &mut Harness, kind: MouseEventKind, track: Rect, row: u16) {
    h.send(Input::Mouse(MouseEvent {
        kind,
        column: track.x,
        row: track.y + row,
        modifiers: KeyModifiers::NONE,
    }));
}

fn left(kind: fn(MouseButton) -> MouseEventKind) -> MouseEventKind {
    kind(MouseButton::Left)
}

#[test]
fn every_close_button_shows_its_key_in_both_locales() {
    for (locale, label) in CLOSE {
        for window in [Window::Keys, Window::CommandLine, Window::Guide] {
            let mut h = open(window, locale, TRUE_COLOR);
            assert!(h.text().contains(label), "{window:?} {locale:?}");
            assert!(h.text().contains(&format!("► {label} ◄")), "{window:?}");
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn the_close_button_with_its_key_is_still_clickable() {
    for (locale, label) in CLOSE {
        for window in [Window::Keys, Window::CommandLine, Window::Guide] {
            let mut h = open(window, locale, TRUE_COLOR);
            let (column, row) = h.find(label).expect("button");
            h.click(column + 2, row);
            assert!(h.app.modal().is_none(), "{window:?} {locale:?}");
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn the_close_button_names_its_key_in_ascii_too() {
    for window in [Window::Keys, Window::CommandLine, Window::Guide] {
        let mut h = open(window, Locale::EnUs, PLAIN);
        assert!(h.text().contains("> Close [Esc] <"), "{window:?}");
    }
}

#[test]
fn the_keys_command_line_and_guide_windows_draw_a_scroll_bar_that_follows_the_text() {
    for window in [Window::Keys, Window::CommandLine, Window::Guide] {
        let mut h = open(window, Locale::EnUs, TRUE_COLOR);
        let column = bar(&mut h, track(window));
        assert_eq!(column[0], "█", "{window:?}");
        assert_eq!(column.last().map(String::as_str), Some("░"), "{window:?}");
        h.press(KeyCode::End);
        let column = bar(&mut h, track(window));
        assert_eq!(column[0], "░", "{window:?}");
        assert_eq!(column.last().map(String::as_str), Some("█"), "{window:?}");
    }
}

#[test]
fn the_scroll_bar_uses_ascii_symbols_in_the_ascii_set() {
    for window in [Window::CommandLine, Window::Guide] {
        let mut h = open(window, Locale::EnUs, PLAIN);
        let column = bar(&mut h, track(window));
        assert!(column.iter().all(|symbol| symbol == "#" || symbol == ":"));
        assert_eq!(column[0], "#");
    }
}

#[test]
fn a_click_on_the_track_pages_the_command_line_and_the_guide_windows() {
    for window in [Window::CommandLine, Window::Guide] {
        let mut h = open(window, Locale::EnUs, TRUE_COLOR);
        let track = track(window);
        mouse(&mut h, left(MouseEventKind::Down), track, track.height - 1);
        let paged = scroll_of(&h);
        assert!(paged > 0, "{window:?} did not page down");
        mouse(&mut h, left(MouseEventKind::Down), track, 0);
        assert!(scroll_of(&h) < paged, "{window:?} did not page up");
        assert!(h.app.modal().is_some());
    }
}

#[test]
fn dragging_the_thumb_scrolls_the_command_line_and_the_guide_windows_to_the_end() {
    for window in [Window::CommandLine, Window::Guide] {
        let mut h = open(window, Locale::EnUs, TRUE_COLOR);
        let track = track(window);
        mouse(&mut h, left(MouseEventKind::Down), track, 0);
        assert_eq!(scroll_of(&h), 0);
        mouse(&mut h, left(MouseEventKind::Drag), track, track.height - 1);
        let end = scroll_of(&h);
        assert!(end > 0, "{window:?}");
        h.press(KeyCode::End);
        assert_eq!(scroll_of(&h), end, "{window:?} drag reached the end");
        mouse(&mut h, left(MouseEventKind::Up), track, track.height - 1);
        mouse(&mut h, left(MouseEventKind::Drag), track, 0);
        assert_eq!(scroll_of(&h), end, "{window:?} drag after the release");
    }
}

#[test]
fn the_wheel_keeps_working_on_the_command_line_and_the_guide_windows() {
    for window in [Window::CommandLine, Window::Guide] {
        let mut h = open(window, Locale::EnUs, TRUE_COLOR);
        let track = track(window);
        mouse(&mut h, MouseEventKind::ScrollDown, track, 5);
        assert_eq!(scroll_of(&h), 3, "{window:?}");
    }
}

fn assert_renders_cleanly(window: Window, locale: Locale, caps: TerminalCaps) {
    let mut h = open(window, locale, caps);
    for step in [None, Some(KeyCode::PageDown), Some(KeyCode::End)] {
        if let Some(code) = step {
            h.press(code);
        }
        let lines = h.lines();
        assert_eq!(lines.len(), 30);
        let drawn = lines.iter().flat_map(|line| line.chars());
        for ch in drawn {
            assert!(ch.is_ascii() || is_wgl4(ch), "{window:?} {locale:?} {ch:?}");
        }
    }
}

#[test]
fn the_help_window_has_the_same_outer_width_in_every_locale() {
    let mut widths = Vec::new();
    for locale in Locale::offered() {
        i18n::set_locale(locale);
        widths.push(help::geometry(Rect::new(0, 0, 160, 50)).frame.width);
    }
    assert!(
        widths.iter().all(|width| *width == widths[0]),
        "widths by locale: {widths:?}"
    );
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn the_common_help_width_is_the_widest_width_the_catalogs_need_at_every_step() {
    for size in crate::layout::InterfaceSize::ALL {
        let area = Rect::new(0, 0, 300, 80);
        let drawn = help::geometry_for(area, size).frame.width;
        assert_eq!(drawn, help::measured_common_width(size.scale()), "{size:?}");
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn a_language_keeps_its_larger_step_even_when_the_common_box_is_wider() {
    for (locale, width) in [(Locale::EnUs, 106_u16), (Locale::PlPl, 104)] {
        i18n::set_locale(locale);
        let area = Rect::new(0, 0, width, 50);
        assert_eq!(
            help::scale_in(area, crate::layout::InterfaceSize::XL).size,
            crate::layout::InterfaceSize::XL,
            "{} at {width} columns",
            locale.id()
        );
        assert_eq!(
            help::geometry_for(area, crate::layout::InterfaceSize::XL)
                .frame
                .width,
            width,
            "{} at {width} columns",
            locale.id()
        );
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn no_card_shows_inside_or_beside_the_quit_dialog_frame_in_any_locale() {
    const CARD: [char; 16] = [
        '┌', '┐', '└', '┘', '┬', '┴', '├', '┤', '▒', '▄', '▀', '█', '♣', '♦', '♥', '♠',
    ];
    for locale in Locale::offered() {
        i18n::set_locale(locale);
        let mut storage = MemoryStorage::new();
        storage.settings = Some(crate::settings::Settings {
            locale,
            ..crate::settings::Settings::default()
        });
        let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
        h.app.apply(Effect::Start {
            variant: Variant::Klondike(DrawCount::Three),
            seed: Some(1),
            undo_allowed: true,
        });
        h.type_char('q');
        assert!(
            h.text().contains(&*i18n::t("common.dialog.confirm_title")),
            "{}: quit dialog is open",
            locale.id()
        );
        let area = Rect::new(0, 0, 120, 40);
        let modal = Modal::confirm("board.confirm.quit", Effect::Quit);
        let frame = super::geometry_for(
            area,
            &modal,
            h.app.board(),
            h.now,
            crate::layout::InterfaceSize::default(),
        )
        .frame;
        let grid: Vec<Vec<char>> = h
            .lines()
            .iter()
            .map(|line| line.chars().collect())
            .collect();
        let at = |x: u16, y: u16| {
            grid.get(usize::from(y))
                .and_then(|row| row.get(usize::from(x)))
                .copied()
                .unwrap_or(' ')
        };
        for y in frame.y..frame.bottom() {
            for x in [frame.x.saturating_sub(1), frame.right()] {
                let symbol = at(x, y);
                assert!(
                    !CARD.contains(&symbol),
                    "{}: card glyph {symbol:?} beside the frame at ({x}, {y})",
                    locale.id()
                );
            }
            if y > frame.y && y < frame.bottom() - 1 {
                for x in frame.x + 1..frame.right() - 1 {
                    let symbol = at(x, y);
                    assert!(
                        !CARD.contains(&symbol),
                        "{}: card glyph {symbol:?} inside the frame at ({x}, {y})",
                        locale.id()
                    );
                }
            }
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn every_window_renders_at_100_by_30_in_both_locales_with_only_wgl4_or_ascii() {
    for locale in Locale::offered() {
        for caps in [TRUE_COLOR, PLAIN] {
            for window in [Window::Keys, Window::CommandLine, Window::Guide] {
                assert_renders_cleanly(window, locale, caps);
            }
        }
    }
    i18n::set_locale(Locale::EnUs);
}
