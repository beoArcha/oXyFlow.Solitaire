//! The first scenarios of the in-process harness: the start, the way out and the fixed deal.

use std::time::Duration;

use oxysol_core::{DrawCount, Variant};
use oxysol_tui::Screen;

use crate::support::board::{assert_shown, folder, returning, start_klondike};
use crate::support::harness::{Harness, Setup};

#[test]
fn start_opens_the_menu_and_quit_ends_the_app() {
    let mut h = Harness::new();
    assert_eq!(h.screen(), Screen::MainMenu);
    let text = h.text();
    assert!(text.contains("New game"), "{text}");
    assert!(!h.should_quit());
    assert!(h.click_text("Quit"), "the Quit entry is drawn: {text}");
    let text = h.text();
    assert!(text.contains("Quit oXySol?"), "{text}");
    assert!(!h.should_quit());
    assert!(h.click_text("Yes"), "the Yes button is drawn: {text}");
    assert!(h.should_quit());
}

/// The time a slow start takes must not show, or two harnesses with the same game differ.
#[test]
fn a_game_dealt_at_the_start_counts_its_time_on_the_harness_clock() {
    let folder = folder();
    let mut h = Setup {
        start_game: Some(Variant::Klondike(DrawCount::One)),
        ..returning(|_| {})
    }
    .open(folder.path());
    let last_moment = Duration::from_nanos(1);
    h.advance(Duration::from_secs(1) - last_moment);
    assert_shown(&mut h, "Time 0:00");
    h.advance(last_moment);
    assert_shown(&mut h, "Time 0:01");
}

#[test]
fn the_same_seed_deals_the_same_game() {
    let mut first = Harness::new();
    start_klondike(&mut first);
    let mut second = Harness::new();
    start_klondike(&mut second);
    assert_eq!(second.lines(), first.lines());
}
