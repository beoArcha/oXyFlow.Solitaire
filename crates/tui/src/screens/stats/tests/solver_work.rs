//! The solver work animation in the statistics: the progress line over the 200 ms tick, reduced
//! motion, ASCII and layout at 100 x 30.

use std::time::Duration;

use super::support::three_games;
use crate::caps::TerminalCaps;
use crate::clock::INTERFACE_TICK;
use crate::i18n::{Locale, set_locale, t};
use crate::input::Input;
use crate::settings::Settings;
use crate::solver::Lane;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR, is_wgl4_or_locale_script};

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
    let buttons_end = lines
        .iter()
        .rposition(|line| line.contains(']') || line.contains('◄'))
        .unwrap_or_default();
    lines.get(buttons_end + 1).cloned().unwrap_or_default()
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
fn the_progress_line_shows_time_and_stop_after_a_second_with_reduced_motion_too() {
    let mut moving = harness(Locale::EnUs, TRUE_COLOR, false);
    let before = status_line(&mut moving);
    assert!(!before.contains("t to stop"), "{before}");
    advance(&mut moving, Duration::from_millis(1200));
    let after = status_line(&mut moving);
    assert!(
        after.contains("Checking winnable: 0 of 3") && after.contains("1 s, t to stop"),
        "{after}"
    );

    let mut still = harness(Locale::EnUs, TRUE_COLOR, true);
    advance(&mut still, Duration::from_millis(1200));
    let text = status_line(&mut still);
    assert!(
        text.contains('●') && text.contains("1 s, t to stop"),
        "{text}"
    );
}

#[test]
fn the_check_stops_by_key_and_by_mouse_and_the_next_question_starts() {
    let mut by_key = harness(Locale::EnUs, TRUE_COLOR, false);
    by_key.type_char('t');
    assert!(by_key.solver.borrow().cancelled.contains(&Lane::Deals));
    assert_eq!(by_key.solver.borrow().pending(), 0);
    assert!(!status_line(&mut by_key).contains("Checking winnable"));
    let asked = by_key.solver.borrow().submitted.len();
    by_key.type_char('W');
    assert_eq!(by_key.solver.borrow().submitted.len(), asked * 2);

    let mut by_mouse = harness(Locale::EnUs, TRUE_COLOR, false);
    advance(&mut by_mouse, Duration::from_millis(1200));
    let (column, row) = by_mouse.find("t to stop").expect("the stop text is drawn");
    by_mouse.click(column, row);
    assert!(by_mouse.solver.borrow().cancelled.contains(&Lane::Deals));
    assert_eq!(by_mouse.solver.borrow().pending(), 0);
    assert!(!status_line(&mut by_mouse).contains("Checking winnable"));
    let asked = by_mouse.solver.borrow().submitted.len();
    by_mouse.type_char('W');
    assert_eq!(by_mouse.solver.borrow().submitted.len(), asked * 2);
}

#[test]
fn the_working_statistics_fit_100_by_30_in_every_offered_locale() {
    for locale in Locale::offered() {
        let mut h = harness(locale, TRUE_COLOR, false);
        advance(&mut h, Duration::from_millis(1200));
        let lines = h.lines();
        let text = lines.join("\n");
        for ch in text.chars() {
            assert!(is_wgl4_or_locale_script(ch), "{locale:?}: {ch:?}");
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
        let stop = crate::i18n::tf("stats.check.work_stop", &[("seconds", "1"), ("key", "t")]);
        let stop: &str = stop.as_ref();
        assert!(text.contains(stop), "{locale:?}: {text}");
    }
    set_locale(Locale::EnUs);
}
