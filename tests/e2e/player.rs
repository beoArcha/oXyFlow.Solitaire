//! The player window: the list of pieces, what plays, the rows Timbre and Sound, the buttons and a
//! game without a sound output, by keys and by mouse.

use oxysol_tui::crossterm::event::{KeyCode, MouseButton, MouseEventKind};
use oxysol_tui::settings::GlyphMode;

use crate::support::board::{assert_hidden, assert_shown, folder, returning};
use crate::support::harness::{Harness, Setup};
use crate::support::play::Hand;
use crate::support::player::{
    FIELDS, Input, STOPPED, TAB, assert_plays, assert_silent, chosen, clock, focus, ids, is_open,
    is_refused, key_line, last_title, on_the_row, open_by_keys, player, playing, started, tab_to,
    title,
};
use crate::support::settings::{focused_row, row_cell, row_line};
use crate::support::sound::library;

#[test]
fn j_ply_01_the_row_opens_the_window_and_closing_gives_the_music_back() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = on_the_row(returning(|_| {}), &folder);
        assert!(!h.sound().music_held);
        match hand {
            Hand::Keys => h.press(KeyCode::Enter),
            Hand::Mouse => h.click_on("Open..."),
        }
        assert!(is_open(&h));
        assert!(h.sound().music_held);
        assert_silent(&mut h);
        h.press(KeyCode::Enter);
        assert_plays(&mut h, &title(0));
        assert!(h.sound().music_held);
        match hand {
            Hand::Keys => h.press(KeyCode::Esc),
            Hand::Mouse => h.click_on("Esc: Close"),
        }
        assert!(h.modal().is_none());
        assert!(!h.sound().music_held && !h.sound().is_playing());
        assert_eq!(focused_row(&mut h).as_deref(), Some("Player window"));
    }
}

#[test]
fn j_ply_01_every_piece_of_the_library_is_listed_in_its_order() {
    let folder = folder();
    let mut h = player(&folder);
    let titles: Vec<String> = library().into_iter().map(|piece| piece.title).collect();
    let mut listed = vec![chosen(&mut h)];
    for _ in 1..titles.len() {
        h.press(KeyCode::Down);
        listed.push(chosen(&mut h));
    }
    assert_eq!(listed, titles);
}

#[test]
fn j_ply_01_a_piece_shows_its_genre_place_permission_and_length() {
    let folder = folder();
    let mut h = player(&folder);
    let row = |h: &mut Harness, title: &str| {
        h.press(KeyCode::Home);
        h.press_until(KeyCode::Down, |h| chosen(h) == title);
        let (_, row) = h.find(title).expect("the piece shows");
        let line = h.lines().swap_remove(usize::from(row));
        let cells: Vec<&str> = line.split("  ").map(str::trim).collect();
        let cells = cells.into_iter().skip_while(|cell| !cell.contains(title));
        let cells = cells.skip(1).filter(|cell| !cell.is_empty()).take(4);
        cells.map(str::to_owned).collect::<Vec<_>>()
    };
    for (title, cells) in [
        ("Quiet Foundation", ["Calm", "In the game", "Yes"]),
        (
            "Wśród nocnej ciszy",
            ["Winter holidays", "In the game", "No"],
        ),
        ("First Deal", ["–", "Main menu", "Yes"]),
        ("Full Table", ["Drum roll", "After a win", "Yes"]),
    ] {
        let shown = row(&mut h, title);
        let shown: Vec<&str> = shown
            .iter()
            .map(|cell| cell.trim_end_matches([' ', '█', '░', '║']))
            .collect();
        assert_eq!(shown[..3], cells, "{title}");
        assert_eq!(shown[3], clock(title));
    }
    h.click_on("Full Table");
    let now = format!(
        "Playing: Full Table (Drum roll)   0:00 / {}",
        clock("Full Table")
    );
    assert_shown(&mut h, &now);
    assert_shown(&mut h, "Title");
    for heading in ["Genre", "Where it plays", "Game picks", "Length"] {
        assert_shown(&mut h, heading);
    }
}

#[test]
fn j_ply_01_the_labels_name_their_keys() {
    let labels = [
        "t: Sound style",
        "Up: Previous",
        "p: Play",
        "Down: Next",
        "Esc: Close",
    ];
    for symbols in [GlyphMode::Unicode, GlyphMode::Ascii] {
        let folder = folder();
        let setup = returning(|settings| settings.glyph_mode = symbols);
        let mut h = Setup {
            pieces: library(),
            ..setup
        }
        .open(folder.path());
        open_by_keys(&mut h);
        labels.iter().for_each(|label| assert_shown(&mut h, label));
        h.press(KeyCode::Enter);
        assert_shown(&mut h, "p: Stop");
        if symbols == GlyphMode::Ascii {
            for sign in ['►', '◄', '↑', '↓', '■', '♫', '–', '█', '║'] {
                assert!(!h.text().contains(sign), "{sign}");
            }
            assert_shown(&mut h, ">~");
        }
    }
}

/// The part of the window that says how much of the piece has played.
fn time(title: &str, seconds: u64) -> String {
    format!("   0:{seconds:02} / {}", clock(title))
}

#[test]
fn j_ply_02_the_arrows_choose_while_nothing_plays_and_play_the_neighbour_else() {
    let folder = folder();
    let mut h = player(&folder);
    let [first, second, third] = [0, 1, 2].map(title);
    assert_eq!(key_line(&mut h), format!("{TAB}   Enter: Play"));
    assert!(is_refused(&mut h, |h| h.press(KeyCode::Up)));
    h.press(KeyCode::Down);
    assert_eq!(chosen(&mut h), second);
    assert_silent(&mut h);
    assert_shown(&mut h, STOPPED);

    h.press(KeyCode::Enter);
    assert_plays(&mut h, &second);
    assert_eq!(
        key_line(&mut h),
        format!("Left/Right: Seek   {TAB}   Enter: Restart")
    );
    h.advance_secs(1);
    h.advance_secs(4);
    assert_shown(&mut h, &time(&second, 4));
    h.press(KeyCode::Enter);
    assert_shown(&mut h, &time(&second, 0));
    h.press(KeyCode::Down);
    assert_plays(&mut h, &third);
    assert_eq!(chosen(&mut h), third);
    h.press(KeyCode::Up);
    h.press(KeyCode::Up);
    assert_plays(&mut h, &first);
    assert!(is_refused(&mut h, |h| h.press(KeyCode::Up)));
    assert_plays(&mut h, &first);
    assert_eq!(started(&h), ids([1, 1, 2, 1, 0]));
}

#[test]
fn j_ply_02_p_stops_what_plays_and_else_plays_the_chosen_piece() {
    let folder = folder();
    let mut h = player(&folder);
    h.press(KeyCode::Down);
    h.type_char('p');
    assert_plays(&mut h, &title(1));
    h.type_char('p');
    assert_silent(&mut h);
    assert_shown(&mut h, STOPPED);
    h.click_on("p: Play");
    assert_plays(&mut h, &title(1));
    h.click_on("p: Stop");
    assert_silent(&mut h);
}

#[test]
fn j_ply_02_the_far_keys_choose_without_starting_a_piece() {
    let folder = folder();
    let mut h = player(&folder);
    let last = library().len() - 1;
    h.press(KeyCode::PageDown);
    let page = chosen(&mut h);
    assert!(page != title(0) && page != title(last));
    h.press(KeyCode::PageUp);
    assert_eq!(chosen(&mut h), title(0));
    h.press(KeyCode::End);
    assert_eq!(chosen(&mut h), title(last));
    assert!(is_refused(&mut h, |h| h.press(KeyCode::Down)));
    assert_silent(&mut h);
    h.press(KeyCode::Enter);
    assert!(is_refused(&mut h, |h| h.press(KeyCode::Down)));
    assert_plays(&mut h, &title(last));
    h.press(KeyCode::Home);
    assert_eq!(chosen(&mut h), title(0));
    assert_eq!(started(&h), ids([last]));
    assert!(h.sound().is_playing());
    assert_eq!(
        key_line(&mut h),
        format!("Left/Right: Seek   {TAB}   Enter: Play")
    );
}

#[test]
fn j_ply_02_the_far_keys_and_the_wheel_leave_the_focus_on_another_field() {
    let folder = folder();
    let mut h = player(&folder);
    let cell = h.find(&title(0)).expect("the first piece shows");
    for field in ["Sound style", "Next"] {
        tab_to(&mut h, field);
        for key in [
            KeyCode::End,
            KeyCode::PageUp,
            KeyCode::PageDown,
            KeyCode::Home,
        ] {
            let before = chosen(&mut h);
            h.press(key);
            assert_ne!(chosen(&mut h), before, "{key:?}");
            assert_eq!(focus(&mut h), field, "{key:?}");
        }
        h.mouse(MouseEventKind::ScrollDown, cell);
        assert_hidden(&mut h, &title(0));
        h.mouse(MouseEventKind::ScrollUp, cell);
        assert_eq!(focus(&mut h), field);
    }
    assert!(started(&h).is_empty());
}

#[test]
fn j_ply_02_a_click_plays_a_piece_and_the_wheel_and_the_bar_only_scroll() {
    let folder = folder();
    let mut h = player(&folder);
    let last = library().len() - 1;
    let [first, third, final_piece] = [0, 2, last].map(title);
    h.click_on(&third);
    assert_plays(&mut h, &third);
    assert_eq!(chosen(&mut h), third);
    h.advance_secs(1);
    h.advance_secs(4);
    assert_shown(&mut h, &time(&third, 4));
    h.click_on(&third);
    assert_plays(&mut h, &third);
    assert_shown(&mut h, &time(&third, 0));

    let cell = h.find(&first).expect("the first piece shows");
    h.mouse(MouseEventKind::ScrollDown, cell);
    assert_hidden(&mut h, &first);
    h.mouse(MouseEventKind::ScrollUp, cell);
    assert_eq!(chosen(&mut h), third);

    let (column, bottom) = h.find("░║").expect("the list has a scroll bar");
    let left = MouseButton::Left;
    h.mouse(MouseEventKind::Down(left), (column, cell.1));
    h.mouse(MouseEventKind::Drag(left), (column, bottom + 10));
    h.mouse(MouseEventKind::Up(left), (column, bottom + 10));
    assert_shown(&mut h, &final_piece);
    assert_eq!(started(&h), ids([2, 2]));
    h.click_on(&final_piece);
    assert_plays(&mut h, &final_piece);
}

/// Plays the first piece for seven seconds, makes `change` at `field` and asserts that the timbre
/// changed under the piece.
fn assert_timbre_changes(h: &mut Harness, field: &str, change: Input) {
    h.press(KeyCode::Enter);
    h.advance_secs(1);
    h.advance_secs(7);
    tab_to(h, field);
    assert!(row_line(h, "t: Sound style").contains("Soft"));
    change(h);
    assert!(row_line(h, "t: Sound style").contains("Retro"));
    assert_eq!(h.saved_settings().sound_style, "retro");
    let given = h.sound().settings.clone();
    assert_eq!(given.expect("the output is configured").style, "retro");
    assert_plays(h, &title(0));
    assert_shown(h, &time(&title(0), 7));
    h.advance_secs(2);
    assert_shown(h, &time(&title(0), 9));
    assert_eq!(started(h), ids([0]));
}

#[test]
fn j_ply_03_t_takes_the_next_timbre_from_every_field_and_the_piece_goes_on() {
    for field in FIELDS {
        let folder = folder();
        let mut h = player(&folder);
        assert_timbre_changes(&mut h, field, |h| h.type_char('t'));
        assert_eq!(focus(&mut h), field);
    }
}

#[test]
fn j_ply_03_the_keys_of_the_timbre_row_change_it_under_the_piece() {
    let keys: [Input; 3] = [
        |h| h.press(KeyCode::Right),
        |h| h.press(KeyCode::Left),
        |h| h.press(KeyCode::Enter),
    ];
    for key in keys {
        let folder = folder();
        let mut h = player(&folder);
        assert_timbre_changes(&mut h, "Sound style", key);
        assert_eq!(focus(&mut h), "Sound style");
    }
}

#[test]
fn j_ply_03_a_click_takes_the_next_timbre_under_the_piece() {
    let folder = folder();
    let mut h = player(&folder);
    assert_timbre_changes(&mut h, "list", |h| h.click_on("t: Sound style"));
}

/// Asserts that the settings are saved with the sound `enabled` at `level`, and that the output got
/// them; it gets no level while the sound is off.
fn assert_sound(h: &Harness, enabled: bool, level: u8) {
    let saved = h.saved_settings().audio;
    assert_eq!((saved.enabled, saved.master), (enabled, level));
    let given = h.sound().settings.clone();
    let given = given.expect("the output is configured").audio;
    assert_eq!(given.master, if enabled { level } else { 0 });
}

#[test]
fn j_ply_03_the_sound_row_switches_and_sets_the_level_under_the_piece() {
    let folder = folder();
    let mut h = player(&folder);
    let first = title(0);
    h.press(KeyCode::Enter);
    h.advance_secs(1);
    h.advance_secs(7);
    tab_to(&mut h, "Sound style");
    assert_eq!(
        key_line(&mut h),
        format!("Left/Right/Enter: Change   {TAB}")
    );
    tab_to(&mut h, "Maximum volume");
    assert_eq!(
        key_line(&mut h),
        format!("Left/Right: Change   {TAB}   Enter: On/Off")
    );
    assert_sound(&h, true, 80);
    h.press(KeyCode::Right);
    assert_sound(&h, true, 85);
    h.press(KeyCode::Left);
    h.press(KeyCode::Left);
    assert_sound(&h, true, 75);
    h.press(KeyCode::Enter);
    assert_sound(&h, false, 75);
    h.press(KeyCode::Enter);
    assert_shown(&mut h, &time(&first, 7));

    let (bracket, row) = row_cell(&mut h, "Maximum volume", '[');
    h.click(bracket + 11, row);
    assert_sound(&h, true, 50);
    let left = MouseButton::Left;
    h.mouse(MouseEventKind::Down(left), (bracket + 11, row));
    h.mouse(MouseEventKind::Drag(left), (bracket + 17, row));
    h.mouse(MouseEventKind::Up(left), (bracket + 17, row));
    assert_sound(&h, true, 80);
    assert!(row_line(&mut h, "Maximum volume").contains("80%"));
    h.click_on("Maximum volume ..");
    assert_sound(&h, false, 80);
    h.advance_secs(3);
    assert_plays(&mut h, &first);
    assert_shown(&mut h, &time(&first, 10));
    assert_eq!(started(&h), ids([0]));
}

#[test]
fn j_ply_03_the_far_keys_set_the_ends_of_the_level_on_the_sound_row_and_a_page_moves_the_list() {
    let folder = folder();
    let mut h = player(&folder);
    tab_to(&mut h, "Maximum volume");
    for (key, level) in [(KeyCode::Home, 0), (KeyCode::End, 100)] {
        h.press(key);
        assert_sound(&h, true, level);
        assert_eq!(chosen(&mut h), title(0));
    }
    h.press(KeyCode::PageDown);
    assert_ne!(chosen(&mut h), title(0));
    h.press(KeyCode::PageUp);
    assert_eq!(chosen(&mut h), title(0));
    assert_sound(&h, true, 100);
}

#[test]
fn j_ply_04_previous_and_next_are_one_action_for_key_button_and_click() {
    let next: [Input; 3] = [
        |h| h.press(KeyCode::Down),
        |h| {
            tab_to(h, "Next");
            h.press(KeyCode::Enter);
        },
        |h| h.click_on("Down: Next"),
    ];
    let previous: [Input; 3] = [
        |h| h.press(KeyCode::Up),
        |h| {
            tab_to(h, "Previous");
            h.press(KeyCode::Enter);
        },
        |h| h.click_on("Up: Previous"),
    ];
    let [first, second] = [0, 1].map(title);
    for (forward, back) in next.into_iter().zip(previous) {
        for plays in [false, true] {
            let folder = folder();
            let mut h = player(&folder);
            if plays {
                h.press(KeyCode::Enter);
            }
            forward(&mut h);
            assert_eq!(chosen(&mut h), second);
            assert_eq!(playing(&mut h), plays.then(|| second.clone()));
            back(&mut h);
            assert_eq!(chosen(&mut h), first);
            assert_eq!(playing(&mut h), plays.then(|| first.clone()));
        }
    }
}

#[test]
fn j_ply_04_the_buttons_refuse_at_the_ends_of_the_list() {
    let folder = folder();
    let mut h = player(&folder);
    h.click_on("Up: Previous");
    assert_eq!(key_line(&mut h), TAB);
    assert!(is_refused(&mut h, |h| h.click_on("Up: Previous")));
    assert!(is_refused(&mut h, |h| h.press(KeyCode::Enter)));
    assert_eq!(chosen(&mut h), title(0));
    h.press(KeyCode::End);
    assert_eq!(key_line(&mut h), format!("{TAB}   Enter: Previous"));
    h.click_on("p: Play");
    assert_eq!(key_line(&mut h), format!("{TAB}   Enter: Stop"));
    h.press(KeyCode::Tab);
    assert_eq!(key_line(&mut h), TAB);
    assert!(is_refused(&mut h, |h| h.press(KeyCode::Enter)));
    assert!(is_refused(&mut h, |h| h.click_on("Down: Next")));
    assert_plays(&mut h, &last_title());
}

#[test]
fn j_ply_04_only_tab_moves_the_focus() {
    let key_lines = [
        "Tab: Next field   Enter: Play",
        "Left/Right/Enter: Change   Tab: Next field",
        "Left/Right: Change   Tab: Next field   Enter: On/Off",
        "Tab: Next field",
        "Left/Right: Change   Tab: Next field",
        "Left/Right/Enter: Change   Tab: Next field",
        "Tab: Next field   Enter: Previous",
        "Tab: Next field   Enter: Play",
        "Tab: Next field   Enter: Next",
        "Tab: Next field   Enter: Close",
    ];
    let folder = folder();
    let mut h = player(&folder);
    h.press(KeyCode::Down);
    for (field, keys) in FIELDS.into_iter().zip(key_lines) {
        for (key, piece) in [(KeyCode::Down, 2), (KeyCode::Up, 1)] {
            h.press(key);
            assert_eq!(chosen(&mut h), title(piece), "{field}");
            assert_eq!(focus(&mut h), field);
            assert_eq!(key_line(&mut h), keys, "{field}");
        }
        h.press(KeyCode::Tab);
    }
    for field in FIELDS.into_iter().rev() {
        h.press(KeyCode::BackTab);
        assert_eq!(focus(&mut h), field);
    }
}
