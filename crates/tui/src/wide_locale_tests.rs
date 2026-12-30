//! Acceptance tests for two-cell wide characters using a test-only synthetic wide locale.
//! Every screen and overlay is drawn at 100 × 30 (plus docked/Standard layouts where applicable)
//! to verify that nothing overlaps, frames stay straight, unspaced wide text wraps cleanly, the
//! text cursor follows display cells, and clicks hit the buttons drawn there. The test locale is
//! never offered to players or linked into non-test builds.

mod screens;

use std::ops::Range;
use std::sync::OnceLock;

use oxysol_core::{DrawCount, Session, Variant};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::i18n::{Catalog, Locale, TestCatalogGuard, load_catalog, set_locale, t};
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::storage::{GameId, Outcome, SavedGame};
use crate::test_support::Harness;
use crate::text;

/// The first of the ideographs the test texts are written with, and how many there are. They are
/// used in turn, so a text of one key is not found inside the text of another.
const FIRST_IDEOGRAPH: u32 = 0x4E00;
const IDEOGRAPHS: usize = 20_992;

fn ideograph(seed: usize) -> char {
    u32::try_from(seed % IDEOGRAPHS)
        .ok()
        .and_then(|offset| char::from_u32(FIRST_IDEOGRAPH + offset))
        .expect("every offset names an ideograph")
}

fn fill_wide(cells: usize, seed: &mut usize) -> String {
    let mut out = String::new();
    for _ in 0..(cells / 2) {
        out.push(ideograph(*seed));
        *seed = seed.wrapping_add(1);
    }
    out
}

fn widen_plain(segment: &str, seed: &mut usize) -> String {
    let leading_spaces = segment.bytes().take_while(|b| *b == b' ').count();
    let trailing_spaces = segment.bytes().rev().take_while(|b| *b == b' ').count();
    let trimmed = segment.trim();
    if trimmed.is_empty() {
        return segment.to_owned();
    }
    let inner_cells = text::width(trimmed);
    if inner_cells < 2 {
        return segment.to_owned();
    }
    let has_open = trimmed.starts_with('[');
    let has_close = trimmed.ends_with(']');
    let mut out = " ".repeat(leading_spaces);
    if has_open {
        out.push('[');
    }
    let body_cells = inner_cells
        .saturating_sub(usize::from(has_open))
        .saturating_sub(usize::from(has_close));
    let wide = fill_wide(body_cells, seed);
    if wide.is_empty() {
        out.push_str(&trimmed[usize::from(has_open)..trimmed.len() - usize::from(has_close)]);
    } else {
        out.push_str(&wide);
    }
    if has_close {
        out.push(']');
    }
    out.push_str(&" ".repeat(trailing_spaces));
    out
}

fn widen_value(key: &str, value: &str, seed: &mut usize) -> String {
    if key.starts_with("board.rank.")
        || key.starts_with("board.placeholder.")
        || key == "board.action.separator"
    {
        return value.to_owned();
    }
    if key == "cli.help" {
        return widen_cli_help(value, seed);
    }
    let mut out = String::new();
    let mut rest = value;
    while let Some(open) = rest.find('{') {
        let before = &rest[..open];
        out.push_str(&widen_plain(before, seed));
        let after_open = &rest[open..];
        if let Some(close) = after_open.find('}') {
            out.push_str(&after_open[..=close]);
            rest = &after_open[close + 1..];
        } else {
            out.push_str(&widen_plain(after_open, seed));
            return out;
        }
    }
    out.push_str(&widen_plain(rest, seed));
    out
}

fn widen_cli_help(value: &str, seed: &mut usize) -> String {
    value
        .lines()
        .map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                return String::new();
            }
            let indent = line.len() - line.trim_start().len();
            if indent == 0 && trimmed.ends_with(':') {
                let head = fill_wide(text::width(trimmed).saturating_sub(1).max(2), seed);
                return format!("{head}:");
            }
            if let Some((left, right)) = line.trim_start().split_once("  ") {
                let desc = right.trim();
                let gap = right.len() - desc.len() + 2;
                let wide_desc = fill_wide(text::width(desc).max(2), seed);
                return format!("{}{left}{}{wide_desc}", " ".repeat(indent), " ".repeat(gap));
            }
            format!(
                "{}{}",
                " ".repeat(indent),
                fill_wide(text::width(trimmed).max(2), seed)
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn wide_catalog() -> &'static Catalog {
    static WIDE: OnceLock<Catalog> = OnceLock::new();
    WIDE.get_or_init(|| {
        let base = load_catalog(Locale::EnUs).expect("en-US catalog loads");
        let mut keys: Vec<&String> = base.keys().collect();
        keys.sort();
        let mut seed = 0_usize;
        let mut out = Catalog::with_capacity(base.len());
        for key in keys {
            let value = &base[key];
            out.insert(key.clone(), widen_value(key, value, &mut seed));
        }
        out
    })
}

pub(super) fn with_wide_locale<R>(run: impl FnOnce() -> R) -> R {
    set_locale(Locale::EnUs);
    let _guard = TestCatalogGuard::install(wide_catalog());
    run()
}

pub(super) fn draw_buffer(h: &mut Harness) -> Buffer {
    let Harness { app, terminal, .. } = h;
    let mut captured = Buffer::empty(Rect::default());
    terminal
        .draw(|frame| {
            app.draw(frame);
            captured = frame.buffer_mut().clone();
        })
        .unwrap_or_else(|never| match never {});
    captured
}

fn is_left_border(symbol: &str, double: bool) -> bool {
    if double {
        symbol == "║"
    } else {
        matches!(symbol, "│" | "├")
    }
}

fn is_right_border(symbol: &str, double: bool) -> bool {
    if double {
        symbol == "║"
    } else {
        matches!(symbol, "│" | "┤")
    }
}

pub(super) fn assert_buffer_clean(buf: &Buffer, label: &str, allow_card_stack: bool) {
    let area = buf.area;
    for y in 0..area.height {
        let mut x = 0_u16;
        while x < area.width {
            let sym = buf[(x, y)].symbol();
            let w = text::width(sym);
            if w == 2 {
                assert!(
                    x + 1 < area.width,
                    "{label}: wide char `{sym}` at ({x},{y}) crosses right edge {}",
                    area.width
                );
                x += 2;
            } else {
                x += 1;
            }
        }
    }
    assert_frames_straight(buf, label, allow_card_stack);
}

fn assert_box_straight(
    buf: &Buffer,
    bounds: (u16, u16, u16, u16),
    double: bool,
    bottom_right: &str,
    label: &str,
) {
    let (left, top, right, bottom) = bounds;
    assert_eq!(
        buf[(right, bottom)].symbol(),
        bottom_right,
        "{label}: box ({left},{top})..({right},{bottom}) bottom-right corner misaligned"
    );
    for y in (top + 1)..bottom {
        assert!(
            is_left_border(buf[(left, y)].symbol(), double),
            "{label}: box ({left},{top})..({right},{bottom}) crooked left edge at y={y}: `{}`",
            buf[(left, y)].symbol()
        );
        assert!(
            is_right_border(buf[(right, y)].symbol(), double),
            "{label}: box ({left},{top})..({right},{bottom}) crooked right edge at y={y}: `{}`",
            buf[(right, y)].symbol()
        );
        assert!(
            text::width(buf[(right - 1, y)].symbol()) <= 1,
            "{label}: wide char at ({},{y}) crosses right border of box ({left},{top})..({right},{bottom})",
            right - 1
        );
        if left > 0 {
            assert!(
                text::width(buf[(left - 1, y)].symbol()) <= 1,
                "{label}: wide char at ({},{y}) crosses left border of box ({left},{top})..({right},{bottom})",
                left - 1
            );
        }
    }
}

fn assert_frames_straight(buf: &Buffer, label: &str, allow_card_stack: bool) {
    let area = buf.area;
    for top in 0..area.height {
        for left in 0..area.width {
            let (double, top_right, bottom_left, bottom_right) = match buf[(left, top)].symbol() {
                "╔" => (true, "╗", "╚", "╝"),
                "┌" => (false, "┐", "└", "┘"),
                _ => continue,
            };
            let Some(right) =
                ((left + 1)..area.width).find(|&x| buf[(x, top)].symbol() == top_right)
            else {
                continue;
            };
            let Some(bottom) =
                ((top + 1)..area.height).find(|&y| buf[(left, y)].symbol() == bottom_left)
            else {
                continue;
            };
            if allow_card_stack && !double && right - left <= 13 && bottom - top <= 11 {
                continue;
            }
            assert_box_straight(buf, (left, top, right, bottom), double, bottom_right, label);
        }
    }
}

pub(super) fn find_text_cell(buf: &Buffer, needle: &str) -> Option<(u16, u16)> {
    find_text_cell_in_rows(buf, needle, 0..buf.area.height)
}

pub(super) fn find_text_cell_in_rows(
    buf: &Buffer,
    needle: &str,
    rows: Range<u16>,
) -> Option<(u16, u16)> {
    let area = buf.area;
    for y in rows.start..rows.end.min(area.height) {
        let mut row = String::new();
        let mut cols: Vec<u16> = Vec::new();
        let mut x = 0_u16;
        while x < area.width {
            let sym = buf[(x, y)].symbol();
            let w = text::width(sym);
            let start = row.len();
            row.push_str(sym);
            for _ in start..row.len() {
                cols.push(x);
            }
            x += u16::try_from(w.max(1)).unwrap_or(1);
        }
        if let Some(byte) = row.find(needle) {
            return cols.get(byte).copied().map(|col| (col, y));
        }
    }
    None
}

pub(super) fn storage_with_history_and_save() -> MemoryStorage {
    let mut storage = MemoryStorage::new();
    let variant = Variant::Klondike(DrawCount::One);
    let session = Session::new(variant, 12345);
    storage.saved.save(
        &(SavedGame {
            id: GameId(1),
            record: session.record(),
            elapsed_ms: 95_000,
            undo_allowed: true,
        }),
    );
    storage.history.push(HistoryRow::finished(
        1,
        variant,
        12345,
        Outcome::Won,
        95_000,
    ));
    storage
}

#[test]
fn test_wide_locale_is_not_offered_and_contains_two_cell_characters() {
    assert!(!Locale::ALL.iter().any(|l| l.id().contains("wide")));
    assert!(!Locale::offered().iter().any(|l| l.id().contains("wide")));
    with_wide_locale(|| {
        let title = t("common.settings.title");
        assert!(
            text::width(&title) > title.chars().count(),
            "expected wide chars in `{title}`"
        );
    });
}
