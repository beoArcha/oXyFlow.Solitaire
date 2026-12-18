//! The solver work animation on the board: the chosen deal check, the O-115 check and its status
//! note, movement over the 200 ms tick, reduced motion, ASCII and layout at 100 x 30.

use std::time::Duration;

use oxysol_core::{DrawCount, Variant};

use crate::caps::TerminalCaps;
use crate::glyphs::is_wgl4;
use crate::i18n::{Locale, set_locale, t};
use crate::input::Input;
use crate::screens::Effect;
use crate::settings::Settings;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};
use crate::widgets::solver_work::INTERFACE_TICK;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const SEED: u64 = 5;

fn harness(locale: Locale, caps: TerminalCaps, reduced_motion: bool, size: (u16, u16)) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale,
            reduced_motion,
            ..Settings::for_caps(&caps)
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, caps, size.0, size.1);
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(SEED),
        undo_allowed: false,
    });
    h.solver.borrow_mut().held = true;
    h.lines();
    set_locale(locale);
    h
}

fn advance(h: &mut Harness, by: Duration) {
    h.now += by;
    h.send(Input::Tick);
}

fn line_with(h: &mut Harness, needle: &str) -> String {
    h.lines()
        .into_iter()
        .find(|line| line.contains(needle))
        .unwrap_or_default()
}

fn here_harness(
    locale: Locale,
    caps: TerminalCaps,
    reduced_motion: bool,
    size: (u16, u16),
) -> Harness {
    let mut h = harness(locale, caps, reduced_motion, size);
    h.solver.borrow_mut().release(1);
    h.send(Input::Tick);
    h.type_char('s');
    h.type_char('w');
    h.lines();
    h
}

#[test]
fn the_chosen_deal_check_animates_and_stands_still_with_reduced_motion() {
    let mut moving = harness(Locale::EnUs, TRUE_COLOR, false, (130, 40));
    let first = line_with(&mut moving, "This deal:");
    assert!(first.contains("checking..."), "{first}");
    advance(&mut moving, INTERFACE_TICK);
    let second = line_with(&mut moving, "This deal:");
    assert_ne!(first, second, "{first:?} -> {second:?}");
    assert!(second.contains("checking..."), "{second}");

    let mut still = harness(Locale::EnUs, TRUE_COLOR, true, (130, 40));
    let first = line_with(&mut still, "This deal:");
    assert!(
        first.contains('●') && first.contains("checking..."),
        "{first}"
    );
    advance(&mut still, INTERFACE_TICK);
    assert_eq!(line_with(&mut still, "This deal:"), first);
}

#[test]
fn the_o115_check_in_the_header_animates_and_uses_ascii() {
    let mut moving = here_harness(Locale::EnUs, TRUE_COLOR, false, (130, 40));
    let first = line_with(&mut moving, "From here:");
    assert!(first.contains("checking..."), "{first}");
    advance(&mut moving, INTERFACE_TICK);
    let second = line_with(&mut moving, "From here:");
    assert_ne!(first, second, "{first:?} -> {second:?}");

    let mut ascii = here_harness(Locale::EnUs, PLAIN, false, (130, 40));
    let first = line_with(&mut ascii, "From here:");
    assert!(first.is_ascii() && first.contains("checking..."), "{first}");
    advance(&mut ascii, INTERFACE_TICK);
    let second = line_with(&mut ascii, "From here:");
    assert_ne!(first, second, "{first:?} -> {second:?}");
    assert!(second.is_ascii(), "{second}");

    let mut still = here_harness(Locale::EnUs, TRUE_COLOR, true, (130, 40));
    let first = line_with(&mut still, "From here:");
    assert!(
        first.contains('●') && first.contains("checking..."),
        "{first}"
    );
    advance(&mut still, INTERFACE_TICK);
    assert_eq!(line_with(&mut still, "From here:"), first);
}

#[test]
fn the_o115_status_note_animates_and_stands_still_with_reduced_motion() {
    for (locale, reduced_motion, expect_still) in
        [(Locale::EnUs, false, false), (Locale::EnUs, true, true)]
    {
        let mut h = here_harness(locale, TRUE_COLOR, reduced_motion, (100, 30));
        set_locale(locale);
        let first = line_with(&mut h, "Checking if it is winnable");
        assert!(!first.is_empty(), "{}", h.text());
        if expect_still {
            assert!(first.contains('●'), "{first}");
        }
        advance(&mut h, INTERFACE_TICK);
        let second = line_with(&mut h, "Checking if it is winnable");
        if expect_still {
            assert_eq!(first, second);
        } else {
            assert_ne!(first, second, "{first:?} -> {second:?}");
        }
    }
    let mut ascii = here_harness(Locale::EnUs, PLAIN, false, (100, 30));
    let first = line_with(&mut ascii, "Checking if it is winnable");
    assert!(first.is_ascii() && !first.is_empty(), "{first}");
    advance(&mut ascii, INTERFACE_TICK);
    let second = line_with(&mut ascii, "Checking if it is winnable");
    assert_ne!(first, second, "{first:?} -> {second:?}");
    assert!(second.is_ascii(), "{second}");
}

#[test]
fn the_working_board_fits_100_by_30_in_every_offered_locale() {
    for locale in Locale::offered() {
        let mut h = here_harness(locale, TRUE_COLOR, false, (100, 30));
        let lines = h.lines();
        let text = lines.join("\n");
        for ch in text.chars() {
            assert!(ch.is_ascii() || is_wgl4(ch), "{locale:?}: {ch:?}");
        }
        assert!(
            lines
                .iter()
                .all(|line| line.trim_end().chars().count() <= 100),
            "{locale:?}: {text}"
        );
        let checking = t("board.header.answer_checking");
        let asked = t("board.status.winnable_asked");
        assert!(
            text.contains(&*checking) || text.contains(&*asked),
            "{locale:?}: {text}"
        );
    }
    set_locale(Locale::EnUs);
}
