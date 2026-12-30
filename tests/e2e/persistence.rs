//! What a second start of the program finds on the real database of the first one.

use std::fs;
use std::path::Path;

use oxysol::paths::{AppPaths, PORTABLE_DATA_DIR, PORTABLE_MARKER, StorageMode};
use oxysol::storage::{SqliteStorage, quarantine_path};
use oxysol_core::{DrawCount, GameOptions, PileRef, SessionRecord, Variant};
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::i18n;
use oxysol_tui::{AssistCounters, Modal, Screen, Storage};

use crate::support::board::{
    KLONDIKE_ONE_LABEL, drag, focus_pile, header_line, play_seed_five_move, start_klondike,
};
use crate::support::harness::{Harness, Setup};

fn run(folder: &Path) -> Harness {
    Setup {
        durable_storage: true,
        ..Setup::at_minimum_size()
    }
    .open(folder)
}

fn record(h: &Harness) -> SessionRecord {
    let session = h.app.board().session();
    session.expect("a game is on the board").record()
}

#[test]
fn j_per_01_a_game_with_undo_resumes_by_keys_in_a_second_run() {
    let folder = tempfile::tempdir().expect("a folder for the saved game");
    let mut first = run(folder.path());
    start_klondike(&mut first);
    first.advance_secs(40);
    play_seed_five_move(&mut first);
    for key in ['u', 'r', 'h'] {
        first.type_char(key);
    }
    first.advance_secs(2);
    let played = record(&first);
    let assist = AssistCounters {
        manual: 1,
        hints: 1,
        undos: 1,
        ..AssistCounters::default()
    };
    assert_eq!(first.app.board().assist(), assist);
    first.type_char('q');
    first.press(KeyCode::Left);
    first.press(KeyCode::Enter);
    assert!(first.should_quit());
    drop(first);

    let mut second = run(folder.path());
    assert_eq!(second.screen(), Screen::MainMenu);
    let menu = second.text();
    assert!(
        menu.contains("► Resume: Klondike, Draw 1, 0:42, Moves 1"),
        "{menu}"
    );
    second.press(KeyCode::Enter);

    assert_eq!(second.screen(), Screen::Board);
    second.draw();
    assert_eq!(focus_pile(&mut second), Some(PileRef::Tableau(0)));
    assert_eq!(record(&second), played);
    assert_eq!((played.seed, played.cursor), (5, 1));
    assert_eq!(played.variant, Variant::Klondike(DrawCount::One));
    let board = second.app.board();
    assert!(board.undo_allowed());
    assert_eq!(board.restarts(), 0);
    assert_eq!(board.assist(), assist);
    let header = header_line(&mut second);
    for part in ["seed 5", "Time 0:42", "Moves: 1"] {
        assert!(header.contains(part), "{part}: {header}");
    }
    second.type_char('u');
    assert!(header_line(&mut second).contains("Moves: 0"));
}

#[test]
fn j_per_01_a_restarted_game_without_undo_resumes_by_mouse_in_a_second_run() {
    let folder = tempfile::tempdir().expect("a folder for the saved game");
    let mut first = run(folder.path());
    for target in ["New game", "u: Undo", KLONDIKE_ONE_LABEL] {
        assert!(first.click_text(target), "{target}: {}", first.text());
    }
    assert_eq!(first.screen(), Screen::Board);
    let (from, to) = (PileRef::Tableau(3), PileRef::Tableau(0));
    drag(&mut first, from, to);
    assert!(header_line(&mut first).contains("Moves: 1"));
    first.type_char('R');
    assert!(first.click_text("Yes"), "{}", first.text());
    assert!(header_line(&mut first).contains("Moves: 0"));
    drag(&mut first, from, to);
    let played = record(&first);
    let assist = first.app.board().assist();
    first.type_char('q');
    assert!(first.click_text("Yes"), "{}", first.text());
    assert!(first.should_quit());
    drop(first);

    let mut second = run(folder.path());
    assert!(second.click_text("Resume"), "{}", second.text());

    assert_eq!(second.screen(), Screen::Board);
    assert_eq!(record(&second), played);
    let board = second.app.board();
    assert!(!board.undo_allowed());
    assert_eq!(board.restarts(), 1);
    assert_eq!(board.assist(), assist);
    let header = header_line(&mut second);
    for part in ["Moves: 1", "No undo", "Restarts: 1"] {
        assert!(header.contains(part), "{part}: {header}");
    }
    second.type_char('u');
    assert!(second.text().contains("Undo is off in this game."));
    assert_eq!(record(&second), played);
}

/// Answers the alert `key` with a click on its button and requires the main menu below it.
fn click_the_alert_away(h: &mut Harness, key: &'static str) {
    assert_eq!(h.modal(), Some(&Modal::alert(key)));
    let text = h.text();
    let message = i18n::t(key);
    let start: Vec<&str> = message.split(' ').take(3).collect();
    assert!(text.contains(&start.join(" ")), "{text}");
    assert!(h.click_text("OK"), "{text}");
    assert!(h.modal().is_none());
    assert_eq!(h.screen(), Screen::MainMenu);
    assert!(!h.text().contains("Resume"));
}

#[test]
fn j_per_02_a_corrupt_save_alerts_and_is_discarded() {
    let folder = tempfile::tempdir().expect("a folder for the corrupt save");
    let mut first = run(folder.path());
    start_klondike(&mut first);
    play_seed_five_move(&mut first);
    let db_file = first.db_file().to_path_buf();
    drop(first);
    let conn = rusqlite::Connection::open(&db_file).expect("the database opens for corrupting");
    conn.execute(
        "UPDATE saved_games SET record = 'not json' WHERE game_id = 1",
        [],
    )
    .expect("the saved record is corrupted");
    drop(conn);

    let mut alerted = run(folder.path());
    click_the_alert_away(&mut alerted, "common.error.resume");
    drop(alerted);

    let storage = SqliteStorage::open_file(&db_file).expect("the database opens after the alert");
    assert!(matches!(storage.load_game(), Ok(None)));
}

#[test]
fn j_per_02_a_damaged_database_is_set_aside_and_an_empty_one_opens() {
    let folder = tempfile::tempdir().expect("a folder for the damaged database");
    let db_file = AppPaths::in_dir(folder.path()).database_file();
    let damaged = b"not a database".repeat(80);
    fs::write(&db_file, &damaged).expect("the damaged file");

    let mut alerted = run(folder.path());
    click_the_alert_away(&mut alerted, "common.error.database_damaged");
    drop(alerted);

    let kept = fs::read(quarantine_path(&db_file)).expect("the file that was set aside");
    assert_eq!(kept, damaged);
    let storage = SqliteStorage::open_file(&db_file).expect("the new database opens");
    assert!(matches!(storage.load_game(), Ok(None)));
    assert!(matches!(storage.history(), Ok(rows) if rows.is_empty()));
    drop(storage);
    assert!(run(folder.path()).modal().is_none());
}

#[test]
fn j_per_04_a_portable_copy_keeps_its_database_beside_the_marker() {
    let folder = tempfile::tempdir().expect("a folder for the portable copy");
    fs::write(folder.path().join(PORTABLE_MARKER), b"").expect("the portable marker");
    let paths = AppPaths::resolve(None, Some(folder.path())).expect("the paths of the copy");
    assert_eq!(paths.mode(), StorageMode::Portable);

    let storage = SqliteStorage::open(&paths).expect("the database of the copy opens");

    assert!(matches!(storage.load_game(), Ok(None)));
    let expected = folder.path().join(PORTABLE_DATA_DIR);
    assert_eq!(paths.database_file().parent(), Some(expected.as_path()));
    assert!(paths.database_file().is_file());
}

#[test]
fn j_per_02_a_new_player_hears_music_again_after_the_first_game_and_an_upgrade_stays_quiet() {
    let folder = tempfile::tempdir().expect("a folder for a new player");
    let mut first = run(folder.path());
    start_klondike(&mut first);
    let new = first.app.settings().clone();
    assert!(new.audio.game_music.enabled && !new.moves_panel);
    drop(first);
    assert_eq!(run(folder.path()).app.settings(), &new);

    let folder = tempfile::tempdir().expect("a folder for an upgrade");
    let mut storage =
        SqliteStorage::open_file(&folder.path().join("oxysol.db")).expect("the database opens");
    storage
        .start_game(Variant::Golf, 7, GameOptions::DEFAULT, true)
        .expect("the game enters the history");
    drop(storage);
    for _ in 0..2 {
        let upgraded = run(folder.path());
        let settings = upgraded.app.settings();
        assert!(!settings.audio.game_music.enabled && settings.moves_panel);
    }
}
