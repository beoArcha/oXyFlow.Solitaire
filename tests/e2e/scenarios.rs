//! The in-process scenarios of decision T-12, driven through the harness on fixed seeds: the
//! journey from the menu into a Klondike game and back, with the concrete board state asserted
//! after every step. Scenario 7, the binary smoke test, stays in `main.rs`.

use std::path::Path;

use oxysol::storage::SqliteStorage;
use oxysol_core::{Move, PileRef, SessionRecord, Variant};
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::{Modal, Screen, SoundCue, Storage};

use crate::support::harness::Harness;

const KLONDIKE_ONE_LABEL: &str = "Klondike, Draw 1";

fn header_line(h: &mut Harness) -> String {
    h.lines()
        .into_iter()
        .find(|line| line.contains("seed "))
        .expect("the board header is drawn")
}

fn focus_pile(h: &mut Harness) -> Option<PileRef> {
    h.app.board().marks().focus.map(|pos| pos.pile)
}

fn focus_tableau(h: &mut Harness, column: u8) {
    let mut reached = false;
    let mut seen = None;
    for _ in 0..10 {
        seen = focus_pile(h);
        match seen {
            Some(PileRef::Tableau(current)) if current == column => {
                reached = true;
                break;
            }
            Some(PileRef::Tableau(current)) if current < column => h.press(KeyCode::Right),
            Some(PileRef::Tableau(_)) => h.press(KeyCode::Left),
            _ => break,
        }
    }
    assert!(
        reached,
        "column {column} was not reached; the cursor is on {seen:?}"
    );
}

fn start_klondike(h: &mut Harness) {
    h.press(KeyCode::Enter);
    assert_eq!(h.screen(), Screen::GameSelect);
    h.focus_variant(KLONDIKE_ONE_LABEL);
    h.press(KeyCode::Enter);
    assert_eq!(h.screen(), Screen::Board);
    h.draw();
    assert_eq!(focus_pile(h), Some(PileRef::Tableau(0)));
}

fn play_seed_five_move(h: &mut Harness) {
    focus_tableau(h, 3);
    h.press(KeyCode::Enter);
    let marks = h.app.board().marks();
    assert_eq!(
        marks.selected.map(|pos| pos.pile),
        Some(PileRef::Tableau(3))
    );
    assert!(marks.targets.contains(&PileRef::Tableau(0)));
    assert!(h.text().contains("Carrying:"));
    focus_tableau(h, 0);
    h.press(KeyCode::Enter);
}

fn saved_record(db_file: &Path) -> Option<SessionRecord> {
    let storage = SqliteStorage::open_file(db_file).expect("the saved database opens again");
    let saved = storage.load_game().expect("the saved game reads back");
    saved.map(|game| game.record)
}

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
fn a_saved_game_resumes_in_a_new_instance_and_the_same_seed_deals_the_same_game() {
    let folder = tempfile::tempdir().expect("a folder for the saved game");
    let mut first = Harness::open_at(folder.path());
    start_klondike(&mut first);
    let dealt = first.lines();
    play_seed_five_move(&mut first);
    assert!(header_line(&mut first).contains("Moves: 1"));
    let db_file = first.db_file().to_path_buf();
    drop(first);

    let record = saved_record(&db_file).expect("the move was saved");
    assert_eq!(
        record.variant,
        Variant::Klondike(oxysol_core::DrawCount::One)
    );
    assert_eq!(record.seed, 5);
    assert_eq!(
        record.moves,
        vec![Move::Transfer {
            from: PileRef::Tableau(3),
            to: PileRef::Tableau(0),
            count: 1
        }]
    );
    assert_eq!(record.cursor, 1);

    let mut resumed = Harness::open_at(folder.path());
    assert_eq!(resumed.screen(), Screen::MainMenu);
    let text = resumed.text();
    assert!(text.contains("Resume"), "{text}");
    resumed.press(KeyCode::Enter);
    assert_eq!(resumed.screen(), Screen::Board);
    let header = header_line(&mut resumed);
    assert!(header.contains("seed 5"), "{header}");
    assert!(header.contains("Moves: 1"), "{header}");
    assert_eq!(focus_pile(&mut resumed), Some(PileRef::Tableau(0)));

    let other_folder = tempfile::tempdir().expect("a folder for the same-seed deal");
    let mut same_seed = Harness::open_at(other_folder.path());
    start_klondike(&mut same_seed);
    assert_eq!(same_seed.lines(), dealt);
}

#[test]
fn a_corrupt_save_alerts_and_lands_on_the_menu() {
    let folder = tempfile::tempdir().expect("a folder for the corrupt save");
    let mut first = Harness::open_at(folder.path());
    start_klondike(&mut first);
    play_seed_five_move(&mut first);
    let db_file = first.db_file().to_path_buf();
    drop(first);

    let conn = rusqlite::Connection::open(&db_file).expect("the database opens for corrupting");
    conn.execute("UPDATE saved_game SET record = 'not json' WHERE id = 1", [])
        .expect("the saved record is corrupted");
    drop(conn);

    let mut alerted = Harness::open_at(folder.path());
    assert_eq!(alerted.screen(), Screen::MainMenu);
    assert_eq!(alerted.modal(), Some(&Modal::alert("common.error.resume")));
    alerted.press(KeyCode::Enter);
    assert!(alerted.modal().is_none());
    assert_eq!(alerted.screen(), Screen::MainMenu);
    drop(alerted);

    let storage = SqliteStorage::open_file(&db_file).expect("the database opens after the alert");
    assert!(
        matches!(storage.load_game(), Ok(None)),
        "the unusable save was discarded"
    );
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
