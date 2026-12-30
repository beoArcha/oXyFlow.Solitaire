//! The block pointer: where it draws, how it follows the mouse and when it goes.

use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::style::Color;
use ratatui::text::Span;

use super::*;
use crate::i18n::{Locale, set_locale};
use crate::settings::{MousePointer, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};

fn moved(column: u16, row: u16) -> Input {
    Input::Mouse(MouseEvent {
        kind: MouseEventKind::Moved,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    })
}

fn with_pointer(pointer: MousePointer, locale: Locale) -> Harness {
    let mut storage = MemoryStorage::new();
    storage.settings = Some(Settings {
        mouse_pointer: pointer,
        locale,
        ..Settings::default()
    });
    let mut h = Harness::with(storage, TRUE_COLOR, 100, 30);
    h.lines();
    h
}

fn frame(h: &mut Harness) -> Buffer {
    h.lines();
    h.terminal.backend().buffer().clone()
}

fn colors(buf: &Buffer, x: u16, y: u16) -> (Color, Color) {
    let cell = &buf[(x, y)];
    (cell.fg, cell.bg)
}

fn swapped_cells(before: &Buffer, after: &Buffer) -> Vec<(u16, u16)> {
    let mut changed = Vec::new();
    for y in 0..before.area.height {
        for x in 0..before.area.width {
            if colors(before, x, y) != colors(after, x, y) {
                changed.push((x, y));
            }
        }
    }
    changed
}

#[test]
fn the_block_swaps_only_the_mouse_cell_and_follows_without_a_trail() {
    let mut h = with_pointer(MousePointer::Block, Locale::EnUs);
    let base = frame(&mut h);
    h.send(moved(10, 5));
    let first = frame(&mut h);
    assert_eq!(colors(&first, 10, 5), (base[(10, 5)].bg, base[(10, 5)].fg));
    assert_eq!(first[(10, 5)].symbol(), base[(10, 5)].symbol());
    assert_eq!(swapped_cells(&base, &first), [(10, 5)]);

    h.send(moved(20, 8));
    let second = frame(&mut h);
    assert_eq!(colors(&second, 20, 8), (base[(20, 8)].bg, base[(20, 8)].fg));
    assert_eq!(colors(&second, 10, 5), colors(&base, 10, 5));
    assert_eq!(second[(10, 5)].symbol(), base[(10, 5)].symbol());
    assert_eq!(swapped_cells(&base, &second), [(20, 8)]);
}

#[test]
fn the_block_draws_over_a_window() {
    let mut h = with_pointer(MousePointer::Block, Locale::EnUs);
    h.press(KeyCode::Char('?'));
    let base = frame(&mut h);
    let cell = (50, 10);
    assert_ne!(base[cell].fg, base[cell].bg, "a window is drawn here");
    h.send(moved(cell.0, cell.1));
    let after = frame(&mut h);
    assert_eq!(
        colors(&after, cell.0, cell.1),
        (base[cell].bg, base[cell].fg)
    );
    assert_eq!(swapped_cells(&base, &after), [cell]);
}

#[test]
fn a_key_hides_the_block_and_the_next_movement_brings_it_back() {
    let mut h = with_pointer(MousePointer::Block, Locale::EnUs);
    let base = frame(&mut h);
    h.send(moved(10, 5));
    let shown = frame(&mut h);
    assert_eq!(swapped_cells(&base, &shown), [(10, 5)]);

    h.press(KeyCode::Char('z'));
    let hidden = frame(&mut h);
    assert!(
        swapped_cells(&base, &hidden).is_empty(),
        "{:?}",
        swapped_cells(&base, &hidden)
    );

    h.send(moved(11, 5));
    let back = frame(&mut h);
    assert_eq!(swapped_cells(&base, &back), [(11, 5)]);
}

#[test]
fn a_click_and_the_wheel_keep_the_block() {
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
        MouseEventKind::ScrollDown,
    ] {
        let mut h = with_pointer(MousePointer::Block, Locale::EnUs);
        let base = frame(&mut h);
        h.send(Input::Mouse(MouseEvent {
            kind,
            column: 1,
            row: 28,
            modifiers: KeyModifiers::NONE,
        }));
        let after = frame(&mut h);
        let cell = (1, 28);
        assert_eq!(
            colors(&after, cell.0, cell.1),
            (base[cell].bg, base[cell].fg),
            "{kind:?}"
        );
    }
}

#[test]
fn a_rest_or_a_move_in_the_same_cell_changes_nothing() {
    let mut h = with_pointer(MousePointer::Block, Locale::EnUs);
    let base = frame(&mut h);
    h.send(moved(10, 5));
    let shown = frame(&mut h);
    h.send(moved(10, 5));
    assert_eq!(frame(&mut h), shown);
    h.send(Input::Tick);
    assert_eq!(frame(&mut h), shown);
    assert_eq!(swapped_cells(&base, &shown), [(10, 5)]);
}

#[test]
fn the_system_pointer_changes_nothing() {
    let mut h = with_pointer(MousePointer::System, Locale::EnUs);
    let base = frame(&mut h);
    h.send(moved(10, 5));
    assert_eq!(frame(&mut h), base);
    h.send(Input::Tick);
    assert_eq!(frame(&mut h), base);
}

#[test]
fn a_wide_character_is_not_broken() {
    let mut h = with_pointer(MousePointer::Block, Locale::ZhCn);
    set_locale(Locale::ZhCn);
    let base = frame(&mut h);
    let wide = base
        .content
        .iter()
        .position(|cell| Span::raw(cell.symbol()).width() == 2);
    assert!(wide.is_some(), "a Chinese screen draws wide characters");
    let index = wide.unwrap_or_default();
    let x = u16::try_from(index % usize::from(base.area.width)).unwrap_or_default();
    let y = u16::try_from(index / usize::from(base.area.width)).unwrap_or_default();
    h.send(moved(x, y));
    let leading = frame(&mut h);
    assert_eq!(colors(&leading, x, y), colors(&base, x, y));
    assert_eq!(colors(&leading, x + 1, y), colors(&base, x + 1, y));
    h.send(moved(x + 1, y));
    let trailing = frame(&mut h);
    assert_eq!(colors(&trailing, x, y), colors(&base, x, y));
    assert_eq!(colors(&trailing, x + 1, y), colors(&base, x + 1, y));
    set_locale(Locale::EnUs);
}

#[test]
fn a_pointer_outside_the_frame_after_a_resize_is_ignored() {
    let mut h = with_pointer(MousePointer::Block, Locale::EnUs);
    let base = frame(&mut h);
    h.send(moved(90, 20));
    let shown = frame(&mut h);
    assert_eq!(swapped_cells(&base, &shown), [(90, 20)]);

    h.resize(60, 20);
    let resized = frame(&mut h);
    h.app.view.mouse_cell = None;
    assert_eq!(frame(&mut h), resized);
    assert_eq!(resized.area, ratatui::layout::Rect::new(0, 0, 60, 20));
}

#[test]
fn an_old_settings_file_loads_as_system_and_block_is_saved() {
    let old = toml::from_str::<Settings>("theme = \"dracula\"\nvolume = 10\n");
    assert!(
        matches!(old, Ok(ref s) if s.mouse_pointer == MousePointer::System),
        "{old:?}"
    );
    let block = Settings {
        mouse_pointer: MousePointer::Block,
        ..Settings::default()
    };
    let text = toml::to_string(&block).unwrap_or_default();
    assert!(text.contains("mouse_pointer = \"block\""), "{text}");
    let back = toml::from_str::<Settings>(&text);
    assert!(matches!(back, Ok(ref s) if *s == block), "{back:?}");
}

#[test]
fn the_setting_changes_by_keyboard_and_by_mouse() {
    let mut h = with_pointer(MousePointer::System, Locale::EnUs);
    h.open_menu_entry("settings");
    h.open_settings_tab("display");
    let row = crate::screens::settings::Tab::Display
        .fields()
        .iter()
        .position(|field| *field == crate::screens::settings::options::Field::MousePointer);
    for _ in 0..row.unwrap_or_default() {
        h.press(KeyCode::Down);
    }
    assert!(h.find("Mouse pointer").is_some());

    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().mouse_pointer, MousePointer::Block);
    assert_eq!(
        h.storage
            .borrow()
            .settings
            .as_ref()
            .map(|s| s.mouse_pointer),
        Some(MousePointer::Block)
    );

    let value = h.find("◄ Block ►").expect("the focused value");
    h.click(value.0 + 3, value.1);
    assert_eq!(h.app.settings().mouse_pointer, MousePointer::System);
    assert_eq!(
        h.storage
            .borrow()
            .settings
            .as_ref()
            .map(|s| s.mouse_pointer),
        Some(MousePointer::System)
    );
}
