//! The first scenarios of the in-process harness: the start, the way out and the fixed deal.

use oxysol_tui::Screen;

use crate::support::board::start_klondike;
use crate::support::harness::Harness;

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

#[test]
fn the_same_seed_deals_the_same_game() {
    let mut first = Harness::new();
    start_klondike(&mut first);
    let mut second = Harness::new();
    start_klondike(&mut second);
    assert_eq!(second.lines(), first.lines());
}
