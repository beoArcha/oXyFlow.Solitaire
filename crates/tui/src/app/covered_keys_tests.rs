//! A window that takes the keys of the screen under it also takes away the hints that name them; a
//! docked help window beside the screen does so only while it has the focus.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;
use ratatui::style::Modifier;

use crate::caps::ColorDepth;
use crate::dialog::DialogRequest;
use crate::effect::Effect;
use crate::input::Input;
use crate::layout::InterfaceSize;
use crate::settings::{DockSide, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};
use crate::theme::Theme;
use crate::widgets::overlay;

const FOOTER_SCREENS: [Option<&str>; 6] = [
    None,
    Some("new_game"),
    Some("new_game_from_seed"),
    Some("stats"),
    Some("achievements"),
    Some("settings"),
];
/// The key hint that the footers of all these screens and the board share.
const HELP_HINT: &str = "?";

fn open(entry: Option<&str>, (width, height): (u16, u16)) -> Harness {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, width, height);
    if let Some(id) = entry {
        h.open_menu_entry(id);
    }
    h
}

fn last_row(h: &mut Harness) -> String {
    h.lines().last().cloned().unwrap_or_default()
}

fn has_do_row(h: &mut Harness) -> bool {
    h.lines().iter().any(|line| line.contains("Do: "))
}

#[test]
fn a_centred_window_hides_the_key_line_of_every_screen_until_it_closes() {
    for entry in FOOTER_SCREENS {
        let mut h = open(entry, (100, 30));
        let keys = last_row(&mut h);
        assert!(keys.contains(HELP_HINT), "{entry:?}: {keys:?}");

        h.type_char('?');
        let covered = last_row(&mut h);
        assert!(!covered.contains(HELP_HINT), "{entry:?}: {covered:?}");
        assert!(!covered.contains("Esc"), "{entry:?}: {covered:?}");

        h.press(KeyCode::Esc);
        assert_eq!(last_row(&mut h), keys, "{entry:?}");
    }
}

#[test]
fn a_centred_window_hides_the_key_line_of_the_typing_page() {
    let mut h = open(Some("new_game_from_seed"), (100, 30));
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    let keys = last_row(&mut h);
    assert!(keys.contains("F1: Help"), "{keys:?}");
    h.press(KeyCode::F(1));
    assert_eq!(last_row(&mut h).trim(), "");
    h.press(KeyCode::Esc);
    assert_eq!(last_row(&mut h), keys);
}

#[test]
fn the_quit_question_hides_the_key_line_too() {
    let mut h = open(None, (100, 30));
    let keys = last_row(&mut h);
    h.type_char('q');
    assert!(!last_row(&mut h).contains("Enter"));
    h.press(KeyCode::Esc);
    assert_eq!(last_row(&mut h), keys);
}

fn is_reversed(h: &mut Harness, (column, row): (u16, u16)) -> bool {
    h.text();
    h.terminal.backend().buffer()[(column, row)]
        .modifier
        .contains(Modifier::REVERSED)
}

#[test]
fn the_quit_question_takes_the_keys_and_the_hover_off_the_quick_options() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 100, 30);
    h.start_first_game();
    h.type_char('o');
    let open = h.lines();
    let toggle = h.find("Enter: On/Off").expect("the key line is drawn");
    let button = h.find("n: New game").expect("the button names its key");

    h.type_char('q');
    assert_eq!(h.find("Enter: On/Off"), None, "{}", h.text());
    assert_eq!(h.find("n: New game"), None, "{}", h.text());
    assert!(h.find("[  New game   ]").is_some(), "{}", h.text());
    for (column, row) in [toggle, button] {
        h.send(Input::Mouse(MouseEvent {
            kind: MouseEventKind::Moved,
            column: column + 1,
            row,
            modifiers: KeyModifiers::NONE,
        }));
        assert!(!is_reversed(&mut h, (column + 1, row)));
    }
    let question = h.lines();
    h.click(toggle.0 + 1, toggle.1);
    assert_eq!(h.lines(), question, "a covered key does nothing");

    h.press(KeyCode::Esc);
    assert_eq!(h.lines(), open);
}

#[test]
fn a_focused_button_under_a_window_keeps_its_markers_and_loses_the_reverse_video() {
    let mut h = open(Some("stats"), (100, 30));
    h.press(KeyCode::Tab);
    let focused = h.find("► Esc: Back ◄").expect("the button has the focus");
    assert!(is_reversed(&mut h, focused));

    h.type_char('q');
    assert_eq!(h.find("►   Back    ◄"), Some(focused), "{}", h.text());
    assert!(!is_reversed(&mut h, focused));

    h.press(KeyCode::Esc);
    assert_eq!(h.find("► Esc: Back ◄"), Some(focused));
    assert!(is_reversed(&mut h, focused));
}

#[test]
fn a_centred_window_empties_the_do_row_of_the_board_until_it_closes() {
    let mut h = Harness::new();
    h.start_first_game();
    assert!(has_do_row(&mut h));
    for window in ['v', 'o', '?', 'q'] {
        h.type_char(window);
        assert!(!has_do_row(&mut h), "{window}: {}", h.text());
        h.press(KeyCode::Esc);
        assert!(has_do_row(&mut h), "{window}: {}", h.text());
    }
}

/// The help window docked beside the screen of `entry`, and drawn, because the split of the screen
/// is known only from the first frame on.
fn docked(entry: Option<&str>) -> Harness {
    let mut h = open(entry, (160, 50));
    h.type_char('?');
    h.type_char('d');
    h.text();
    h
}

/// The place of the docked window and of the screen beside it.
fn panes(h: &Harness) -> (Rect, Rect) {
    h.app.dock_split().expect("the window is docked")
}

#[test]
fn a_docked_help_window_empties_the_key_line_of_every_screen_only_while_it_has_the_focus() {
    for entry in FOOTER_SCREENS {
        let mut h = docked(entry);
        let (_, beside) = panes(&h);
        let keys_row = |h: &mut Harness| -> String {
            let row = last_row(h);
            row.chars().take(usize::from(beside.width)).collect()
        };
        let keys = keys_row(&mut h);
        assert!(keys.contains(HELP_HINT), "{entry:?}: {keys:?}");

        h.press(KeyCode::F(6));
        let covered = keys_row(&mut h);
        assert!(!covered.contains("Esc"), "{entry:?}: {covered:?}");
        assert!(!covered.contains(HELP_HINT), "{entry:?}: {covered:?}");

        h.press(KeyCode::F(6));
        assert_eq!(keys_row(&mut h), keys, "{entry:?}");
    }
}

#[test]
fn a_docked_help_window_with_the_focus_takes_the_keys_off_the_buttons_beside_it() {
    let mut h = docked(Some("stats"));
    let place = h.find("[ Esc: Back ]").expect("the button names its key");
    h.press(KeyCode::F(6));
    assert_eq!(h.find("[   Back    ]"), Some(place), "{}", h.text());
    h.press(KeyCode::F(6));
    assert_eq!(h.find("[ Esc: Back ]"), Some(place));
}

#[test]
fn a_click_in_the_docked_help_empties_the_do_row_and_a_click_on_the_board_brings_it_back() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 160, 50);
    h.start_first_game();
    h.type_char('?');
    h.type_char('d');
    let (window, board) = panes(&h);
    assert!(has_do_row(&mut h));

    h.click(window.x + 2, window.y + window.height / 2);
    assert!(!has_do_row(&mut h), "{}", h.text());

    h.click(board.x + 1, board.bottom() - 4);
    assert!(has_do_row(&mut h), "{}", h.text());
}

#[test]
fn a_docked_help_window_without_the_focus_leaves_the_keys_of_the_screen_beside_it() {
    for entry in FOOTER_SCREENS {
        let mut h = docked(entry);
        assert_eq!(h.app.settings().help_dock, DockSide::Right);
        let row = last_row(&mut h);
        assert!(row.contains(HELP_HINT), "{entry:?}: {row:?}");
    }
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 160, 50);
    h.start_first_game();
    h.type_char('?');
    h.type_char('d');
    assert!(has_do_row(&mut h), "{}", h.text());
}

/// The cells outside the quit question that look focused.
fn focused_cells_beside_the_question(h: &mut Harness) -> Vec<(u16, u16)> {
    h.text();
    let area = h.terminal.backend().buffer().area;
    let question = overlay::geometry_for(area, &h.app.quit_question(1), InterfaceSize::default());
    let theme = Theme::new(h.app.settings().theme, ColorDepth::TrueColor);
    let looks = [theme.focus(), theme.focused_button()];
    let buffer = h.terminal.backend().buffer();
    area.positions()
        .filter(|cell| !question.frame.contains(*cell))
        .filter(|cell| {
            let style = buffer[*cell].style();
            buffer[*cell].modifier.contains(Modifier::REVERSED)
                || looks
                    .iter()
                    .any(|look| look.bg.is_some() && style.bg == look.bg)
        })
        .map(|cell| (cell.x, cell.y))
        .collect()
}

#[test]
fn under_the_quit_question_no_window_looks_focused() {
    let on_board = |keys: &'static str| {
        move || {
            let mut h = open(None, (130, 40));
            h.start_first_game();
            keys.chars().for_each(|key| h.type_char(key));
            h
        }
    };
    let win_slider = || {
        let mut h = on_board("")();
        h.app.apply(Effect::Open(DialogRequest::Win));
        for _ in 0..3 {
            h.press(KeyCode::Tab);
        }
        assert!(h.text().contains("► Win music"), "{}", h.text());
        h
    };
    let docked_help = || {
        let mut h = on_board("?d")();
        h.press(KeyCode::F(6));
        h
    };
    let player = |tabs: usize| {
        move || {
            let mut h = on_board("")();
            h.app.apply(Effect::Open(DialogRequest::Player));
            for _ in 0..tabs {
                h.press(KeyCode::Tab);
            }
            h
        }
    };
    let windows: [(&str, &dyn Fn() -> Harness); 11] = [
        ("win slider", &win_slider),
        ("docked help", &docked_help),
        ("help", &on_board("?")),
        ("rules", &on_board("i")),
        ("guide", &on_board("g")),
        ("possible moves", &on_board("v")),
        ("quick options", &on_board("o")),
        ("pause", &on_board("p")),
        ("player list", &player(0)),
        ("player style", &player(1)),
        ("player volume", &player(2)),
    ];
    let mut wrong = Vec::new();
    for (name, open) in windows {
        let mut h = open();
        h.type_char('q');
        assert!(h.app.overlays.quit_asked.is_some(), "{name}\n{}", h.text());
        let cells = focused_cells_beside_the_question(&mut h);
        if let Some(first) = cells.first() {
            wrong.push(format!("{name}: {} cells from {first:?}", cells.len()));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Opens the screen of `entry` and presses `keys` there.
fn at(entry: Option<&'static str>, keys: &'static [KeyCode]) -> Harness {
    let mut h = open(entry, (130, 40));
    keys.iter().for_each(|key| h.press(*key));
    h
}

/// The main menu with the low-vision offer, the focus on its first button.
fn at_the_offer() -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            low_vision_offered: false,
            ..Settings::default()
        }),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 130, 40);
    h.press(KeyCode::Tab);
    let yes = h.find("Yes").expect("the offer is drawn");
    assert!(is_reversed(&mut h, yes), "{}", h.text());
    h
}

#[test]
fn under_the_quit_question_no_screen_looks_focused() {
    use KeyCode::{Down, Enter, Tab};
    let screens: [(&str, Option<&'static str>, &'static [KeyCode]); 21] = [
        ("menu", None, &[]),
        ("language", None, &[KeyCode::BackTab]),
        ("language list", None, &[KeyCode::BackTab, Enter]),
        ("games", Some("new_game"), &[Down]),
        ("games undo", Some("new_game"), &[Tab]),
        ("games winnable", Some("new_game"), &[Tab, Tab]),
        ("games search", Some("new_game"), &[KeyCode::Char('/')]),
        ("seed options", Some("new_game_from_seed"), &[Down, Enter]),
        (
            "seed field",
            Some("new_game_from_seed"),
            &[Down, Enter, Enter],
        ),
        (
            "seed button",
            Some("new_game_from_seed"),
            &[Down, Enter, Enter, Tab],
        ),
        (
            "seed levels",
            Some("new_game_from_seed"),
            &[Down, Enter, Down, Down, Down, Enter],
        ),
        ("statistics", Some("stats"), &[]),
        ("statistics button", Some("stats"), &[Tab]),
        ("achievements", Some("achievements"), &[]),
        ("achievements button", Some("achievements"), &[Tab]),
        ("settings 1", Some("settings"), &[]),
        ("settings 2", Some("settings"), &[Tab]),
        ("settings 3", Some("settings"), &[Tab, Tab]),
        ("settings 4", Some("settings"), &[Tab, Tab, Tab]),
        ("settings 5", Some("settings"), &[Tab, Tab, Tab, Tab]),
        ("board", None, &[Enter, Enter]),
    ];
    let settings_under_player = || {
        let mut h = at(Some("settings"), &[]);
        h.app.apply(Effect::Open(DialogRequest::Player));
        h
    };
    let opened = screens.map(|(name, entry, keys)| (name, at(entry, keys)));
    let moves_panel = || {
        let mut h = open(None, (180, 50));
        h.start_first_game();
        h.type_char('v');
        h.press(Tab);
        h
    };
    let layers = [
        ("possible moves panel", moves_panel()),
        ("offer", at_the_offer()),
        ("settings under the player", settings_under_player()),
    ];
    let mut wrong = Vec::new();
    for (name, mut h) in opened.into_iter().chain(layers) {
        h.send(Input::Key(KeyEvent::new(
            KeyCode::Char('c'),
            KeyModifiers::CONTROL,
        )));
        assert!(h.app.overlays.quit_asked.is_some(), "{name}\n{}", h.text());
        let cells = focused_cells_beside_the_question(&mut h);
        if let Some(first) = cells.first() {
            wrong.push(format!("{name}: {} cells from {first:?}", cells.len()));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
