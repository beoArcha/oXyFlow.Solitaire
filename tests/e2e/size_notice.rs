//! The notice of a terminal below the smallest supported size, and the quit question inside it.

use oxysol_tui::Screen;
use oxysol_tui::crossterm::event::{KeyCode, KeyModifiers};

use crate::support::board::{focus_tableau, play_seed_five_move, start_klondike};
use crate::support::harness::{Harness, MINIMUM_SIZE, Setup};

const TITLE: &str = "Terminal too small";
const REQUIRED: &str = "Required size: 100 x 30";
const HINT: &str =
    "Enlarge the window or zoom out: Ctrl+Minus (Cmd+Minus on Mac). Press q to quit.";
const QUESTION: &str = "Quit oXySol?";
const BUTTONS: &str = "[ Yes ]  ► No ◄";

/// Every drawn line without its margins, from the first to the last one that has text.
fn drawn(h: &mut Harness) -> Vec<String> {
    h.text()
        .trim()
        .lines()
        .map(|line| line.trim().to_owned())
        .collect()
}

fn restore(h: &mut Harness) {
    let (columns, rows) = MINIMUM_SIZE;
    h.resize(columns, rows);
}

#[test]
fn j_siz_01_a_small_terminal_shows_only_the_notice_and_ignores_keys_and_clicks() {
    let folder = tempfile::tempdir().expect("a folder for the database");
    for on_board in [false, true] {
        let mut h = Setup::returning_player().open(folder.path());
        if on_board {
            start_klondike(&mut h);
        }
        let (screen, before) = (h.screen(), h.text());

        h.resize(80, 24);
        let notice = [TITLE, "Current size: 80 x 24", REQUIRED, "", HINT];
        assert_eq!(drawn(&mut h), notice);
        for key in ['h', '?', 'i', 's', 'n', 'p'] {
            h.type_char(key);
        }
        for code in [KeyCode::Enter, KeyCode::Down, KeyCode::Esc] {
            h.press(code);
        }
        for row in 0..24 {
            for column in (0..80).step_by(4) {
                h.click(column, row);
            }
        }
        assert_eq!(drawn(&mut h), notice);

        restore(&mut h);
        assert_eq!((h.screen(), h.text()), (screen, before));
        assert!(h.modal().is_none());
        assert!(!h.should_quit());
    }
}

#[test]
fn j_siz_02_the_quit_question_opens_and_closes_inside_the_notice() {
    let folder = tempfile::tempdir().expect("a folder for the database");
    let mut h = Setup::returning_player().open(folder.path());
    h.resize(80, 24);
    let notice = drawn(&mut h);
    let mut asked = notice.clone();
    asked.extend(["", QUESTION, BUTTONS].map(str::to_owned));

    for (ask, modifiers) in [('q', KeyModifiers::NONE), ('c', KeyModifiers::CONTROL)] {
        for answer in [Some(KeyCode::Char('n')), Some(KeyCode::Esc), None] {
            h.press_with(KeyCode::Char(ask), modifiers);
            assert_eq!(drawn(&mut h), asked);
            match answer {
                Some(code) => h.press(code),
                None => h.click_on("No ◄"),
            }
            assert_eq!(drawn(&mut h), notice);
            assert!(!h.should_quit());
        }
    }
}

#[test]
fn j_siz_03_the_notice_gives_up_rows_so_the_question_stays_and_yes_quits() {
    let folder = tempfile::tempdir().expect("a folder for the database");
    let mut h = Setup::returning_player().open(folder.path());
    h.resize(80, 24);
    for (rows, kept) in [
        (
            8,
            vec![TITLE, "Current size: 80 x 8", REQUIRED, "", HINT, ""],
        ),
        (7, vec![TITLE, "Current size: 80 x 7", REQUIRED, "", HINT]),
        (6, vec![TITLE, "Current size: 80 x 6", REQUIRED, HINT]),
        (5, vec![TITLE, "Current size: 80 x 5", REQUIRED]),
        (4, vec![TITLE, "Current size: 80 x 4"]),
        (3, vec![TITLE]),
        (2, vec![]),
    ] {
        h.resize(80, rows);
        h.type_char('q');
        let expected = [kept, vec![QUESTION, BUTTONS]].concat();
        assert_eq!(drawn(&mut h), expected, "{rows} rows");
        h.press(KeyCode::Esc);
    }
    h.type_char('q');
    h.click_on("Yes");
    assert!(h.should_quit());
}

#[test]
fn j_siz_03_yes_quits_by_keys_at_eight_rows() {
    let folder = tempfile::tempdir().expect("a folder for the database");
    let mut h = Setup::returning_player().open(folder.path());
    h.resize(80, 8);
    h.type_char('q');
    h.press(KeyCode::Left);
    assert!(h.text().contains("► Yes ◄"));
    assert!(!h.should_quit());
    h.press(KeyCode::Enter);
    assert!(h.should_quit());
}

#[test]
fn j_siz_04_one_column_too_few_and_back_keeps_the_board_as_it_was() {
    let folder = tempfile::tempdir().expect("a folder for the database");
    let mut h = Setup::returning_player().open(folder.path());
    start_klondike(&mut h);
    play_seed_five_move(&mut h);
    focus_tableau(&mut h, 4);
    h.press(KeyCode::Enter);
    let before = h.text();
    assert!(before.contains("Moves: 1") && before.contains("Carrying:"));
    let record = h.app.board().session().expect("a game").record();

    h.resize(99, 30);
    assert_eq!(drawn(&mut h)[..2], [TITLE, "Current size: 99 x 30"]);
    restore(&mut h);

    assert_eq!(h.screen(), Screen::Board);
    assert_eq!(h.text(), before);
    assert_eq!(h.app.board().session().expect("a game").record(), record);
    h.press(KeyCode::Esc);
    h.type_char('u');
    assert!(h.text().contains("Moves: 0"));
}
