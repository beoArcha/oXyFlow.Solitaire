//! The question about the card font in the settings and the notices of a failure, by keys and by
//! mouse.

use std::fs;

use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::settings::{GlyphMode, TerminalKind};
use oxysol_tui::{Modal, Screen, Settings};
use rusqlite::Connection;
use tempfile::TempDir;

use crate::support::board::{
    folder, klondike_with, moves, play_seed_five_move, returning, start_klondike,
};
use crate::support::harness::{Harness, Setup};

/// A phrase of the hint that only Windows Terminal gets.
const WINDOWS_TERMINAL_HINT: &str = "Windows Terminal";

/// The settings after the player chose the card font under `Symbols`.
fn ask_for_the_card_font(folder: &TempDir, terminal: TerminalKind) -> Harness {
    let mut h = Setup {
        terminal,
        ..returning(|_| {})
    }
    .open(folder.path());
    h.click_on("Settings");
    h.click_on("Display");
    choose_the_card_font(&mut h);
    h
}

/// Steps back from Unicode to the card font in the row `Symbols`.
fn choose_the_card_font(h: &mut Harness) {
    h.press_until(KeyCode::Down, |h| h.text().contains("► Symbols"));
    h.press(KeyCode::Left);
}

/// The lines of samples and the glyphs of the card font each one shows: the suits, the emblems of
/// jack, queen and king, the tile of the back with the two by two glyphs of its centre.
const SAMPLES: [(&str, usize); 3] = [("Suits: ", 4), ("Court emblems: ", 3), ("Back: ", 5)];

/// Whether only the card font has `symbol`: it lies in the private use area.
fn is_font_glyph(symbol: char) -> bool {
    ('\u{E000}'..='\u{F8FF}').contains(&symbol)
}

#[test]
fn j_ovl_08_the_check_shows_samples_of_the_card_font() {
    for (terminal, hint) in [
        (TerminalKind::Linux, false),
        (TerminalKind::WindowsTerminal, true),
    ] {
        let folder = folder();
        let mut h = ask_for_the_card_font(&folder, terminal);
        let text = h.text();
        for part in ["Graphics check", "Do they look like card symbols", "► No ◄"] {
            assert!(text.contains(part), "{part}: {text}");
        }
        for (label, samples) in SAMPLES {
            let line = text.lines().find(|line| line.contains(label));
            let line = line.expect("the check has the line");
            assert_eq!(line.matches(is_font_glyph).count(), samples, "{line}");
        }
        assert_eq!(text.contains(WINDOWS_TERMINAL_HINT), hint, "{text}");
    }
}

#[test]
fn j_ovl_08_a_no_keeps_the_unicode_symbols_and_says_how_to_get_the_font() {
    let refusals: [fn(&mut Harness); 3] = [
        |h| h.press(KeyCode::Enter),
        |h| h.press(KeyCode::Esc),
        |h| h.click_on("► No ◄"),
    ];
    for refuse in refusals {
        let folder = folder();
        let mut h = ask_for_the_card_font(&folder, TerminalKind::Linux);
        refuse(&mut h);
        assert_eq!(h.modal(), Some(&Modal::alert("settings.graphics.declined")));
        h.press(KeyCode::Enter);
        assert!(h.modal().is_none());
        assert_eq!(h.screen(), Screen::Settings);
        let kept = h.saved_settings();
        assert_eq!(
            (kept.glyph_mode, kept.font_confirmed),
            (GlyphMode::Unicode, false)
        );
    }
}

#[test]
fn j_ovl_08_a_yes_turns_the_card_font_on_for_good() {
    let accepts: [fn(&mut Harness); 2] = [
        |h| {
            h.press(KeyCode::Left);
            h.press(KeyCode::Enter);
        },
        |h| h.click_on("Yes"),
    ];
    for accept in accepts {
        let folder = folder();
        let mut h = ask_for_the_card_font(&folder, TerminalKind::Linux);
        accept(&mut h);
        assert!(h.modal().is_none());
        let saved = h.saved_settings();
        assert_eq!(
            (saved.glyph_mode, saved.font_confirmed),
            (GlyphMode::Font, true)
        );
        h.press(KeyCode::Right);
        assert!(h.text().contains("◄ Unicode ►"), "{}", h.text());
        choose_the_card_font(&mut h);
        assert!(h.modal().is_none(), "the answer is not asked for again");
        assert!(h.text().contains("◄ oXySol font ►"), "{}", h.text());
    }
}

/// The ways to answer a notice, which has one button.
const ANSWERS: [fn(&mut Harness); 3] = [
    |h| h.press(KeyCode::Enter),
    |h| h.press(KeyCode::Esc),
    |h| h.click_on("► OK ◄"),
];

#[test]
fn j_ovl_10_a_failed_save_is_told_once_and_the_game_goes_on() {
    for answer in ANSWERS {
        let folder = folder();
        let mut h = Setup {
            durable_storage: true,
            ..returning(|_| {})
        }
        .open(folder.path());
        start_klondike(&mut h);
        Connection::open(h.db_file())
            .expect("the database opens a second time")
            .execute("DROP TABLE saved_games", [])
            .expect("the place of the saved game is taken away");
        play_seed_five_move(&mut h);
        assert_eq!(h.modal(), Some(&Modal::alert("common.error.storage")));
        assert!(h.text().contains("Saving to the database failed."));
        answer(&mut h);
        assert!(h.modal().is_none());
        assert_eq!((h.screen(), moves(&h)), (Screen::Board, 1));
        h.type_char('s');
        assert!(h.modal().is_none(), "the same failure is told once");
        assert_eq!(moves(&h), 2);
    }
}

#[test]
fn j_ovl_10_a_notice_at_the_start_leaves_a_game_that_can_be_played() {
    for answer in &ANSWERS[..2] {
        let folder = folder();
        let db_file = klondike_with(&folder, |_| {}).db_file().to_path_buf();
        fs::write(&db_file, b"not a database".repeat(80)).expect("the database is damaged");
        let mut h = Setup {
            durable_storage: true,
            ..Setup::with_settings(Settings::default())
        }
        .open(folder.path());
        assert_eq!(
            h.modal(),
            Some(&Modal::alert("common.error.database_damaged"))
        );
        answer(&mut h);
        assert_eq!(h.screen(), Screen::MainMenu);
        start_klondike(&mut h);
        assert_eq!(moves(&h), 0);
    }
}
