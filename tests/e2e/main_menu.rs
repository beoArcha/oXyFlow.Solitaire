//! The main menu: its items, the low-vision offer of a first start and the language selector.

use oxysol_tui::TextDialog;
use oxysol_tui::crossterm::event::{KeyCode, MouseEventKind};
use oxysol_tui::i18n::Locale;
use oxysol_tui::settings::{AuraSize, CardSizeSetting, ColorMode, GlyphMode};
use oxysol_tui::theme::ThemeId;
use oxysol_tui::{Modal, Screen, Settings};

use crate::support::board::{play_seed_five_move, start_klondike};
use crate::support::harness::{Harness, Setup};
use crate::support::menu::{focused, selector_focused};

const ITEMS: [&str; 8] = [
    "New game",
    "New game from seed",
    "Statistics",
    "Achievements",
    "Settings",
    "How to play",
    "Help",
    "Quit",
];

const PROMPT: &str = "Low-vision mode? (7:1 contrast, larger cards, bold text)";
const RESUME: &str = "Resume: Klondike, Draw 1, 0:40, Moves 1";

/// The cell of the first flag row or of the code, which both belong to the selector.
const SELECTOR_CELL: (u16, u16) = (2, 1);

fn menu(folder: &tempfile::TempDir) -> Harness {
    Setup::returning_player().open(folder.path())
}

fn folder() -> tempfile::TempDir {
    tempfile::tempdir().expect("a folder for the database")
}

/// The labels between the subtitle and the key line, in the order they are drawn.
fn drawn_items(h: &mut Harness) -> Vec<String> {
    h.lines()
        .iter()
        .skip_while(|line| !line.contains("Ultimate Office Solitaire"))
        .skip(1)
        .map(|line| line.replace('►', " ").trim().to_owned())
        .take_while(|line| !line.contains("Enter: Open"))
        .filter(|line| !line.is_empty())
        .collect()
}

#[test]
fn j_mnu_01_the_items_and_the_selector_form_one_focus_ring() {
    let folder = folder();
    let mut h = menu(&folder);
    assert_eq!(drawn_items(&mut h), ITEMS);
    assert!(!h.text().contains(PROMPT));

    for item in ITEMS {
        assert_eq!(focused(&mut h).as_deref(), Some(item));
        assert!(!selector_focused(&mut h));
        for tab in [KeyCode::Tab, KeyCode::BackTab] {
            assert!(h.text().contains("Tab: Language"));
            h.press(tab);
            assert!(selector_focused(&mut h));
            assert_eq!(focused(&mut h), None);
            h.press(tab);
            assert_eq!(focused(&mut h).as_deref(), Some(item));
        }
        h.press(KeyCode::Down);
    }

    h.press(KeyCode::Up);
    assert!(selector_focused(&mut h));
    for item in ITEMS.iter().rev() {
        h.press(KeyCode::Up);
        assert_eq!(focused(&mut h).as_deref(), Some(*item));
    }
    for item in ITEMS.iter().skip(1).chain([&ITEMS[0]]) {
        h.press(KeyCode::Down);
        assert_eq!(focused(&mut h).as_deref(), Some(*item));
    }
}

#[test]
fn j_mnu_01_the_wheel_moves_the_focus_and_a_click_opens_the_row() {
    let folder = folder();
    let mut h = menu(&folder);
    let row = h.find("Settings").expect("the Settings row");
    h.mouse(MouseEventKind::ScrollDown, row);
    assert_eq!(focused(&mut h).as_deref(), Some(ITEMS[1]));
    h.mouse(MouseEventKind::ScrollUp, row);
    assert_eq!(focused(&mut h).as_deref(), Some(ITEMS[0]));
    for (item, screen) in [
        ("Statistics", Screen::Stats),
        ("Achievements", Screen::Achievements),
        ("Settings", Screen::Settings),
    ] {
        let mut h = menu(&folder);
        h.click_on(item);
        assert_eq!(h.screen(), screen);
    }
}

#[test]
fn j_mnu_02_resume_comes_first_and_opens_the_saved_board() {
    let folder = folder();
    let mut h = menu(&folder);
    start_klondike(&mut h);
    h.advance_secs(40);
    play_seed_five_move(&mut h);
    let record = h.app.board().session().expect("a game").record();

    let by_enter: fn(&mut Harness) = |h| h.press(KeyCode::Enter);
    let by_click: fn(&mut Harness) = |h| h.click_on("Resume");
    for resume in [by_enter, by_click] {
        h.press(KeyCode::Esc);
        assert_eq!(h.screen(), Screen::MainMenu);
        let items = drawn_items(&mut h);
        assert_eq!(items[0], RESUME);
        assert_eq!(items[1..], ITEMS);
        assert_eq!(focused(&mut h).as_deref(), Some(RESUME));
        resume(&mut h);
        assert_eq!(h.screen(), Screen::Board);
        assert_eq!(h.app.board().session().expect("a game").record(), record);
    }
}

#[test]
fn j_mnu_03_quit_asks_first_and_no_keeps_the_menu() {
    let folder = folder();
    let mut h = menu(&folder);
    let text = h.text();
    for part in ["Enter: Open", "Esc: Quit"] {
        assert!(text.contains(part), "{part}: {text}");
    }
    let by_keys: fn(&mut Harness) = |h| {
        for _ in 1..ITEMS.len() {
            h.press(KeyCode::Down);
        }
        h.press(KeyCode::Enter);
    };
    let by_escape: fn(&mut Harness) = |h| h.press(KeyCode::Esc);
    let by_row: fn(&mut Harness) = |h| h.click_on("Quit");
    let by_footer: fn(&mut Harness) = |h| h.click_on("Esc: Quit");
    for (ask, click_no) in [
        (by_keys, false),
        (by_escape, false),
        (by_row, true),
        (by_footer, true),
    ] {
        ask(&mut h);
        assert!(matches!(
            h.modal(),
            Some(Modal::Text(TextDialog::Confirm {
                yes_focused: false,
                ..
            }))
        ));
        let asked = h.text();
        for part in ["Quit oXySol?", "► No ◄"] {
            assert!(asked.contains(part), "{part}: {asked}");
        }
        if click_no {
            h.click_on("No ◄");
        } else {
            h.press(KeyCode::Esc);
        }
        assert_eq!((h.screen(), h.modal()), (Screen::MainMenu, None));
        assert!(!h.should_quit());
    }
}

/// The ways from the first item to `Yes` of the low-vision offer.
const TO_THE_OFFER: [&[KeyCode]; 3] = [&[KeyCode::Left], &[KeyCode::Right], &[KeyCode::Down; 8]];

#[test]
fn j_mnu_04_yes_turns_low_vision_on_and_the_offer_does_not_come_back() {
    let by_click: &[KeyCode] = &[];
    for keys in TO_THE_OFFER.into_iter().chain([by_click]) {
        let folder = folder();
        let mut h = Setup::at_minimum_size().open(folder.path());
        assert!(h.text().contains(PROMPT));
        if keys.is_empty() {
            h.click_on("[ y: Yes ]");
        } else {
            for key in keys {
                h.press(*key);
            }
            assert_eq!(focused(&mut h).as_deref(), Some("y: Yes ◄"));
            h.press(KeyCode::Tab);
            assert_eq!(focused(&mut h).as_deref(), Some("n: Not now ◄"));
            h.press(KeyCode::BackTab);
            assert_eq!(focused(&mut h).as_deref(), Some("y: Yes ◄"));
            h.press(KeyCode::Enter);
        }

        let text = h.text();
        assert!(!text.contains(PROMPT), "{text}");
        assert!(
            text.contains("Low vision is on. Change it in Settings, Display."),
            "{text}"
        );
        let saved = h.saved_settings();
        assert_eq!(&saved, h.app.settings());
        assert!(saved.low_vision && saved.low_vision_offered);
        assert_eq!(saved.theme, ThemeId::HighContrast);
        assert_eq!(saved.card_size, CardSizeSetting::Auto);
        assert_eq!(saved.aura_size, AuraSize::Thick);
        drop(h);
        let mut again = Setup::at_minimum_size().open(folder.path());
        assert!(!again.text().contains(PROMPT));
        assert!(again.app.settings().low_vision);
    }
}

#[test]
fn j_mnu_05_not_now_keeps_low_vision_off_and_the_offer_does_not_come_back() {
    for by_click in [false, true] {
        let folder = folder();
        let mut h = Setup::at_minimum_size().open(folder.path());
        let before = h.app.settings().clone();
        if by_click {
            h.click_on("[ n: Not now ]");
        } else {
            h.press(KeyCode::Right);
            h.press(KeyCode::Right);
            assert_eq!(focused(&mut h).as_deref(), Some("n: Not now ◄"));
            h.press(KeyCode::Enter);
        }

        let text = h.text();
        assert!(!text.contains(PROMPT), "{text}");
        assert!(
            text.contains("Low vision stays off. Turn it on in Settings,"),
            "{text}"
        );
        let answered = Settings {
            low_vision_offered: true,
            ..before
        };
        assert!(!answered.low_vision);
        assert_eq!(h.saved_settings(), answered);
        drop(h);
        let mut again = Setup::at_minimum_size().open(folder.path());
        assert!(!again.text().contains(PROMPT));
    }
}

/// Requires `locale` to be chosen, stored and named in its own language by the tooltip.
fn assert_language(h: &mut Harness, locale: Locale) {
    assert_eq!(h.app.settings().locale, locale);
    assert_eq!(h.saved_settings().locale, locale);
    let lines = h.lines();
    let name: String = locale.own_name().split_whitespace().collect();
    let row = lines.iter().skip(5).find(|line| {
        let compact: String = line.split_whitespace().collect();
        compact.starts_with(&format!("│{name}│"))
    });
    assert!(row.is_some(), "{locale:?}: no tooltip in {lines:#?}");
    let row = row.map_or("", String::as_str);
    let tooltip: String = row.split_whitespace().collect();
    assert!(tooltip.starts_with(&format!("│{name}│")), "{row}");
}

#[test]
fn j_mnu_06_the_selector_steps_through_every_offered_language() {
    let offered = Locale::offered();
    assert!(offered.iter().all(|locale| locale.is_complete()));
    assert_eq!(offered[0], Locale::EnUs);
    let forward: Vec<Locale> = offered
        .iter()
        .copied()
        .cycle()
        .skip(1)
        .take(offered.len())
        .collect();
    let backward: Vec<Locale> = offered.iter().copied().rev().collect();

    let keys_folder = folder();
    let mut h = menu(&keys_folder);
    h.press(KeyCode::BackTab);
    assert_language(&mut h, Locale::EnUs);
    for (key, order) in [(KeyCode::Right, &forward), (KeyCode::Left, &backward)] {
        for locale in order {
            h.press(key);
            assert_language(&mut h, *locale);
        }
    }

    let clicks_folder = folder();
    let mut h = menu(&clicks_folder);
    let (column, row) = SELECTOR_CELL;
    h.click(column, row);
    assert!(selector_focused(&mut h));
    for (arrow, order) in [("►", &forward), ("◄", &backward)] {
        for locale in order {
            h.click_on(arrow);
            assert_language(&mut h, *locale);
        }
    }
}

/// Whether the list of languages is open: the line of the chosen one ends with a dot.
fn list_open(h: &mut Harness) -> bool {
    h.text().contains('●')
}

fn assert_polish_menu(h: &mut Harness) {
    assert!(!list_open(h));
    assert_eq!(h.app.settings().locale, Locale::PlPl);
    assert_eq!(h.saved_settings().locale, Locale::PlPl);
    assert_eq!((h.screen(), h.modal()), (Screen::MainMenu, None));
    let text = h.text();
    assert!(
        text.contains("Nowa gra") && !text.contains("New game"),
        "{text}"
    );
}

#[test]
fn j_mnu_07_polski_is_chosen_from_the_list_by_keys() {
    for open in [KeyCode::Enter, KeyCode::Char(' ')] {
        let folder = folder();
        let mut h = menu(&folder);
        h.press(KeyCode::Up);
        h.press(KeyCode::Down);
        assert_eq!(focused(&mut h).as_deref(), Some(ITEMS[0]));
        h.press(KeyCode::Up);
        h.press(open);
        assert!(list_open(&mut h));
        assert_eq!(h.app.settings().locale, Locale::EnUs);
        h.press(KeyCode::Down);
        h.press(KeyCode::Enter);
        assert_polish_menu(&mut h);
    }
}

#[test]
fn j_mnu_07_the_wheel_scrolls_the_list_and_a_click_chooses_polski() {
    let folder = folder();
    let mut h = menu(&folder);
    h.click_on("▼");
    let last = Locale::offered().last().copied().expect("a language");
    assert!(list_open(&mut h));
    assert!(h.find(Locale::PlPl.own_name()).is_some());
    let shown = |h: &mut Harness| {
        let text: String = h.text().split_whitespace().collect();
        let name: String = last.own_name().split_whitespace().collect();
        text.contains(&name)
    };
    assert!(!shown(&mut h));
    for _ in 1..Locale::offered().len() {
        h.mouse(MouseEventKind::ScrollDown, SELECTOR_CELL);
    }
    assert!(shown(&mut h));
    assert!(h.find(Locale::PlPl.own_name()).is_none());
    for _ in 1..Locale::offered().len() {
        h.mouse(MouseEventKind::ScrollUp, SELECTOR_CELL);
    }
    assert_eq!(h.app.settings().locale, Locale::EnUs);
    h.click_on(Locale::PlPl.own_name());
    assert_polish_menu(&mut h);
}

#[test]
fn j_mnu_08_escape_or_a_click_outside_closes_only_the_list() {
    let folder = folder();
    let mut h = menu(&folder);
    for by_click in [false, true] {
        h.click_on("▼");
        assert!(list_open(&mut h));
        h.press(KeyCode::Down);
        if by_click {
            h.click_on("Statistics");
        } else {
            h.press(KeyCode::Esc);
        }
        assert!(!list_open(&mut h));
        assert_eq!((h.screen(), h.modal()), (Screen::MainMenu, None));
        assert_eq!(h.app.settings().locale, Locale::EnUs);
        assert_eq!(drawn_items(&mut h), ITEMS);
    }
}

#[test]
fn j_mnu_09_the_code_replaces_the_flag_in_ascii_and_in_sixteen_colors() {
    let answered = || Settings {
        low_vision_offered: true,
        ..Settings::default()
    };
    let ascii = Settings {
        glyph_mode: GlyphMode::Ascii,
        ..answered()
    };
    let sixteen = Settings {
        color_mode: ColorMode::Ansi16,
        ..answered()
    };
    for (settings, resting, selected) in
        [(ascii, "EN v", "< EN > v"), (sixteen, "EN ▼", "◄ EN ► ▼")]
    {
        let folder = folder();
        let mut h = Setup::with_settings(settings).open(folder.path());
        let lines = h.lines();
        assert_eq!(lines[1].trim(), resting);
        assert!(!h.text().contains("English (US)"));

        h.mouse(MouseEventKind::Moved, SELECTOR_CELL);
        assert_eq!(h.lines()[1].trim(), resting);
        assert!(h.text().contains("English (US)"));

        h.press(KeyCode::Up);
        let lines = h.lines();
        assert_eq!(lines[1].trim(), selected);
        assert!(h.text().contains("English (US)"));
    }
}
