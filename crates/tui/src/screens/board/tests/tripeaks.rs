//! Board controller and rendering tests for TriPeaks: layout visibility of all three peaks,
//! stock, and waste at 100×30 and 130×40; non-color distinction between covered and playable
//! cards; cursor navigation; and accurate footer/guide labels in every focus state.

use std::collections::{HashSet, VecDeque};

use oxysol_core::{Move, PileRef, PyramidKind, Variant};
use ratatui::crossterm::event::KeyCode;
use ratatui::style::Modifier;

use super::*;
use crate::glyphs::Glyphs;
use crate::i18n::{Locale, set_locale};
use crate::screens::board::cursor::{Dir, closest, focusable};
use crate::screens::board::rows::{beside, in_next_row};
use crate::settings::{GlyphMode, Settings};
use crate::test_support::{PLAIN, TRUE_COLOR};

const SEED: u64 = 5;

fn peak(row: u8, index: u8) -> PileRef {
    PileRef::Pyramid { row, index }
}

fn board_at(size: (u16, u16), caps: crate::caps::TerminalCaps) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale: Locale::EnUs,
            moves_panel: false,
            ..Settings::for_caps(&caps)
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, caps, size.0, size.1);
    h.app.apply(Effect::Start {
        variant: Variant::TriPeaks,
        seed: Some(SEED),
        undo_allowed: true,
    });
    h.lines();
    h
}

fn text_at(lines: &[String], x: u16, y: u16, width: u16) -> String {
    lines[usize::from(y)]
        .chars()
        .skip(usize::from(x))
        .take(usize::from(width))
        .collect()
}

#[test]
fn the_cursor_starts_at_the_bottom_left_of_the_first_peak() {
    let h = start(Variant::TriPeaks, SEED);
    assert_eq!(cursor(&h), (peak(3, 0), 1));
}

#[test]
fn board_renders_all_three_peaks_stock_and_waste_at_100x30_and_130x40() {
    for size in [(100, 30), (130, 40)] {
        for (caps, mode) in [(TRUE_COLOR, GlyphMode::Unicode), (PLAIN, GlyphMode::Ascii)] {
            let mut h = board_at(size, caps);
            let lines = h.lines();
            assert_eq!(lines.len(), usize::from(size.1));
            let geometry = h
                .app
                .board()
                .placed()
                .expect("the piles are placed")
                .clone();
            let glyphs = Glyphs::new(mode);

            for tip in [peak(0, 0), peak(0, 1), peak(0, 2)] {
                let rect = geometry.pile(tip).expect("peak tip exists").slot;
                let back_row = text_at(&lines, rect.x, rect.y + 1, rect.width);
                assert!(
                    back_row.contains(glyphs.face_down),
                    "{size:?} {mode:?} {tip:?} should show back pattern on interior row: {back_row:?}"
                );
            }
            for index in 0..10u8 {
                let pile = peak(3, index);
                let rect = geometry.pile(pile).expect("bottom row exists").slot;
                let top = text_at(&lines, rect.x, rect.y, rect.width);
                assert!(
                    !top.contains(glyphs.face_down),
                    "{size:?} {mode:?} {pile:?} should be face up: {top:?}"
                );
            }
            let stock_rect = geometry.pile(PileRef::Stock).expect("stock exists").slot;
            let stock_bottom = text_at(
                &lines,
                stock_rect.x,
                stock_rect.bottom().saturating_sub(1),
                stock_rect.width,
            );
            assert!(
                stock_bottom.contains("x23"),
                "{size:?} {mode:?} stock badge missing: {stock_bottom:?}"
            );
            let waste_rect = geometry.pile(PileRef::Waste).expect("waste exists").slot;
            let waste_top = text_at(&lines, waste_rect.x, waste_rect.y, waste_rect.width);
            assert!(
                !waste_top.trim().is_empty() && !waste_top.contains(glyphs.face_down),
                "{size:?} {mode:?} waste card missing: {waste_top:?}"
            );
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn covered_cards_are_distinguishable_from_playable_cards_without_color() {
    for (caps, mode) in [(TRUE_COLOR, GlyphMode::Unicode), (PLAIN, GlyphMode::Ascii)] {
        let (playable_edge, blocked_edge) = if mode == GlyphMode::Ascii {
            ("|", ":")
        } else {
            ("│", "·")
        };
        let mut h = board_at((130, 40), caps);
        let lines = h.lines();
        let geometry = h
            .app
            .board()
            .placed()
            .expect("the piles are placed")
            .clone();
        let glyphs = Glyphs::new(mode);
        let buf = h.terminal.backend().buffer();

        for row in 0..3u8 {
            let rect = geometry.pile(peak(row, 0)).unwrap().slot;
            let edge = buf[(rect.x, rect.y + 1)].symbol();
            assert_eq!(edge, blocked_edge, "{mode:?} row {row}");
            let back_row = text_at(&lines, rect.x, rect.y + 1, rect.width);
            assert!(
                back_row.contains(glyphs.face_down),
                "{mode:?} row {row}: {back_row:?}"
            );
        }
        let playable_rect = geometry.pile(peak(3, 1)).unwrap().slot;
        assert_eq!(
            buf[(playable_rect.x, playable_rect.y + 1)].symbol(),
            playable_edge
        );
        assert!(
            !buf[(playable_rect.x + 1, playable_rect.y + 1)]
                .modifier
                .contains(Modifier::DIM)
        );
    }
}

#[test]
fn footer_and_guide_labels_match_every_focus_state() {
    let mut h = board_at((130, 40), TRUE_COLOR);
    let guide_text: String = h
        .lines()
        .iter()
        .map(|line| line.chars().skip(101).take(28).collect::<String>())
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        guide_text.contains("Clear all 28 cards from the three peaks"),
        "guide text: {guide_text:?}"
    );
    assert!(!guide_text.contains("run size"));
    assert!(!guide_text.contains("waste quick"));

    let playable = loop {
        if let Some(pile) = legal(&h).into_iter().find_map(|mv| match mv {
            Move::Transfer { from, .. } => Some(from),
            _ => None,
        }) {
            break pile;
        }
        h.type_char('s');
    };
    let unplayable = (0..10u8)
        .map(|i| peak(3, i))
        .find(|&p| {
            !legal(&h)
                .iter()
                .any(|mv| matches!(mv, Move::Transfer { from, .. } if *from == p))
        })
        .expect("has an unplayable bottom card");

    h.resize(200, 40);
    put_cursor(&mut h, playable);
    let text = h.text();
    assert!(text.contains("Now: Row 4, card "), "{text}");
    assert!(text.contains("Enter: to waste"), "{text}");
    assert!(!text.contains("Enter: pick up"), "{text}");
    assert!(text.contains("a: quick move"), "{text}");
    assert!(text.contains("turn stock"), "{text}");
    assert!(!text.contains("waste quick"), "{text}");
    assert!(!text.contains("change run size"), "{text}");

    let waste_before = pile_len(&h, PileRef::Waste);
    h.press(KeyCode::Enter);
    assert_eq!(moves_made(&h), 1);
    assert_eq!(pile_len(&h, PileRef::Waste), waste_before + 1);
    assert!(!board(&h).carrying());

    put_cursor(&mut h, unplayable);
    let blocked_do = h.lines().last().cloned().unwrap_or_default();
    assert!(!blocked_do.contains("Enter: to waste"), "{blocked_do}");
    assert!(!blocked_do.contains("Enter: pick up"), "{blocked_do}");
    assert!(!blocked_do.contains("a: quick move"), "{blocked_do}");
    assert!(blocked_do.contains("s: turn stock"), "{blocked_do}");

    put_cursor(&mut h, peak(0, 0));
    let covered_now = h.lines()[38].clone();
    assert!(
        covered_now.contains("Row 1, card 1: face-down card"),
        "{covered_now}"
    );
    h.press(KeyCode::Enter);
    assert_eq!(status(&h), Some("board.error.face_down"));

    put_cursor(&mut h, PileRef::Waste);
    let waste_lines = h.lines();
    assert!(
        waste_lines[38].contains("Now: Waste: "),
        "{}",
        waste_lines[38]
    );
    assert!(
        !waste_lines[39].contains("Enter: to waste"),
        "{}",
        waste_lines[39]
    );
    assert!(
        !waste_lines[39].contains("Enter: pick up"),
        "{}",
        waste_lines[39]
    );
    assert!(
        !waste_lines[39].contains("waste quick"),
        "{}",
        waste_lines[39]
    );

    put_cursor(&mut h, PileRef::Stock);
    let stock_lines = h.lines();
    assert!(
        stock_lines[38].contains("Now: Stock: face-down card"),
        "{}",
        stock_lines[38]
    );
    assert!(
        stock_lines[39].starts_with("Do: Enter: turn stock"),
        "{}",
        stock_lines[39]
    );
}

#[test]
fn up_and_down_walk_all_four_rows_from_columns_and_peaks_and_count_keys() {
    let mut h = start(Variant::TriPeaks, SEED);
    for col in [0u8, 1, 3, 4, 6, 8, 9] {
        let origin = peak(3, col);
        h.app.board_mut().pointer = Default::default();
        put_cursor(&mut h, origin);

        for expected_row in [2u8, 1, 0] {
            h.press(KeyCode::Up);
            assert_eq!(
                match cursor(&h).0 {
                    PileRef::Pyramid { row, .. } => Some(row),
                    _ => None,
                },
                Some(expected_row),
                "from {origin:?}, Up should step to row {expected_row}"
            );
        }
        for expected_row in [1u8, 2, 3] {
            h.press(KeyCode::Down);
            assert_eq!(
                match cursor(&h).0 {
                    PileRef::Pyramid { row, .. } => Some(row),
                    _ => None,
                },
                Some(expected_row),
                "from {origin:?}, Down should step back to row {expected_row}"
            );
        }
        assert_eq!(cursor(&h).0, origin, "RowWalk returns to {origin:?}");

        h.press(KeyCode::Down);
        assert!(
            matches!(cursor(&h).0, PileRef::Stock | PileRef::Waste),
            "one Down from {origin:?} reaches Stock or Waste, got {:?}",
            cursor(&h).0
        );
    }

    for tip_index in 0..3u8 {
        let origin = peak(0, tip_index);
        h.app.board_mut().pointer = Default::default();
        put_cursor(&mut h, origin);

        for expected_row in [1u8, 2, 3] {
            h.press(KeyCode::Down);
            assert_eq!(
                match cursor(&h).0 {
                    PileRef::Pyramid { row, .. } => Some(row),
                    _ => None,
                },
                Some(expected_row),
                "from {origin:?}, Down should step to row {expected_row}"
            );
        }
        h.press(KeyCode::Down);
        assert!(
            matches!(cursor(&h).0, PileRef::Stock | PileRef::Waste),
            "four Down presses from {origin:?} reach Stock or Waste, got {:?}",
            cursor(&h).0
        );
        for expected_row in [3u8, 2, 1, 0] {
            h.press(KeyCode::Up);
            assert_eq!(
                match cursor(&h).0 {
                    PileRef::Pyramid { row, .. } => Some(row),
                    _ => None,
                },
                Some(expected_row),
                "from base back to {origin:?}, Up should step to row {expected_row}"
            );
        }
        assert_eq!(cursor(&h).0, origin, "RowWalk returns to {origin:?}");
    }
}

#[test]
fn up_and_down_cross_peak_gaps_and_partly_or_wholly_empty_rows() {
    let mut h = start(Variant::TriPeaks, SEED);
    let geometry = placed(&h);

    for gap in [peak(2, 3), peak(2, 6)] {
        h.app.board_mut().pointer = Default::default();
        put_cursor(&mut h, gap);
        h.press(KeyCode::Up);
        assert!(
            matches!(cursor(&h).0, PileRef::Pyramid { row: 1, .. }),
            "Up from {gap:?} lands on row 1 beside the gap, got {:?}",
            cursor(&h).0
        );
        h.press(KeyCode::Down);
        assert_eq!(cursor(&h).0, gap, "Down returns to {gap:?}");
    }

    let mut piles = session(&h).game().piles();
    for snapshot in &mut piles {
        if matches!(snapshot.pile, PileRef::Pyramid { row: 2, .. }) {
            snapshot.cards.clear();
        }
    }
    let above_empty = in_next_row(
        Variant::TriPeaks,
        &piles,
        &geometry,
        peak(3, 1),
        peak(3, 1),
        false,
    );
    assert!(
        matches!(above_empty, Some(PileRef::Pyramid { row: 1, .. })),
        "wholly empty row 2 is skipped going Up: {above_empty:?}"
    );
    let below_empty = in_next_row(
        Variant::TriPeaks,
        &piles,
        &geometry,
        above_empty.expect("row 1 card exists"),
        peak(3, 1),
        true,
    );
    assert_eq!(
        below_empty,
        Some(peak(3, 1)),
        "wholly empty row 2 is skipped going Down and returns to aim"
    );

    let mut partial = session(&h).game().piles();
    for snapshot in &mut partial {
        if matches!(
            snapshot.pile,
            PileRef::Pyramid {
                row: 1,
                index: 0 | 1,
            }
        ) {
            snapshot.cards.clear();
        }
    }
    let side = in_next_row(
        Variant::TriPeaks,
        &partial,
        &geometry,
        peak(2, 1),
        peak(2, 1),
        false,
    );
    assert_eq!(
        side,
        Some(peak(1, 2)),
        "partly empty row 1 picks the nearest remaining card"
    );
}

#[test]
fn every_focusable_pile_in_tripeaks_is_reachable_by_arrows() {
    let mut h = start(Variant::TriPeaks, SEED);
    let piles = session(&h).game().piles();
    let expected: HashSet<PileRef> = piles
        .iter()
        .filter(|snapshot| focusable(Variant::TriPeaks, snapshot))
        .map(|snapshot| snapshot.pile)
        .collect();
    assert_eq!(expected.len(), 30);
    let start_pile = cursor(&h).0;
    let mut seen = HashSet::from([start_pile]);
    let mut queue = VecDeque::from([start_pile]);
    while let Some(pile) = queue.pop_front() {
        for key in [KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right] {
            h.app.board_mut().pointer = Default::default();
            put_cursor(&mut h, pile);
            h.press(key);
            let next = cursor(&h).0;
            if seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    assert_eq!(seen, expected);
}

#[test]
fn tripeaks_removal_and_history_focus_stay_unchanged() {
    let mut h = start(Variant::TriPeaks, SEED);
    let playable = loop {
        if let Some(pile) = legal(&h).into_iter().find_map(|mv| match mv {
            Move::Transfer {
                from,
                to: PileRef::Waste,
                count: 1,
            } => Some(from),
            _ => None,
        }) {
            break pile;
        }
        h.type_char('s');
    };
    put_cursor(&mut h, playable);
    h.press(KeyCode::Enter);
    let geometry = placed(&h);
    let piles_after = session(&h).game().piles();
    assert_eq!(
        Some(cursor(&h).0),
        closest(Variant::TriPeaks, &piles_after, &geometry, playable)
    );

    put_cursor(&mut h, peak(0, 0));
    h.type_char('u');
    assert_eq!(
        cursor(&h).0,
        peak(0, 0),
        "undo in TriPeaks does not jump off a covered card"
    );
    h.type_char('r');
    assert_eq!(
        cursor(&h).0,
        peak(0, 0),
        "redo in TriPeaks does not jump off a covered card"
    );
}

#[test]
fn golf_and_other_games_keep_geometry_up_and_down_navigation() {
    let row_arrow_variants: Vec<Variant> = Variant::DEFINED
        .into_iter()
        .filter(|variant| variant.rules().facts().pyramid != PyramidKind::None)
        .collect();
    assert_eq!(
        row_arrow_variants,
        vec![
            Variant::Pyramid(oxysol_core::PyramidRules::Relaxed),
            Variant::Pyramid(oxysol_core::PyramidRules::Classic),
            Variant::TriPeaks,
        ]
    );

    let mut golf = start(Variant::Golf, SEED);
    put_cursor(&mut golf, PileRef::Tableau(0));
    golf.press(KeyCode::Up);
    assert_eq!(
        cursor(&golf),
        (PileRef::Tableau(0), 2),
        "Golf Up deepens inside column"
    );

    let cases = [
        (Variant::Golf, PileRef::Stock, KeyCode::Down, Dir::Down),
        (
            Variant::Klondike(oxysol_core::DrawCount::One),
            PileRef::Stock,
            KeyCode::Down,
            Dir::Down,
        ),
        (
            Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
            PileRef::Cell(0),
            KeyCode::Down,
            Dir::Down,
        ),
    ];
    for (variant, origin, key, dir) in cases {
        let mut h = start(variant, SEED);
        let geometry = placed(&h);
        let piles = session(&h).game().piles();
        let expected = beside(variant, &piles, &geometry, origin, dir);
        put_cursor(&mut h, origin);
        h.press(key);
        assert_eq!(
            Some(cursor(&h).0),
            expected,
            "{variant:?} {origin:?} {key:?}"
        );
    }
}
