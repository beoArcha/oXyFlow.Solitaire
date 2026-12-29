//! The game menu: its list with folding groups and favorites, the search and the two switches.

use oxysol_core::{GameFamily, SuitCount, Variant};
use oxysol_tui::crossterm::event::{KeyCode, MouseButton, MouseEventKind};
use oxysol_tui::i18n::Locale;
use oxysol_tui::settings::GameGroup;
use oxysol_tui::{Screen, Settings};
use tempfile::TempDir;

use crate::support::board::KLONDIKE_ONE_LABEL;
use crate::support::harness::{Harness, Setup};

/// Every row of the list: eleven families, their games, and a star before the popular ones.
const ROWS: [&str; 37] = [
    "[-] Klondike family",
    "· * Klondike, Draw 1",
    "· * Klondike, Draw 3",
    "[-] Spider family",
    "· * Spider, 1 suit",
    "· * Spider, 2 suits",
    "· * Spider, 4 suits",
    "[-] FreeCell family",
    "· * FreeCell",
    "· * Baker's Game",
    "· * Eight Off",
    "· * Seahaven Towers",
    "[-] Pyramid family",
    "· * Pyramid, Relaxed",
    "· * Pyramid, Classic",
    "[-] Yukon family",
    "· Yukon",
    "· Russian Solitaire",
    "· Alaska",
    "· Moosehide",
    "· Australian Patience",
    "[-] Scorpion family",
    "· Scorpion",
    "· Wasp",
    "· Three Blind Mice",
    "[-] Golf family",
    "· Golf",
    "[-] TriPeaks family",
    "· TriPeaks",
    "[-] Canfield family",
    "· Canfield",
    "[-] La Belle Lucie family",
    "· La Belle Lucie",
    "[-] Monte Carlo family",
    "· Monte Carlo",
    "· Monte Carlo Thirteens",
    "· Nestor",
];

const UNDO_ON: &str = "u: Undo [On] Off";
const UNDO_OFF: &str = "u: Undo On [Off]";
const WINNABLE_ON: &str = "w: Winnable deals only [On] Off";
const WINNABLE_OFF: &str = "w: Winnable deals only On [Off]";

const KLONDIKE_FAMILY: GameGroup = GameGroup::Family(GameFamily::Klondike);

fn folder() -> TempDir {
    tempfile::tempdir().expect("a folder for the database")
}

fn game_menu(folder: &TempDir) -> Harness {
    open_from_menu(Setup::returning_player().open(folder.path()))
}

/// The game menu in a new run on the settings an earlier run saved.
fn game_menu_again(folder: &TempDir) -> Harness {
    open_from_menu(Setup::at_minimum_size().open(folder.path()))
}

fn open_from_menu(mut h: Harness) -> Harness {
    h.click_on("New game");
    assert_eq!(h.screen(), Screen::GameSelect);
    h
}

/// `line` without the scrollbar and with single spaces.
fn plain(line: &str) -> String {
    let line = line.replace(['█', '░'], " ");
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The row or the switch with the focus marker.
fn focused(h: &mut Harness) -> String {
    let lines = h.lines();
    let marked: Vec<String> = lines
        .iter()
        .filter_map(|line| line.split_once("► "))
        .map(|(_, label)| plain(label))
        .collect();
    assert_eq!(marked.len(), 1, "one focus marker: {marked:?}");
    marked[0].clone()
}

/// The rows of the list that are in view, in the order they are drawn.
fn shown_rows(h: &mut Harness) -> Vec<String> {
    h.lines()
        .iter()
        .map(|line| plain(&line.replace('►', " ")))
        .filter(|line| {
            ["[-] ", "[+] ", "· "]
                .iter()
                .any(|mark| line.starts_with(mark))
        })
        .collect()
}

fn type_text(h: &mut Harness, text: &str) {
    for c in text.chars() {
        h.type_char(c);
    }
}

/// The key line at the bottom of the screen.
fn footer(h: &mut Harness) -> String {
    h.lines().last().map(|line| plain(line)).unwrap_or_default()
}

#[test]
fn j_gsl_01_the_keys_walk_the_whole_list_and_the_focus_stays_in_view() {
    let folder = folder();
    let mut h = Setup::returning_player().open(folder.path());
    h.press(KeyCode::Enter);
    assert_eq!(h.screen(), Screen::GameSelect);
    assert_eq!(focused(&mut h), ROWS[1]);
    h.press(KeyCode::Up);
    for row in ROWS {
        assert_eq!(focused(&mut h), row);
        h.press(KeyCode::Down);
    }
    assert_eq!(focused(&mut h), ROWS[0]);
    for row in ROWS.iter().rev() {
        h.press(KeyCode::Up);
        assert_eq!(focused(&mut h), *row);
    }

    let last = ROWS.len() - 1;
    h.press(KeyCode::End);
    assert_eq!(focused(&mut h), ROWS[last]);
    assert_eq!(
        shown_rows(&mut h).last().map(String::as_str),
        Some(ROWS[last])
    );
    h.press(KeyCode::PageUp);
    let paged = focused(&mut h);
    assert!(ROWS[1..last].contains(&paged.as_str()), "{paged}");
    h.press(KeyCode::PageDown);
    assert_eq!(focused(&mut h), ROWS[last]);
    h.press(KeyCode::Home);
    assert_eq!(focused(&mut h), ROWS[1]);
    assert_eq!(shown_rows(&mut h)[0], ROWS[0]);
}

#[test]
fn j_gsl_01_the_wheel_and_the_scrollbar_scroll_the_list() {
    let folder = folder();
    let mut h = game_menu(&folder);
    let list = h.find(KLONDIKE_ONE_LABEL).expect("the first game");
    h.mouse(MouseEventKind::ScrollDown, list);
    assert_eq!(shown_rows(&mut h)[0], ROWS[3]);
    focused(&mut h);
    h.mouse(MouseEventKind::ScrollUp, list);
    assert_eq!(shown_rows(&mut h)[0], ROWS[0]);

    let (column, top) = h.find("█").expect("the scrollbar thumb");
    let track = u16::try_from(shown_rows(&mut h).len()).expect("a few rows");
    h.click(column, top + track - 1);
    let paged = shown_rows(&mut h);
    assert_ne!(paged[0], ROWS[0]);
    focused(&mut h);
    h.click(column, top);
    assert_eq!(shown_rows(&mut h)[0], ROWS[0]);

    h.mouse(MouseEventKind::Down(MouseButton::Left), (column, top));
    let bottom = (column, top + track);
    h.mouse(MouseEventKind::Drag(MouseButton::Left), bottom);
    h.mouse(MouseEventKind::Up(MouseButton::Left), bottom);
    assert_eq!(
        shown_rows(&mut h).last().map(String::as_str),
        Some(ROWS[ROWS.len() - 1])
    );
    focused(&mut h);

    h.resize(100, 60);
    assert_eq!(shown_rows(&mut h), ROWS);
    assert!(!h.text().contains(['█', '░']));
}

#[test]
fn j_gsl_02_a_group_folds_and_unfolds_and_is_remembered() {
    let on_heading: &[KeyCode] = &[KeyCode::Up];
    for (steps, key) in [
        (on_heading, Some(KeyCode::Enter)),
        (on_heading, Some(KeyCode::Char(' '))),
        (on_heading, Some(KeyCode::Left)),
        (on_heading, Some(KeyCode::Right)),
        (&[], Some(KeyCode::Left)),
        (&[], Some(KeyCode::Right)),
        (&[], None),
    ] {
        let folder = folder();
        let mut h = game_menu(&folder);
        for step in steps {
            h.press(*step);
        }
        let toggle = |h: &mut Harness| match key {
            Some(key) => h.press(key),
            None => h.click_on("Klondike family"),
        };
        toggle(&mut h);
        assert_eq!(
            focused(&mut h),
            "[+] Klondike family (2)",
            "{steps:?} {key:?}"
        );
        assert_eq!(shown_rows(&mut h)[1], "[-] Spider family");
        assert_eq!(h.saved_settings().folded_families, [KLONDIKE_FAMILY]);
        drop(h);

        let mut h = game_menu_again(&folder);
        assert_eq!(shown_rows(&mut h)[0], "[+] Klondike family (2)");
        h.press_until(KeyCode::Up, |h| focused(h) == "[+] Klondike family (2)");
        toggle(&mut h);
        assert_eq!(shown_rows(&mut h)[..4], ROWS[..4]);
        assert!(h.saved_settings().folded_families.is_empty());
    }
}

#[test]
fn j_gsl_03_a_favorite_moves_to_its_own_group_and_back() {
    let two_suits = Variant::Spider(SuitCount::Two);
    for by_click in [false, true] {
        let folder = folder();
        let mut h = game_menu(&folder);
        let toggle = |h: &mut Harness, row: &str| {
            if by_click {
                let (column, row) = h.find(row).expect("the game is in view");
                h.click(column, row);
            } else {
                h.focus_variant("Spider, 2 suits");
                h.type_char('f');
            }
        };
        toggle(&mut h, "· * Spider, 2 suits");
        assert_eq!(h.screen(), Screen::GameSelect);
        assert_eq!(h.saved_settings().favourites, [two_suits]);
        let starred = ["[-] Favorites", "♥ * Spider, 2 suits"];
        h.press(KeyCode::Home);
        let text: Vec<String> = h
            .lines()
            .iter()
            .map(|line| plain(&line.replace('►', " ")))
            .collect();
        let at = text
            .iter()
            .position(|line| line == starred[0])
            .expect("the group of favorites");
        assert_eq!(text[at + 1], starred[1]);
        assert_eq!(h.text().matches("Spider, 2 suits").count(), 1);

        toggle(&mut h, "♥ * Spider, 2 suits");
        assert!(h.saved_settings().favourites.is_empty());
        assert!(!h.text().contains("[-] Favorites"));
        h.press(KeyCode::Home);
        assert_eq!(shown_rows(&mut h)[..7], ROWS[..7]);
    }
}

#[test]
fn j_gsl_04_the_search_filters_and_takes_every_letter() {
    let folder = folder();
    let mut h = Setup::with_settings(Settings {
        low_vision_offered: true,
        folded_families: vec![KLONDIKE_FAMILY],
        ..Settings::default()
    })
    .open(folder.path());
    h.click_on("New game");
    let before = h.text();
    let settings = h.saved_settings();

    for by_click in [false, true] {
        if by_click {
            h.click_on("/: Search");
        } else {
            h.type_char('/');
        }
        type_text(&mut h, "kLoN");
        assert!(h.text().contains("Search: kLoN"), "{}", h.text());
        assert_eq!(shown_rows(&mut h), ROWS[..3]);
        for _ in 0..4 {
            h.press(KeyCode::Backspace);
        }
        type_text(&mut h, "i?uwfq");
        let text = h.text();
        assert!(text.contains("Search: i?uwfq"), "{text}");
        assert!(text.contains("No game matches: i?uwfq"), "{text}");
        assert!(shown_rows(&mut h).is_empty());
        assert_eq!((h.screen(), h.modal()), (Screen::GameSelect, None));

        h.press(KeyCode::Esc);
        assert_eq!(h.screen(), Screen::GameSelect);
        assert_eq!(shown_rows(&mut h)[0], "[+] Klondike family (2)");
        assert_eq!(h.saved_settings(), settings);
    }
    assert_eq!(h.text(), before);
    h.press(KeyCode::Esc);
    assert_eq!(h.screen(), Screen::MainMenu);
}

#[test]
fn j_gsl_05_a_turkish_search_keeps_the_dotted_and_the_dotless_letter_apart() {
    let folder = folder();
    let mut h = Setup::with_settings(Settings {
        low_vision_offered: true,
        locale: Locale::TrTr,
        ..Settings::default()
    })
    .open(folder.path());
    h.press(KeyCode::Enter);
    let by_key: fn(&mut Harness) = |h| h.type_char('/');
    let by_click: fn(&mut Harness) = |h| h.click_on("/: Ara");
    for (open, typed, found) in [
        (by_key, "klondi", true),
        (by_click, "KLONDİ", true),
        (by_key, "klondı", false),
        (by_click, "KLONDI", false),
    ] {
        open(&mut h);
        type_text(&mut h, typed);
        let text = h.text();
        assert!(text.contains(&format!(": {typed}_")), "{text}");
        assert_eq!(text.contains("Klondike, 1 kart çek"), found, "{text}");
        assert_eq!(text.contains("Eşleşen oyun yok"), !found, "{text}");
        h.press(KeyCode::Esc);
    }
}

/// Presses, one after the other, every way to turn a switch that is `label`ed so, starting with
/// the switch in the state `on`; `tabs` is how far it is from the list.
fn turn_in_every_way(
    label: &str,
    key: char,
    tabs: usize,
    states: [&str; 2],
    stored: fn(&Settings) -> bool,
) {
    let folder = folder();
    let mut h = game_menu(&folder);
    let mut on = stored(h.app.settings());
    let mut turned = |h: &mut Harness| {
        on = !on;
        let expected = states[usize::from(on)];
        let line = h
            .lines()
            .iter()
            .map(|line| plain(line))
            .find(|line| line.contains(label));
        let line = line.expect("the switch is drawn");
        assert!(line.ends_with(expected), "{line}");
        assert_eq!(stored(&h.saved_settings()), on);
    };
    h.type_char(key);
    turned(&mut h);
    for _ in 0..tabs {
        h.press(KeyCode::Tab);
    }
    assert!(focused(&mut h).starts_with(label));
    for code in [
        KeyCode::Left,
        KeyCode::Right,
        KeyCode::Enter,
        KeyCode::Char(' '),
    ] {
        h.press(code);
        turned(&mut h);
    }
    h.click_on(label);
    turned(&mut h);

    let (column, row) = h.find(label).expect("the switch is drawn");
    let line = h.lines()[usize::from(row)].clone();
    for word in ["Off", "On", "Off"] {
        let at = line.rfind(word).expect("the word of the switch");
        let word_column = u16::try_from(line[..at].chars().count()).expect("a column");
        assert!(word_column > column);
        let was = stored(h.app.settings());
        h.click(word_column + 1, row);
        assert_eq!(stored(h.app.settings()), word == "On");
        if was != (word == "On") {
            turned(&mut h);
        }
    }
    assert_eq!(h.screen(), Screen::GameSelect);
}

#[test]
fn j_gsl_06_the_undo_switch_turns_in_every_way() {
    turn_in_every_way("u: Undo", 'u', 1, [UNDO_OFF, UNDO_ON], |settings| {
        settings.undo_allowed
    });
}

#[test]
fn j_gsl_06_the_undo_mode_holds_for_the_next_game() {
    for (turns, allowed) in [(1, false), (2, true)] {
        let folder = folder();
        let mut h = game_menu(&folder);
        for _ in 0..turns {
            h.type_char('u');
        }
        h.press(KeyCode::Enter);
        assert_eq!(h.screen(), Screen::Board);
        assert_eq!(h.app.board().undo_allowed(), allowed);
        assert_eq!(h.text().contains("No undo"), !allowed);
    }
}

#[test]
fn j_gsl_07_the_winnable_switch_turns_in_every_way() {
    turn_in_every_way(
        "w: Winnable deals only",
        'w',
        2,
        [WINNABLE_OFF, WINNABLE_ON],
        |settings| settings.winnable_only,
    );
}

#[test]
fn j_gsl_07_the_winnable_switch_is_the_one_of_the_settings() {
    let folder = folder();
    drop(game_menu(&folder));
    for value in ["On", "Off"] {
        let mut h = game_menu_again(&folder);
        h.type_char('w');
        h.press(KeyCode::Esc);
        h.click_on("Settings");
        h.click_on("Rules");
        let lines = h.lines();
        let row = lines
            .iter()
            .find(|line| line.contains("Winnable deals only"))
            .expect("the row of the settings");
        assert!(
            plain(row)
                .trim_end_matches(['►', '>'])
                .trim_end()
                .ends_with(&format!(" {value}")),
            "{row}"
        );
    }
}

#[test]
fn j_gsl_08_tab_goes_round_and_the_key_line_follows_the_focus() {
    let folder = folder();
    let mut h = game_menu(&folder);
    let list = [ROWS[1], "Enter: Play"];
    let undo = [UNDO_ON, "Enter: On/Off"];
    let winnable = [WINNABLE_OFF, "Enter: On/Off"];
    for (key, stops) in [
        (KeyCode::Tab, [list, undo, winnable, list]),
        (KeyCode::BackTab, [list, winnable, undo, list]),
    ] {
        for (index, [stop, action]) in stops.into_iter().enumerate() {
            if index > 0 {
                h.press(key);
            }
            assert_eq!(focused(&mut h), stop);
            let keys = footer(&mut h);
            assert!(
                keys.contains(action) && keys.contains("Esc: Back"),
                "{keys}"
            );
            assert_eq!(
                keys.contains("f: Favorite"),
                action == "Enter: Play",
                "{keys}"
            );
        }
    }

    h.press(KeyCode::Up);
    assert!(footer(&mut h).contains("Enter: Fold"));
    h.press(KeyCode::Enter);
    assert!(footer(&mut h).contains("Enter: Unfold"));
    assert!(!footer(&mut h).contains("f: Favorite"));

    h.type_char('/');
    let keys = footer(&mut h);
    assert!(keys.contains("Esc: Clear"), "{keys}");
    for other in ["Esc: Back", "f: Favorite", "u: Undo", "w: Winnable"] {
        assert!(!keys.contains(other), "{other}: {keys}");
    }
    h.click_on("Esc: Clear");
    assert_eq!(h.screen(), Screen::GameSelect);
    h.click_on("Esc: Back");
    assert_eq!(h.screen(), Screen::MainMenu);
}

#[test]
fn j_gsl_08_escape_leaves_from_every_stop() {
    let folder = folder();
    for tabs in 0..3 {
        let mut h = game_menu(&folder);
        for _ in 0..tabs {
            h.press(KeyCode::Tab);
        }
        h.press(KeyCode::Esc);
        assert_eq!((h.screen(), h.modal()), (Screen::MainMenu, None));
    }
}
