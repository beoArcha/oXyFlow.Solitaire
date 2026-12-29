//! The keys that work on every screen: help, rules and the quit question above all of them.

use oxysol_core::{DrawCount, GameFamily, SuitCount, Variant};
use oxysol_tui::crossterm::event::{KeyCode, KeyModifiers};
use oxysol_tui::widgets::overlay::{HelpTab, HelpWindow};
use oxysol_tui::{Modal, Screen};
use tempfile::TempDir;

use crate::support::board::{header_line, play_seed_five_move, start_klondike};
use crate::support::harness::{Harness, Setup};
use crate::support::menu::focused;

const SCREENS: [Screen; 6] = [
    Screen::MainMenu,
    Screen::GameSelect,
    Screen::Settings,
    Screen::Stats,
    Screen::Achievements,
    Screen::Board,
];

const QUESTION: &str = "Quit oXySol?";

fn on_screen(folder: &TempDir, screen: Screen) -> Harness {
    let mut h = Setup::returning_player().open(folder.path());
    match screen {
        Screen::MainMenu => {}
        Screen::GameSelect => h.click_on("New game"),
        Screen::Settings => h.click_on("Settings"),
        Screen::Stats => h.click_on("Statistics"),
        Screen::Achievements => h.click_on("Achievements"),
        Screen::Board => start_klondike(&mut h),
    }
    assert_eq!(h.screen(), screen);
    h
}

fn help(h: &Harness) -> HelpWindow {
    match h.modal() {
        Some(Modal::Help(help)) => Some(*help),
        _ => None,
    }
    .expect("the help window is open")
}

fn ctrl_c(h: &mut Harness) {
    h.press_with(KeyCode::Char('c'), KeyModifiers::CONTROL);
}

fn assert_keys_of(h: &mut Harness, screen: Screen) {
    let help = help(h);
    assert_eq!((help.tab, help.keys.scope), (HelpTab::Keys, screen));
    let text = h.text();
    assert!(text.contains("[Keys]"), "{text}");
    assert_eq!(text.contains("Turn stock"), screen == Screen::Board);
}

fn assert_rules_of(h: &mut Harness, family: GameFamily, name: &str) {
    let help = help(h);
    assert_eq!((help.tab, help.rules.rules), (HelpTab::Rules, family));
    let text = h.text();
    for part in ["[Rules]", name] {
        assert!(text.contains(part), "{part}: {text}");
    }
}

#[test]
fn j_glb_01_help_opens_on_the_keys_of_the_screen_below() {
    let folder = tempfile::tempdir().expect("a folder for the database");
    for screen in SCREENS {
        let mut h = on_screen(&folder, screen);
        for key in [KeyCode::Char('?'), KeyCode::F(1)] {
            h.press(key);
            assert_keys_of(&mut h, screen);
            h.press(KeyCode::Esc);
            assert!(h.modal().is_none());
        }
        let button = match screen {
            Screen::Board => "?: keys",
            Screen::Stats | Screen::Achievements => "?: Help",
            _ => "? Help",
        };
        h.click_on(button);
        assert_keys_of(&mut h, screen);
    }
}

#[test]
fn j_glb_02_the_rules_open_on_klondike_while_no_game_runs() {
    let folder = tempfile::tempdir().expect("a folder for the database");
    for screen in SCREENS {
        let mut h = on_screen(&folder, screen);
        h.type_char('i');
        assert_rules_of(&mut h, GameFamily::Klondike, "[Klondike]");
        h.press(KeyCode::Esc);
        assert_eq!((h.screen(), h.modal()), (screen, None));
    }
    let mut h = on_screen(&folder, Screen::MainMenu);
    h.click_on("How to play");
    assert_rules_of(&mut h, GameFamily::Klondike, "[Klondike]");
}

#[test]
fn j_glb_02_the_rules_open_on_the_family_of_the_running_game() {
    let folder = tempfile::tempdir().expect("a folder for the database");
    let mut h = Setup {
        start_game: Some(Variant::Spider(SuitCount::One)),
        ..Setup::returning_player()
    }
    .open(folder.path());
    assert_eq!(h.screen(), Screen::Board);
    h.type_char('i');
    assert_rules_of(&mut h, GameFamily::Spider, "[Spider]");
    h.press(KeyCode::Esc);
    h.click_on("v: moves");
    h.click_on("• How to play");
    assert_rules_of(&mut h, GameFamily::Spider, "[Spider]");
}

#[test]
fn j_glb_02_the_rules_open_on_the_focused_game_of_both_game_lists() {
    let folder = tempfile::tempdir().expect("a folder for the database");
    let mut h = Setup {
        start_game: Some(Variant::Klondike(DrawCount::One)),
        ..Setup::returning_player()
    }
    .open(folder.path());
    h.press(KeyCode::Esc);
    for entry in ["New game", "New game from seed"] {
        h.press_until(KeyCode::Down, |h| focused(h).as_deref() == Some(entry));
        h.press(KeyCode::Enter);
        let spider_focused = |h: &mut Harness| {
            h.lines()
                .iter()
                .any(|line| line.contains('►') && line.contains("Spider, 1 suit"))
        };
        h.press_until(KeyCode::Down, spider_focused);
        h.type_char('i');
        assert_rules_of(&mut h, GameFamily::Spider, "[Spider]");
        h.press(KeyCode::Esc);
        assert!(spider_focused(&mut h));
        h.press(KeyCode::Esc);
        assert_eq!(h.screen(), Screen::MainMenu);
    }
}

#[test]
fn j_glb_03_no_closes_the_quit_question_and_leaves_everything_below_as_it_was() {
    for screen in SCREENS {
        for with_window in [false, true] {
            let folder = tempfile::tempdir().expect("a folder for the database");
            let mut h = on_screen(&folder, screen);
            if with_window {
                h.type_char('i');
                h.press(KeyCode::Down);
            }
            let (modal, before) = (h.modal().cloned(), h.text());
            for answer in [Some(KeyCode::Esc), Some(KeyCode::Char('n')), None] {
                h.type_char('q');
                let asked = h.text();
                for part in [QUESTION, "► No ◄"] {
                    assert!(asked.contains(part), "{part}: {asked}");
                }
                assert_eq!(h.modal(), modal.as_ref());
                match answer {
                    Some(code) => h.press(code),
                    None => h.click_on("No ◄"),
                }
                assert_eq!((h.screen(), h.modal()), (screen, modal.as_ref()));
                assert_eq!(h.text(), before);
                assert!(!h.should_quit());
            }
        }
    }
}

#[test]
fn j_glb_04_ctrl_c_asks_above_the_pause_and_a_second_answer_quits() {
    let answers: [fn(&mut Harness); 3] = [
        ctrl_c,
        |h| {
            h.press(KeyCode::Right);
            h.press(KeyCode::Enter);
        },
        |h| h.click_on("Yes"),
    ];
    for answer in answers {
        let folder = tempfile::tempdir().expect("a folder for the database");
        let mut h = on_screen(&folder, Screen::Board);
        h.type_char('p');
        h.advance_secs(5);
        let paused = h.text();
        assert!(paused.contains("Paused"), "{paused}");

        ctrl_c(&mut h);
        assert!(h.text().contains(QUESTION));
        assert_eq!(h.modal(), Some(&Modal::pause()));
        assert!(!h.should_quit());
        h.advance_secs(5);
        h.press(KeyCode::Esc);
        assert_eq!(h.text(), paused);

        ctrl_c(&mut h);
        answer(&mut h);
        assert!(h.should_quit());
        assert_eq!(h.modal(), Some(&Modal::pause()));
    }
}

#[test]
fn j_glb_05_shortcuts_follow_shift_and_not_caps_lock() {
    let (free, shift) = (KeyModifiers::NONE, KeyModifiers::SHIFT);
    let folder = tempfile::tempdir().expect("a folder for the database");
    let mut h = on_screen(&folder, Screen::Board);
    play_seed_five_move(&mut h);
    h.press_with(KeyCode::Char('U'), free);
    assert!(header_line(&mut h).contains("Moves: 0"));
    h.press_with(KeyCode::Char('R'), free);
    assert!(h.modal().is_none());
    assert!(header_line(&mut h).contains("Moves: 1"));
    h.press_with(KeyCode::Char('r'), shift);
    assert!(matches!(h.modal(), Some(Modal::Text(_))));
    h.click_on("Yes");
    assert!(h.modal().is_none());
    assert!(header_line(&mut h).contains("Moves: 0"));

    h.press_with(KeyCode::Char('W'), free);
    assert!(header_line(&mut h).contains("From here:"));
    h.press_with(KeyCode::Char('X'), free);
    assert!(h.text().contains("Export failed"));
}

#[test]
fn j_glb_05_a_text_field_keeps_the_case_that_was_typed() {
    let (free, shift) = (KeyModifiers::NONE, KeyModifiers::SHIFT);
    let folder = tempfile::tempdir().expect("a folder for the database");
    let mut h = on_screen(&folder, Screen::GameSelect);
    h.type_char('/');
    for (letter, modifiers) in [('R', free), ('w', free), ('X', shift), ('q', free)] {
        h.press_with(KeyCode::Char(letter), modifiers);
    }
    assert!(h.text().contains("RwXq"), "{}", h.text());
    assert!(h.modal().is_none());
}
