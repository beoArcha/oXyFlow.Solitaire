//! The solver work animation in the search for a winnable deal: the running line over the 200 ms
//! tick, reduced motion, ASCII and layout at 100 x 30.

use std::time::Duration;

use ratatui::layout::Rect;

use super::TextDialog;
use crate::app::Modal;
use crate::caps::TerminalCaps;
use crate::glyphs::is_wgl4;
use crate::i18n::{Locale, set_locale, t};
use crate::input::Input;
use crate::layout::InterfaceSize;
use crate::screens::Effect;
use crate::settings::Settings;
use crate::solver::Lane;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};
use crate::widgets::solver_work::INTERFACE_TICK;

const WIDTH: u16 = 100;
const HEIGHT: u16 = 30;

fn harness(locale: Locale, caps: TerminalCaps, reduced_motion: bool) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale,
            winnable_only: true,
            reduced_motion,
            ..Settings::for_caps(&caps)
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, caps, WIDTH, HEIGHT);
    h.solver.borrow_mut().held = true;
    h.start_first_game();
    set_locale(locale);
    h
}

fn advance(h: &mut Harness, by: Duration) {
    h.now += by;
    h.send(Input::Tick);
    h.lines();
}

fn open_search(mut h: Harness) -> Harness {
    advance(&mut h, Duration::from_millis(500));
    assert!(
        matches!(h.app.modal(), Some(Modal::Text(TextDialog::Search(_)))),
        "{}",
        h.text()
    );
    h
}

fn running_line(h: &mut Harness) -> String {
    h.lines()
        .into_iter()
        .find(|line| line.contains("Looking for a winnable deal"))
        .unwrap_or_default()
}

#[test]
fn the_running_line_animates_and_stands_still_with_reduced_motion() {
    let mut moving = open_search(harness(Locale::EnUs, TRUE_COLOR, false));
    let first = running_line(&mut moving);
    assert!(
        first.contains("Looking for a winnable deal of Klondike, Draw 1..."),
        "{first}"
    );
    advance(&mut moving, INTERFACE_TICK);
    let second = running_line(&mut moving);
    assert_ne!(first, second, "{first:?} -> {second:?}");
    assert!(second.contains("Looking for a winnable deal"), "{second}");

    let mut still = open_search(harness(Locale::EnUs, TRUE_COLOR, true));
    let first = running_line(&mut still);
    assert!(
        first.contains('●') && first.contains("Looking for a winnable deal"),
        "{first}"
    );
    advance(&mut still, INTERFACE_TICK);
    assert_eq!(running_line(&mut still), first);
}

#[test]
fn the_running_line_uses_ascii_glyphs_and_keeps_the_word() {
    let mut ascii = open_search(harness(Locale::EnUs, PLAIN, false));
    let first = running_line(&mut ascii);
    assert!(
        first.is_ascii() && first.contains("Looking for a winnable deal"),
        "{first}"
    );
    advance(&mut ascii, INTERFACE_TICK);
    let second = running_line(&mut ascii);
    assert_ne!(first, second, "{first:?} -> {second:?}");
    assert!(second.is_ascii(), "{second}");
}

fn modal_geometry(h: &Harness) -> Rect {
    let Some(Modal::Text(dialog)) = h.app.modal() else {
        panic!("the search dialog is open");
    };
    dialog
        .geometry_for(Rect::new(0, 0, WIDTH, HEIGHT), InterfaceSize::default())
        .frame
}

#[test]
fn the_running_line_shows_time_and_esc_stop_after_a_second_with_reduced_motion_too() {
    let mut moving = open_search(harness(Locale::EnUs, TRUE_COLOR, false));
    let before = running_line(&mut moving);
    assert!(
        before.contains("Looking for a winnable deal") && !before.contains("Esc to stop"),
        "{before}"
    );
    advance(&mut moving, Duration::from_millis(600));
    let after = moving.text();
    assert!(
        after.contains("Looking for a winnable deal") && after.contains("1 s, Esc to stop"),
        "{after}"
    );

    let mut still = open_search(harness(Locale::EnUs, TRUE_COLOR, true));
    advance(&mut still, Duration::from_millis(600));
    let text = still.text();
    assert!(
        text.contains('●') && text.contains("1 s, Esc to stop"),
        "{text}"
    );
}

#[test]
fn the_search_stops_by_key_and_by_mouse_and_the_next_question_starts() {
    let mut by_key = open_search(harness(Locale::EnUs, TRUE_COLOR, false));
    advance(&mut by_key, Duration::from_millis(600));
    by_key.press(ratatui::crossterm::event::KeyCode::Esc);
    assert!(by_key.app.modal().is_none());
    assert!(by_key.solver.borrow().cancelled.contains(&Lane::Deals));
    assert_eq!(by_key.solver.borrow().pending(), 0);
    let asked = by_key.solver.borrow().submitted.len();
    by_key.app.apply(Effect::Start {
        variant: oxysol_core::Variant::Klondike(oxysol_core::DrawCount::One),
        seed: None,
        undo_allowed: true,
    });
    assert!(by_key.solver.borrow().submitted.len() > asked);

    let mut by_mouse = open_search(harness(Locale::EnUs, TRUE_COLOR, false));
    advance(&mut by_mouse, Duration::from_millis(600));
    let (column, row) = by_mouse.find("Cancel").expect("the cancel button is drawn");
    by_mouse.click(column + 1, row);
    assert!(by_mouse.app.modal().is_none());
    assert!(by_mouse.solver.borrow().cancelled.contains(&Lane::Deals));
    assert_eq!(by_mouse.solver.borrow().pending(), 0);
    let asked = by_mouse.solver.borrow().submitted.len();
    by_mouse.app.apply(Effect::Start {
        variant: oxysol_core::Variant::Klondike(oxysol_core::DrawCount::One),
        seed: None,
        undo_allowed: true,
    });
    assert!(by_mouse.solver.borrow().submitted.len() > asked);
}

#[test]
fn the_working_search_fits_100_by_30_in_every_offered_locale() {
    for locale in Locale::offered() {
        let mut h = open_search(harness(locale, TRUE_COLOR, false));
        advance(&mut h, Duration::from_millis(600));
        let frame = modal_geometry(&h);
        assert!(
            frame.right() <= WIDTH && frame.bottom() <= HEIGHT,
            "{locale:?}: {frame:?}"
        );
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
        assert!(!text.contains("common."), "{locale:?}: {text}");
        let running = t("common.search.running");
        let prefix = running.split('{').next().unwrap_or_default().trim();
        assert!(
            prefix.is_empty() || text.contains(prefix),
            "{locale:?}: {text}"
        );
        let esc = t("help.key.esc");
        let stop = crate::i18n::tf(
            "common.search.work_stop",
            &[("seconds", "1"), ("key", esc.as_ref())],
        );
        let stop: &str = stop.as_ref();
        assert!(text.contains(stop), "{locale:?}: {text}");
    }
    set_locale(Locale::EnUs);
}
