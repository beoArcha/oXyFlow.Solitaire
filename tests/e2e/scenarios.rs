//! The in-process scenarios of decision T-12, driven through the harness on fixed seeds: the
//! journey from the menu into a Klondike game and back, with the concrete board state asserted
//! after every step. Scenario 7, the binary smoke test, stays in `main.rs`.

use oxysol_core::PileRef;
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::{Modal, Screen, SoundCue};

use crate::support::board::{focus_tableau, header_line, play_seed_five_move, start_klondike};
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
fn klondike_draw_undo_redo_hint() {
    let mut h = Harness::new();
    start_klondike(&mut h);
    let header = header_line(&mut h);
    assert!(header.contains("seed 5"), "{header}");
    assert!(header.contains("Moves: 0"), "{header}");

    let mark = h.cue_count();
    play_seed_five_move(&mut h);
    let header = header_line(&mut h);
    assert!(header.contains("Moves: 1"), "{header}");
    assert!(h.text().contains("Cards moved."));
    assert_eq!(
        h.cues_since(mark),
        vec![SoundCue::CardPick, SoundCue::CardPlace, SoundCue::CardFlip]
    );
    assert!(h.app.board().marks().selected.is_none());

    let mark = h.cue_count();
    h.type_char('u');
    let header = header_line(&mut h);
    assert!(header.contains("Moves: 0"), "{header}");
    assert!(h.text().contains("Undone."));
    assert_eq!(h.cues_since(mark), vec![SoundCue::Undo]);

    let mark = h.cue_count();
    h.type_char('r');
    let header = header_line(&mut h);
    assert!(header.contains("Moves: 1"), "{header}");
    assert!(h.text().contains("Redone."));
    assert_eq!(h.cues_since(mark), vec![SoundCue::Undo]);

    let mark = h.cue_count();
    h.type_char('h');
    assert_eq!(h.cues_since(mark), vec![SoundCue::Hint]);
    let marks = h.app.board().marks();
    assert!(!marks.hints.is_empty(), "the hint marks its cards");
    assert!(
        marks
            .hints
            .iter()
            .any(|pos| pos.pile == PileRef::Tableau(3) || pos.pile == PileRef::Tableau(0)),
        "hinted cards were {:?}",
        marks.hints
    );
}

#[test]
fn an_illegal_move_shows_a_message_and_leaves_the_board_unchanged() {
    let mut h = Harness::new();
    start_klondike(&mut h);
    let initial = h.lines();

    let mark = h.cue_count();
    focus_tableau(&mut h, 3);
    h.press(KeyCode::Enter);
    let marks = h.app.board().marks();
    assert_eq!(
        marks.selected.map(|pos| pos.pile),
        Some(PileRef::Tableau(3))
    );
    let refusing = (0..7)
        .find(|&column| {
            PileRef::Tableau(column) != PileRef::Tableau(3)
                && !marks.targets.contains(&PileRef::Tableau(column))
        })
        .expect("seed 5 has a column that refuses the picked card");
    focus_tableau(&mut h, refusing);
    h.press(KeyCode::Enter);

    assert_eq!(
        h.cues_since(mark),
        vec![SoundCue::CardPick, SoundCue::Illegal]
    );
    let text = h.text();
    assert!(
        text.contains("Illegal move: the cards cannot go there."),
        "{text}"
    );
    let header = header_line(&mut h);
    assert!(header.contains("Moves: 0"), "{header}");
    assert_eq!(
        h.app.board().marks().selected.map(|pos| pos.pile),
        Some(PileRef::Tableau(3))
    );

    h.press(KeyCode::Esc);
    assert!(h.app.board().marks().selected.is_none());
    focus_tableau(&mut h, 0);
    assert_eq!(h.lines(), initial);
}

#[test]
fn the_same_seed_deals_the_same_game() {
    let mut first = Harness::new();
    start_klondike(&mut first);
    let mut second = Harness::new();
    start_klondike(&mut second);
    assert_eq!(second.lines(), first.lines());
}

#[test]
fn pause_stops_the_clock() {
    let mut h = Harness::new();
    start_klondike(&mut h);
    h.advance_secs(10);
    assert!(h.text().contains("seed 5 | Time 0:10"));
    h.type_char('p');
    assert_eq!(h.modal(), Some(&Modal::pause(true)));
    h.advance_secs(60);
    let paused = h.text();
    assert!(paused.contains("seed 5 | Time 0:10"), "{paused}");
    for suit in ['♥', '♠', '♦', '♣'] {
        assert!(!paused.contains(suit), "the paused board shows no {suit}");
    }
    h.press(KeyCode::Esc);
    assert!(h.modal().is_none());
    h.advance_secs(5);
    assert!(h.text().contains("seed 5 | Time 0:15"));
}
