//! Playing a move by its snapshot code in a headless session (P8-78), beside the tests of the ids.

use oxysol_core::{DrawCount, Variant};

use super::{Headless, HeadlessConfig};
use crate::app::snapshot::ScreenKind;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);

fn board_session() -> Headless {
    let mut session = Headless::new(HeadlessConfig::default()).unwrap();
    session.start_game(KLONDIKE, Some(12345), true);
    session
}

#[test]
fn a_played_code_steps_one_frame_and_counts_one_move() {
    let mut session = board_session();
    let before = session.frame_id();
    session.play("S").unwrap();
    assert_eq!(session.frame_id(), before + 1);
    let stats = session.snapshot().game_stats;
    assert_eq!(stats.map(|stats| stats.moves), Some(1));
}

#[test]
fn a_refused_play_steps_no_frame_and_leaves_the_state_and_the_text_as_they_were() {
    let mut session = board_session();
    let before = session.snapshot();
    let text = session.text_frame();
    let frame_id = session.frame_id();

    let unreadable = session.play("T2-").unwrap_err();
    let illegal = session.play("W-F1").unwrap_err();

    assert!(
        unreadable.to_string().contains("cannot be read"),
        "{unreadable}"
    );
    assert!(
        illegal.to_string().contains("cannot be played"),
        "{illegal}"
    );
    assert_eq!(session.frame_id(), frame_id, "no frame was drawn");
    assert_eq!(session.snapshot(), before, "the state did not change");
    assert_eq!(session.text_frame(), text, "the screen did not change");
}

#[test]
fn a_play_without_a_board_names_the_screen_in_the_way() {
    let session = Headless::new(HeadlessConfig::default()).unwrap();
    let mut session = session;
    let error = session.play("S").unwrap_err();
    assert_eq!(
        error.to_string(),
        "play works only on the board; the main menu is shown now"
    );
    assert_eq!(session.snapshot().screen, ScreenKind::MainMenu);
    assert_eq!(session.frame_id(), 0);
}
