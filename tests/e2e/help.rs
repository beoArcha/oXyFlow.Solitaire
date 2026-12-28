//! The help window in the middle of the smallest screen: its three tabs, the way through them, the
//! rules of every family and the note about docking.

use oxysol_tui::Screen;
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::i18n::t;
use oxysol_tui::input::KEY_TABLE;
use oxysol_tui::settings::DockSide;
use ratatui::style::Modifier;

use crate::support::board::{assert_hidden, assert_shown, folder, klondike_with};
use crate::support::harness::Harness;
use crate::support::help::{
    TABS, assert_scroll_bar_works, assert_scrolls, click_arrow, game, tab, text, whole_text, window,
};
use crate::support::play::Hand;
use crate::support::program;

/// The families in the order of their tabs, with words that only their rules have.
const GAMES: [(&str, &str); 11] = [
    ("Klondike", "Draw 1 turns one card at a time."),
    ("Spider", "Build eight complete runs of one suit"),
    ("FreeCell", "Eight Off deals eight columns"),
    ("Pyramid", "28 cards form a pyramid"),
    ("Yukon", "Moosehide deals the same way"),
    ("Scorpion", "Three Blind Mice: ten columns"),
    ("Golf", "Clear all 35 cards"),
    ("TriPeaks", "three overlapping peaks"),
    ("Canfield", "Thirteen cards form the reserve"),
    ("La Belle Lucie", "Seventeen fans hold three face-up cards"),
    ("Monte Carlo", "Twenty-five face-up cards form a 5x5 grid"),
];

/// The rows of the tabs and of the games inside the window.
const TAB_ROW: u16 = 0;
const GAME_ROW: u16 = 1;

/// The words of the lines with one space between them.
fn joined(lines: &[String]) -> String {
    let words = lines.iter().flat_map(|line| line.split_whitespace());
    words.collect::<Vec<_>>().join(" ")
}

fn is_bold(h: &mut Harness, text: &str) -> bool {
    let cell = h.find(text).expect("the text shows");
    h.buffer()[cell].modifier.contains(Modifier::BOLD)
}

#[test]
fn j_hlp_01_the_keys_tab_lists_every_key_of_the_board_in_two_columns_of_topics() {
    let folder = folder();
    let mut h = klondike_with(&folder, |_| {});
    h.type_char('?');
    assert_eq!(tab(&mut h), "Keys");
    assert!(is_bold(&mut h, "Navigation") && is_bold(&mut h, "Display"));
    assert!(!is_bold(&mut h, "Bigger cards"));
    let lines = whole_text(&mut h);
    let cells = |line: &String| {
        let cells = line.split("  ").map(str::trim);
        let cells = cells.filter(|cell| !cell.is_empty());
        cells.map(str::to_owned).collect::<Vec<_>>()
    };
    let rows: Vec<Vec<String>> = lines.iter().map(cells).collect();
    for binding in KEY_TABLE {
        if !binding.scope.matches(Screen::Board) {
            continue;
        }
        let keys: Vec<String> = binding.keys.iter().map(|key| key.display()).collect();
        let row = [keys.join(" / "), t(binding.action.label_key()).into_owned()];
        let is_listed = rows
            .iter()
            .any(|cells| cells.windows(2).any(|pair| pair == row));
        assert!(is_listed, "{row:?}\n{}", lines.join("\n"));
    }
    let row_of = |topic: &str| {
        let row = rows
            .iter()
            .position(|cells| cells.iter().any(|cell| cell == topic));
        row.expect("the topic has a heading")
    };
    for column in [
        ["Navigation", "Moves", "Win screen"].as_slice(),
        ["Display", "Game", "App", "Mouse"].as_slice(),
    ] {
        assert!(column.is_sorted_by_key(|topic| row_of(topic)), "{column:?}");
    }
    assert_eq!(row_of("Navigation"), row_of("Display"));
}

#[test]
fn j_hlp_01_the_keys_scroll_by_keys_wheel_and_scroll_bar() {
    let folder = folder();
    let mut h = klondike_with(&folder, |_| {});
    h.press(KeyCode::F(1));
    assert_scrolls(&mut h);
    assert_scroll_bar_works(&mut h);
}

#[test]
fn j_hlp_01_the_window_closes_and_leaves_the_board_as_it_was() {
    let closes: [fn(&mut Harness); 3] = [
        |h| h.press(KeyCode::Esc),
        |h| h.press(KeyCode::Enter),
        |h| h.click_on("Close [Esc]"),
    ];
    for close in closes {
        let folder = folder();
        let mut h = klondike_with(&folder, |_| {});
        let board = h.lines();
        h.type_char('?');
        close(&mut h);
        assert!(h.modal().is_none());
        assert_eq!(h.screen(), Screen::Board);
        assert_eq!(h.lines(), board);
    }
}

#[test]
fn j_hlp_02_the_tabs_change_in_a_box_that_keeps_its_place() {
    let folder = folder();
    let mut h = klondike_with(&folder, |_| {});
    h.type_char('?');
    let place = window(&mut h);
    let expect = |h: &mut Harness, name: &str| {
        assert_eq!(tab(h), name);
        assert_eq!(window(h), place, "{name}");
    };
    for name in ["Rules", "Command line", "Keys"] {
        h.press(KeyCode::Tab);
        expect(&mut h, name);
    }
    for name in ["Command line", "Rules", "Keys"] {
        h.press(KeyCode::BackTab);
        expect(&mut h, name);
    }
    for name in ["Rules", "Command line", "Keys"] {
        h.click_on(&format!(" {name} "));
        expect(&mut h, name);
    }
    h.press(KeyCode::Left);
    expect(&mut h, "Command line");
    h.press(KeyCode::Right);
    expect(&mut h, "Keys");
    click_arrow(&mut h, TAB_ROW, false);
    expect(&mut h, "Command line");
    click_arrow(&mut h, TAB_ROW, true);
    expect(&mut h, "Keys");
    click_arrow(&mut h, TAB_ROW, true);
    expect(&mut h, "Rules");
}

#[test]
fn j_hlp_03_the_arrows_walk_through_the_rules_of_every_family() {
    let folder = folder();
    let mut h = klondike_with(&folder, |_| {});
    h.type_char('i');
    for (name, words) in GAMES {
        assert_eq!(game(&mut h), name);
        let lines = whole_text(&mut h);
        let sections = lines.iter().map(|line| line.trim());
        let sections = sections
            .filter(|line| ["Goal", "Layout", "Moves", "Controls", "Tips"].contains(line))
            .collect::<Vec<_>>();
        assert_eq!(sections, ["Goal", "Layout", "Moves", "Controls", "Tips"]);
        let page = joined(&lines);
        assert!(page.contains(words), "{name}: {page}");
        assert!(page.contains("u / Ctrl+Z Take back the last move."));
        assert!(page.contains("h Highlight a move you can make."));
        h.press(KeyCode::Home);
        assert!(is_bold(&mut h, "Goal"));
        h.press(KeyCode::Right);
    }
    assert_eq!(game(&mut h), "Klondike");
    h.press(KeyCode::Left);
    assert_eq!(game(&mut h), "Monte Carlo");
}

#[test]
fn j_hlp_03_clicks_choose_the_family_and_the_text_scrolls() {
    let folder = folder();
    let mut h = klondike_with(&folder, |_| {});
    h.type_char('i');
    assert_scrolls(&mut h);
    assert_scroll_bar_works(&mut h);
    for name in ["Golf", "Yukon", "Canfield"] {
        h.click_on(&format!(" {name} "));
        assert_eq!(game(&mut h), name);
    }
    for (forward, name) in [
        (true, "La Belle Lucie"),
        (true, "Monte Carlo"),
        (true, "Klondike"),
        (false, "Monte Carlo"),
        (false, "La Belle Lucie"),
        (false, "Canfield"),
    ] {
        click_arrow(&mut h, GAME_ROW, forward);
        assert_eq!(game(&mut h), name);
    }
}

#[test]
fn j_hlp_04_the_command_line_tab_shows_what_the_program_prints() {
    let folder = folder();
    let mut h = klondike_with(&folder, |_| {});
    h.type_char('?');
    h.press(KeyCode::BackTab);
    assert_eq!(tab(&mut h), "Command line");
    assert!(is_bold(&mut h, "Options:") && is_bold(&mut h, "Display:"));
    assert!(!is_bold(&mut h, "Usage:") && !is_bold(&mut h, "--ascii"));
    let shown = whole_text(&mut h);
    let shown: Vec<&str> = shown
        .iter()
        .map(|line| line.strip_prefix(' ').unwrap_or(line))
        .collect();
    let printed = program::help().stdout();
    let printed: Vec<&str> = printed.trim_end().lines().map(str::trim_end).collect();
    assert_eq!(shown, printed);
    assert_scrolls(&mut h);
    assert_scroll_bar_works(&mut h);
}

#[test]
fn j_hlp_05_a_narrow_screen_keeps_the_window_in_the_middle_and_says_why() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = klondike_with(&folder, |_| {});
        h.type_char('?');
        let place = window(&mut h);
        assert_hidden(&mut h, "Docking needs");
        for (side, note) in [
            (DockSide::Right, "Remembered side: right."),
            (DockSide::Left, "Remembered side: left."),
        ] {
            match hand {
                Hand::Keys => h.type_char('d'),
                Hand::Mouse => h.click_on("Dock: center (d)"),
            }
            assert_eq!(window(&mut h), place);
            assert_eq!(h.saved_settings().help_dock, side);
            assert_shown(&mut h, "Dock: center (d)");
            let bottom = h.lines().pop().expect("the screen has rows");
            assert_eq!(
                bottom.trim_end(),
                format!("Docking needs 130 columns. {note}")
            );
        }
        h.type_char('d');
        assert_eq!(h.saved_settings().help_dock, DockSide::Centre);
        assert_hidden(&mut h, "Docking needs");
    }
}

#[test]
fn j_hlp_06_the_keys_of_help_and_rules_jump_and_close_works_on_every_tab() {
    let folder = folder();
    let mut h = klondike_with(&folder, |_| {});
    for from in TABS {
        for (key, to) in [('?', "Keys"), ('i', "Rules")] {
            h.type_char('?');
            h.press_until(KeyCode::Tab, |h| tab(h) == from);
            h.type_char(key);
            assert_eq!(tab(&mut h), to, "{from}");
            h.press(KeyCode::Esc);
        }
        h.type_char('?');
        h.press_until(KeyCode::Tab, |h| tab(h) == from);
        assert!(!text(&mut h).is_empty());
        h.click_on("Close [Esc]");
        assert!(h.modal().is_none(), "{from}");
    }
}
