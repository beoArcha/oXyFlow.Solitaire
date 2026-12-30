//! What stands around the cards: the guide, the possible moves, quick options, card size, the seed,
//! the export, the pause, the way out and the notice of an achievement, by keys and by mouse.

use std::fs;
use std::path::Path;

use oxysol::snapshot::Export;
use oxysol::storage::SqliteStorage;
use oxysol_core::PileRef;
use oxysol_tui::crossterm::event::{KeyCode, KeyModifiers, MouseEventKind};
use oxysol_tui::{ExportFormat, ExportView, Modal, Screen, Settings, Storage};
use tempfile::TempDir;

use crate::support::board::{
    GUIDE_TITLE, MOVES_TITLE, assert_now, cell_of, do_line, focus_pile, folder, header_line, moves,
    now_line, open_deal, play_seed_five_move, start_klondike,
};
use crate::support::deals::positions::BELLE_LUCIE_BEFORE_MERCI;
use crate::support::deals::wins::KLONDIKE_WIN;
use crate::support::harness::{Harness, MINIMUM_SIZE, STANDARD_SIZE, Setup, WIDE_SIZE};

/// The board keeps this many columns beside the panels of `STANDARD_SIZE`.
const BOARD_COLUMNS: u16 = 100;

/// The moves of `KLONDIKE_WIN` before the one that wins.
const MOVES_BEFORE_THE_WIN: usize = 119;

/// The seconds a notice of an achievement stays.
const NOTICE_SECONDS: u64 = 4;

fn settings() -> Settings {
    Settings {
        low_vision_offered: true,
        ..Settings::default()
    }
}

fn setup_at(size: (u16, u16)) -> Setup {
    Setup {
        size,
        ..Setup::returning_player()
    }
}

fn klondike(folder: &TempDir, setup: Setup) -> Harness {
    let mut h = setup.open(folder.path());
    start_klondike(&mut h);
    h
}

fn klondike_at(folder: &TempDir, size: (u16, u16)) -> Harness {
    klondike(folder, setup_at(size))
}

/// Asserts that the seed is drawn once: beside the board while the guide is there, else above it.
fn assert_facts_in_one_place(h: &mut Harness, beside: bool) {
    let text = h.text();
    assert_eq!(text.matches("seed 5").count(), 1, "{text}");
    let (column, _) = h.find("seed 5").expect("the seed is drawn");
    assert_eq!(column >= BOARD_COLUMNS, beside, "{text}");
    assert_eq!(text.contains(GUIDE_TITLE), beside, "{text}");
}

#[test]
fn j_brd_15_the_guide_is_a_window_on_a_narrow_screen() {
    let folder = folder();
    let mut h = klondike_at(&folder, MINIMUM_SIZE);
    h.type_char('g');
    assert!(matches!(h.modal(), Some(Modal::Guide(_))));
    for part in ["Game", "Time 0:00", "Goal", "Keys"] {
        assert!(h.text().contains(part), "{part}");
    }
    h.type_char('g');
    assert!(h.modal().is_none());
    assert_eq!(h.screen(), Screen::Board);
}

#[test]
fn j_brd_15_the_guide_opens_by_its_button_where_the_key_row_has_room() {
    let folder = folder();
    let mut h = open_deal(
        folder.path(),
        &BELLE_LUCIE_BEFORE_MERCI,
        setup_at(MINIMUM_SIZE),
        0,
    );
    assert!(do_line(&mut h).contains("g: guide"));
    h.click_on("g: guide");
    assert!(matches!(h.modal(), Some(Modal::Guide(_))));
    h.click_on("Esc: Close");
    assert!(h.modal().is_none());
}

#[test]
fn j_brd_15_the_guide_panel_and_the_header_take_turns() {
    let hides: [fn(&mut Harness); 2] = [|h| h.type_char('g'), |h| h.click_on(GUIDE_TITLE)];
    for hide in hides {
        let folder = folder();
        let mut h = klondike_at(&folder, STANDARD_SIZE);
        assert_facts_in_one_place(&mut h, true);
        hide(&mut h);
        assert!(h.modal().is_none());
        assert_facts_in_one_place(&mut h, false);
        assert!(!h.saved_settings().guide_panel);
        h.type_char('g');
        assert_facts_in_one_place(&mut h, true);
        assert!(h.saved_settings().guide_panel);
    }
}

#[test]
fn j_brd_16_the_moves_are_a_window_on_a_narrow_screen() {
    let opens: [fn(&mut Harness); 2] = [|h| h.type_char('v'), |h| h.click_on("v: moves")];
    for open in opens {
        let folder = folder();
        let mut h = klondike_at(&folder, MINIMUM_SIZE);
        open(&mut h);
        assert!(matches!(h.modal(), Some(Modal::Moves(_))));
        h.press(KeyCode::Down);
        assert!(h.text().contains("► Hint"), "{}", h.text());
        h.type_char('v');
        assert!(h.modal().is_none());
    }
}

#[test]
fn j_brd_16_the_moves_panel_opens_hides_and_comes_back() {
    let hides: [fn(&mut Harness); 2] = [|h| h.type_char('v'), |h| h.click_on(MOVES_TITLE)];
    for hide in hides {
        let folder = folder();
        let mut h = klondike_at(&folder, STANDARD_SIZE);
        assert!(!h.text().contains("Possible moves"), "{}", h.text());
        h.type_char('v');
        assert!(h.text().contains(MOVES_TITLE), "{}", h.text());
        hide(&mut h);
        assert!(h.modal().is_none());
        assert!(!h.text().contains("Possible moves"));
        assert!(!h.saved_settings().moves_panel);
        h.type_char('v');
        assert!(h.text().contains(MOVES_TITLE));
        assert!(h.saved_settings().moves_panel);
    }
}

#[test]
fn j_brd_16_tab_reaches_the_moves_panel_after_the_piles() {
    for run in [KeyCode::Enter, KeyCode::Char(' ')] {
        let folder = folder();
        let mut h = klondike_at(&folder, STANDARD_SIZE);
        h.type_char('v');
        h.draw();
        h.press_until(KeyCode::Tab, |h| focus_pile(h) == Some(PileRef::Tableau(6)));
        h.press(KeyCode::Tab);
        assert!(h.text().contains("► Turn stock"), "{}", h.text());
        h.press(KeyCode::Down);
        h.press(KeyCode::Up);
        h.press(run);
        assert_eq!(moves(&h), 1);
        h.press(KeyCode::Esc);
        assert_eq!(h.screen(), Screen::Board);
        assert!(!h.text().contains("► Turn stock"), "{}", h.text());
        h.press(KeyCode::Esc);
        assert_eq!(h.screen(), Screen::MainMenu);
    }
}

#[test]
fn j_brd_17_the_quick_options_save_a_change_at_once_and_close_in_every_way() {
    let opens: [fn(&mut Harness); 2] = [|h| h.type_char('o'), |h| h.click_on("o: options")];
    let closes: [fn(&mut Harness); 3] = [
        |h| h.type_char('o'),
        |h| h.press(KeyCode::Esc),
        |h| h.click_on("Esc: Close"),
    ];
    let folder = folder();
    let mut h = klondike_at(&folder, MINIMUM_SIZE);
    for open in opens {
        for close in closes {
            let before = h.saved_settings().audio.enabled;
            open(&mut h);
            assert!(matches!(h.modal(), Some(Modal::Quick(_))));
            h.press(KeyCode::Enter);
            assert_eq!(h.saved_settings().audio.enabled, !before);
            close(&mut h);
            assert!(h.modal().is_none());
            assert_eq!(h.screen(), Screen::Board);
        }
    }
    assert_eq!(moves(&h), 0);
}

fn card_width(h: &mut Harness) -> u16 {
    h.draw();
    h.app
        .board()
        .placed()
        .expect("the board is drawn")
        .card
        .width
}

fn wheel_with_ctrl(h: &mut Harness, kind: MouseEventKind) {
    let cell = cell_of(h, PileRef::Tableau(0));
    h.mouse_with(kind, cell, KeyModifiers::CONTROL);
}

#[test]
fn j_brd_18_the_card_size_steps_to_both_ends_and_back_to_auto() {
    let ways: [[fn(&mut Harness); 2]; 2] = [
        [|h| h.type_char(']'), |h| h.type_char('[')],
        [
            |h| wheel_with_ctrl(h, MouseEventKind::ScrollUp),
            |h| wheel_with_ctrl(h, MouseEventKind::ScrollDown),
        ],
    ];
    for [larger, smaller] in ways {
        let folder = folder();
        let mut h = klondike_at(&folder, WIDE_SIZE);
        let mut widths = vec![card_width(&mut h)];
        larger(&mut h);
        assert_now(&mut h, "× Largest size that fits");
        for _ in 0..3 {
            smaller(&mut h);
            widths.push(card_width(&mut h));
        }
        assert_eq!(widths, [13, 11, 9, 7]);
        smaller(&mut h);
        assert_now(&mut h, "× Smallest size");
        larger(&mut h);
        assert_eq!(card_width(&mut h), 9);
        h.type_char('0');
        assert_now(&mut h, "√ Card size: auto");
        assert_eq!(card_width(&mut h), 13);
        assert_eq!(h.saved_settings().card_size, Settings::default().card_size);
    }
}

#[test]
fn j_brd_18_a_narrow_screen_has_one_size() {
    let folder = folder();
    let mut h = klondike_at(&folder, MINIMUM_SIZE);
    h.type_char(']');
    assert_now(&mut h, "× Largest size that fits");
    h.type_char('[');
    assert_now(&mut h, "× Smallest size");
}

/// Clicks the number of the seed, which is the part of it that is underlined.
fn click_the_seed(h: &mut Harness) {
    let (column, row) = h.find("seed 5").expect("the seed is drawn");
    h.click(column + 5, row);
}

#[test]
fn j_brd_19_the_seed_is_copied_by_key_and_by_a_click_on_it() {
    let copies: [fn(&mut Harness); 2] = [|h| h.type_char('c'), click_the_seed];
    for size in [MINIMUM_SIZE, STANDARD_SIZE] {
        for copy in copies {
            let folder = folder();
            let mut h = klondike(
                &folder,
                Setup {
                    copies_and_exports: true,
                    ..setup_at(size)
                },
            );
            copy(&mut h);
            assert_eq!(h.copied(), ["klondike_one 5"]);
            assert_now(&mut h, "√ Copied klondike_one 5");
        }
    }
}

#[test]
fn j_brd_19_a_missing_clipboard_is_said() {
    let folder = folder();
    let mut h = klondike_at(&folder, MINIMUM_SIZE);
    h.type_char('c');
    assert_now(&mut h, "× Could not copy the deal");
}

/// The name and the text of the only export under `folder`.
fn only_export(folder: &Path) -> (String, String) {
    let files: Vec<_> = fs::read_dir(folder.join("snapshots"))
        .expect("the export folder is there")
        .map(|entry| entry.expect("the export folder is read").path())
        .collect();
    assert_eq!(files.len(), 1, "{files:?}");
    let name = files[0]
        .file_name()
        .expect("an export has a name")
        .to_string_lossy()
        .into_owned();
    let text = fs::read_to_string(&files[0]).expect("the export is read");
    (name, text)
}

fn read_export(format: ExportFormat, text: &str) -> Export {
    match format {
        ExportFormat::Json => serde_json::from_str(text).expect("the export is JSON"),
        ExportFormat::Toml => toml::from_str(text).expect("the export is TOML"),
    }
}

/// Asserts that only the full view tells what lies face down: the stock, the covered cards of the
/// last column and the seed.
fn assert_shows(view: ExportView, export: &Export) {
    let pile = |code: &str| {
        let found = export.piles.iter().find(|pile| pile.code == code);
        &found.expect("the export has the pile").cards
    };
    let full = view == ExportView::Full;
    assert_eq!(export.view, view);
    assert_eq!(export.seed.as_deref(), full.then_some("5"));
    assert_eq!(pile("S").len(), if full { 24 } else { 0 });
    let covered = pile("T7").iter().filter(|card| *card == "XX").count();
    assert_eq!(covered, if full { 0 } else { 6 });
    assert_eq!(pile("T7").last().map(String::as_str), Some("8H"));
}

/// The length of the temporary folder decides whether the file name still fits, so only the folder
/// is asserted here.
#[test]
fn j_brd_20_the_game_is_exported_as_the_settings_say() {
    let exports: [fn(&mut Harness); 2] = [|h| h.type_char('x'), |h| h.click_on("Export the game")];
    for (view, format, extension) in [
        (ExportView::Player, ExportFormat::Json, ".json"),
        (ExportView::Full, ExportFormat::Toml, ".toml"),
    ] {
        for export in exports {
            let folder = folder();
            let mut h = klondike(
                &folder,
                Setup {
                    size: STANDARD_SIZE,
                    copies_and_exports: true,
                    ..Setup::with_settings(Settings {
                        export_view: view,
                        export_format: format,
                        moves_panel: true,
                        ..settings()
                    })
                },
            );
            export(&mut h);
            let (name, text) = only_export(folder.path());
            assert!(name.ends_with(extension), "{name}");
            let line = now_line(&mut h);
            assert!(line.contains("√ Saved "), "{line}");
            assert!(line.contains("/snapshots"), "{line}");
            assert_shows(view, &read_export(format, &text));
        }
    }
}

#[test]
fn j_brd_20_a_failed_export_is_said_and_the_game_goes_on() {
    let folder = folder();
    let mut h = klondike_at(&folder, STANDARD_SIZE);
    h.type_char('x');
    assert_now(&mut h, "× Export failed");
    play_seed_five_move(&mut h);
    assert_eq!(moves(&h), 1);
}

#[test]
fn j_brd_21_the_pause_hides_the_board_and_stops_the_clock() {
    let pauses: [fn(&mut Harness); 2] = [|h| h.type_char('p'), |h| h.click_on("p: pause")];
    for size in [MINIMUM_SIZE, STANDARD_SIZE] {
        for pause in pauses {
            let folder = folder();
            let mut h = klondike_at(&folder, size);
            h.advance_secs(10);
            assert!(h.text().contains("Time 0:10"));
            pause(&mut h);
            assert_eq!(h.modal(), Some(&Modal::pause()));
            h.advance_secs(60);
            let paused = h.text();
            assert!(paused.contains("Time 0:10"), "{paused}");
            for hidden in ["♥", "♠", "♦", "♣", "Goal", "Turn stock"] {
                assert!(!paused.contains(hidden), "{hidden}: {paused}");
            }
            h.press(KeyCode::Esc);
            assert!(h.modal().is_none());
            assert_eq!(h.screen(), Screen::Board);
            h.advance_secs(5);
            assert!(h.text().contains("Time 0:15"), "{}", h.text());
        }
    }
}

#[test]
fn j_brd_21_a_restart_and_a_new_game_ask_first() {
    let restarts: [fn(&mut Harness); 2] = [|h| h.type_char('R'), |h| h.click_on("Restart")];
    let new_games: [fn(&mut Harness); 2] = [|h| h.type_char('n'), |h| h.click_on("n: New game")];
    for (asks, question) in [
        (restarts, "Deal this game again from the beginning?"),
        (new_games, "Give up this game and deal a new one?"),
    ] {
        for ask in asks {
            let folder = folder();
            let mut h = klondike_at(&folder, STANDARD_SIZE);
            h.type_char('v');
            play_seed_five_move(&mut h);
            ask(&mut h);
            assert!(h.text().contains(question), "{}", h.text());
            h.press(KeyCode::Enter);
            assert!(h.modal().is_none());
            assert_eq!(moves(&h), 1);
            ask(&mut h);
            h.press(KeyCode::Left);
            h.press(KeyCode::Enter);
            assert!(h.modal().is_none());
            assert_eq!((h.screen(), moves(&h)), (Screen::Board, 0));
        }
    }
}

#[test]
fn j_brd_21_the_way_out_keeps_the_game_for_the_next_visit() {
    let leaves: [fn(&mut Harness); 3] = [
        |h| h.press(KeyCode::Esc),
        |h| h.type_char('m'),
        |h| h.click_on("Esc: menu"),
    ];
    for leave in leaves {
        let folder = folder();
        let mut h = klondike_at(&folder, MINIMUM_SIZE);
        play_seed_five_move(&mut h);
        leave(&mut h);
        assert_eq!(h.screen(), Screen::MainMenu);
        let saved = SqliteStorage::open_file(h.db_file())
            .expect("the harness database opens a second time")
            .load_game()
            .expect("the saved game is read");
        assert!(saved.is_some());
        h.click_on("Resume");
        assert_eq!((h.screen(), moves(&h)), (Screen::Board, 1));
    }
}

#[test]
fn j_brd_22_the_winning_move_shows_the_achievement() {
    let wins: [fn(&mut Harness); 2] = [
        |h| h.type_char('e'),
        |h| {
            let waste = cell_of(h, PileRef::Waste);
            h.click(waste.0, waste.1);
            let target = h.app.board().marks().targets[0];
            let cell = cell_of(h, target);
            h.click(cell.0, cell.1);
        },
    ];
    for win in wins {
        let folder = folder();
        let mut h = open_deal(
            folder.path(),
            &KLONDIKE_WIN,
            setup_at(MINIMUM_SIZE),
            MOVES_BEFORE_THE_WIN,
        );
        h.advance_secs(NOTICE_SECONDS);
        win(&mut h);
        assert!(matches!(h.modal(), Some(Modal::Win(_))));
        assert_now(&mut h, "Now: Game won");
        assert_now(&mut h, "☼ Achievement: First win");
        let header = header_line(&mut h);
        for fact in ["seed 69", "Moves: 120", "This deal: ? unknown"] {
            assert!(header.contains(fact), "{header}");
        }
        h.advance_secs(NOTICE_SECONDS);
        assert_now(&mut h, "§ Achievement: Win without help");
        h.advance_secs(NOTICE_SECONDS);
        assert!(!now_line(&mut h).contains("Achievement"));

        h.press_until(KeyCode::Esc, |h| h.modal().is_none());
        assert!(!header_line(&mut h).contains("Win without help"));
        h.resize(WIDE_SIZE.0, WIDE_SIZE.1);
        h.draw();
        h.type_char('g');
        let header = header_line(&mut h);
        for fact in ["seed 69", "Moves: 120", "§ Win without help"] {
            assert!(header.contains(fact), "{fact}: {header}");
        }
    }
}

#[test]
fn j_brd_22_the_latest_achievement_stands_on_the_heading_of_a_wide_guide() {
    let folder = folder();
    let mut h = klondike_at(&folder, WIDE_SIZE);
    let text = h.text();
    let heading = text.lines().find(|line| line.contains("n: New game"));
    assert!(
        heading.is_some_and(|line| !line.contains("☺ First game")),
        "{text}"
    );
    h.advance_secs(NOTICE_SECONDS);
    let text = h.text();
    let heading = text.lines().find(|line| line.contains("n: New game"));
    assert!(
        heading.is_some_and(|line| line.contains("☺ First game")),
        "{text}"
    );
}
