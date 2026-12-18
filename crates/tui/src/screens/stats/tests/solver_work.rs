//! The solver work animation in the statistics: the progress line over the 200 ms tick, reduced
//! motion, ASCII and layout at 100 x 30.

use std::time::Duration;

use super::support::three_games;
use crate::caps::TerminalCaps;
use crate::glyphs::is_wgl4;
use crate::i18n::{Locale, set_locale, t};
use crate::input::Input;
use crate::settings::Settings;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};
use crate::widgets::solver_work::INTERFACE_TICK;

const WIDTH: u16 = 100;
const HEIGHT: u16 = 30;

fn harness(locale: Locale, caps: TerminalCaps, reduced_motion: bool) -> Harness {
    let mut storage = three_games();
    storage.settings = Some(Settings {
        locale,
        reduced_motion,
        ..Settings::for_caps(&caps)
    });
    let mut h = Harness::with(storage, caps, WIDTH, HEIGHT);
    h.open_menu_entry("stats");
    h.solver.borrow_mut().held = true;
    h.type_char('W');
    h.lines();
    set_locale(locale);
    h
}

fn advance(h: &mut Harness, by: Duration) {
    h.now += by;
    h.send(Input::Tick);
}

fn status_line(h: &mut Harness) -> String {
    let lines = h.lines();
    lines[lines.len() - 2].clone()
}

#[test]
fn the_progress_line_animates_and_stands_still_with_reduced_motion() {
    let mut moving = harness(Locale::EnUs, TRUE_COLOR, false);
    let first = status_line(&mut moving);
    assert!(first.contains("Checking winnable: 0 of 3"), "{first}");
    advance(&mut moving, INTERFACE_TICK);
    let second = status_line(&mut moving);
    assert_ne!(first, second, "{first:?} -> {second:?}");
    assert!(second.contains("Checking winnable: 0 of 3"), "{second}");

    let mut still = harness(Locale::EnUs, TRUE_COLOR, true);
    let first = status_line(&mut still);
    assert!(
        first.contains('●') && first.contains("Checking winnable"),
        "{first}"
    );
    advance(&mut still, INTERFACE_TICK);
    assert_eq!(status_line(&mut still), first);
}

#[test]
fn the_progress_line_uses_ascii_glyphs_and_keeps_the_word() {
    let mut ascii = harness(Locale::EnUs, PLAIN, false);
    let first = status_line(&mut ascii);
    assert!(
        first.is_ascii() && first.contains("Checking winnable"),
        "{first}"
    );
    advance(&mut ascii, INTERFACE_TICK);
    let second = status_line(&mut ascii);
    assert_ne!(first, second, "{first:?} -> {second:?}");
    assert!(second.is_ascii(), "{second}");
}

#[test]
fn the_working_statistics_fit_100_by_30_in_every_offered_locale() {
    for locale in Locale::offered() {
        let mut h = harness(locale, TRUE_COLOR, false);
        let lines = h.lines();
        let text = lines.join("\n");
        for ch in text.chars() {
            assert!(ch.is_ascii() || is_wgl4(ch), "{locale:?}: {ch:?}");
        }
        assert!(
            lines
                .iter()
                .all(|line| line.trim_end().chars().count() <= usize::from(WIDTH)),
            "{locale:?}: {text}"
        );
        assert!(!text.contains("stats."), "{locale:?}: {text}");
        let running = t("stats.check.running");
        let prefix = running.split('{').next().unwrap_or_default().trim();
        assert!(
            prefix.is_empty() || text.contains(prefix),
            "{locale:?}: {text}"
        );
    }
    set_locale(Locale::EnUs);
}
