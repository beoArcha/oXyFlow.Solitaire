//! The windows a player opens over the board: the guide, the possible moves, quick options and the
//! pause, by keys and by mouse.

use oxysol_tui::crossterm::event::{KeyCode, MouseButton, MouseEventKind};
use oxysol_tui::{Modal, Screen, Settings, SoundCue};
use tempfile::TempDir;

use crate::support::board::{
    assert_hidden, assert_shown, folder, header_line, klondike_with, moves, play_seed_five_move,
    returning, start_klondike,
};
use crate::support::harness::{Harness, STANDARD_SIZE, Setup};

/// What the footer of the guide says at its start and at its end.
const GUIDE_START: &str = "1-17 / 45";
const GUIDE_END: &str = "29-45 / 45";

const RESTART_QUESTION: &str = "Deal this game again from the beginning?";
const NEW_GAME_QUESTION: &str = "Give up this game and deal a new one?";

fn klondike(folder: &TempDir) -> Harness {
    klondike_with(folder, |_| {})
}

/// Asserts that the board clock stood still so far and runs again.
fn assert_clock_goes_on(h: &mut Harness) {
    assert!(header_line(h).contains("Time 0:00"));
    h.advance_secs(5);
    assert!(header_line(h).contains("Time 0:05"));
}

#[test]
fn j_ovl_01_the_guide_scrolls_through_all_its_parts() {
    let folder = folder();
    let mut h = klondike(&folder);
    h.type_char('g');
    assert_shown(&mut h, GUIDE_START);
    for part in ["Game  ", "Goal  ", "Keys  "] {
        assert_shown(&mut h, &format!("║ {part}"));
    }
    for (key, position) in [
        (KeyCode::Down, "2-18 / 45"),
        (KeyCode::Up, GUIDE_START),
        (KeyCode::PageDown, "16-32 / 45"),
        (KeyCode::PageUp, GUIDE_START),
        (KeyCode::End, GUIDE_END),
        (KeyCode::Down, GUIDE_END),
    ] {
        h.press(key);
        assert_shown(&mut h, position);
    }
    assert_shown(&mut h, "║ Legend  ");
    h.press(KeyCode::Up);
    h.press(KeyCode::Up);
    h.press(KeyCode::Up);
    assert_shown(&mut h, "║ Mouse  ");
    h.press(KeyCode::Home);
    assert_shown(&mut h, GUIDE_START);
}

#[test]
fn j_ovl_01_the_wheel_and_the_scrollbar_move_the_guide() {
    let folder = folder();
    let mut h = klondike(&folder);
    h.type_char('g');
    let over = h.find("Goal").expect("the guide is drawn");
    h.mouse(MouseEventKind::ScrollDown, over);
    assert_shown(&mut h, "4-20 / 45");
    h.mouse(MouseEventKind::ScrollUp, over);
    assert_shown(&mut h, GUIDE_START);

    let thumb = h.find("█║").expect("the guide has a scrollbar");
    let below = (thumb.0, thumb.1 + 30);
    h.mouse(MouseEventKind::Down(MouseButton::Left), thumb);
    h.mouse(MouseEventKind::Drag(MouseButton::Left), below);
    h.mouse(MouseEventKind::Up(MouseButton::Left), below);
    assert_shown(&mut h, GUIDE_END);
}

#[test]
fn j_ovl_01_the_guide_stops_the_clock_until_it_is_closed() {
    let closes: [fn(&mut Harness); 5] = [
        |h| h.type_char('g'),
        |h| h.press(KeyCode::Esc),
        |h| h.press(KeyCode::Enter),
        |h| h.click_on("Close [Esc]"),
        |h| h.click_on("g/Esc: close"),
    ];
    for close in closes {
        let folder = folder();
        let mut h = klondike(&folder);
        h.type_char('g');
        h.advance_secs(20);
        close(&mut h);
        assert!(h.modal().is_none());
        assert_clock_goes_on(&mut h);
    }
}

/// Opens the window of `key` on a narrow screen, makes room for the side panels and tells whether
/// the window is still there.
fn stays_open_beside_panels(key: char, panels: bool) -> bool {
    let folder = folder();
    let mut h = klondike_with(&folder, |settings| {
        settings.guide_panel = panels;
        settings.moves_panel = panels;
    });
    h.type_char(key);
    assert!(h.modal().is_some());
    h.resize(STANDARD_SIZE.0, STANDARD_SIZE.1);
    h.draw();
    h.modal().is_some()
}

#[test]
fn j_ovl_01_the_guide_gives_way_to_its_panel() {
    assert!(!stays_open_beside_panels('g', true));
    assert!(stays_open_beside_panels('g', false));
}

#[test]
fn j_ovl_02_the_moves_that_can_be_made_come_first() {
    let folder = folder();
    let mut h = klondike(&folder);
    h.type_char('v');
    let rows: Vec<bool> = h
        .lines()
        .iter()
        .filter(|line| line.contains(" ║ "))
        .filter_map(
            |line| match (line.contains("  • "), line.contains("  × ")) {
                (false, false) => line.contains("► • ").then_some(true),
                (active, _) => Some(active),
            },
        )
        .collect();
    assert_eq!(rows.len(), 17);
    assert!(
        rows.is_sorted_by(|earlier, later| earlier >= later),
        "{rows:?}"
    );
    for (key, row) in [
        (KeyCode::Down, "► • Hint"),
        (KeyCode::Tab, "► • Winnable?"),
        (KeyCode::Up, "► • Hint"),
        (KeyCode::Up, "► • Turn stock"),
        (KeyCode::Up, "► Close [Esc] ◄"),
        (KeyCode::Tab, "► • Turn stock"),
    ] {
        h.press(key);
        assert_shown(&mut h, row);
    }
}

#[test]
fn j_ovl_02_a_move_is_made_and_the_list_follows() {
    let runs: [fn(&mut Harness); 2] = [|h| h.press(KeyCode::Enter), |h| h.click_on("• Turn stock")];
    for run in runs {
        let folder = folder();
        let mut h = klondike(&folder);
        h.type_char('v');
        assert_shown(&mut h, "× Undo: Nothing to undo");
        run(&mut h);
        assert!(matches!(h.modal(), Some(Modal::Moves(_))));
        assert_eq!(moves(&h), 1);
        assert_shown(&mut h, "• Undo");
        assert_hidden(&mut h, "Nothing to undo");
    }
}

#[test]
fn j_ovl_02_a_move_that_cannot_be_made_is_refused_with_its_reason() {
    let ways: [[fn(&mut Harness); 2]; 2] = [
        [
            |h| {
                h.press_until(KeyCode::Down, |h| {
                    h.text().contains("► × Undo: Nothing to undo")
                });
            },
            |h| h.press(KeyCode::Enter),
        ],
        [
            |h| h.click_on("Undo: Nothing to undo"),
            |h| h.click_on("Undo: Nothing to undo"),
        ],
    ];
    for [reach, run] in ways {
        let folder = folder();
        let mut h = klondike(&folder);
        h.type_char('v');
        let mark = h.cue_count();
        reach(&mut h);
        let cues = h.cues_since(mark);
        assert!(!cues.is_empty());
        assert!(
            cues.iter().all(|cue| *cue == SoundCue::MenuMove),
            "{cues:?}"
        );
        let mark = h.cue_count();
        run(&mut h);
        assert_eq!(h.cues_since(mark), [SoundCue::MenuUnavailable]);
        assert!(matches!(h.modal(), Some(Modal::Moves(_))));
        assert_shown(&mut h, "► × Undo: Nothing to undo");
        assert_eq!(moves(&h), 0);
    }
}

#[test]
fn j_ovl_02_the_window_closes_by_itself_only_for_another_window_or_screen() {
    let folder = folder();
    let mut h = klondike(&folder);
    play_seed_five_move(&mut h);
    h.type_char('v');
    h.click_on("• Restart");
    assert_shown(&mut h, RESTART_QUESTION);
    h.press(KeyCode::Esc);
    assert_eq!((h.screen(), moves(&h)), (Screen::Board, 1));

    h.type_char('v');
    h.click_on("• New game");
    assert_shown(&mut h, NEW_GAME_QUESTION);
    h.click_on("Yes");
    assert!(h.modal().is_none());
    assert_eq!((h.screen(), moves(&h)), (Screen::Board, 0));
}

#[test]
fn j_ovl_02_the_moves_close_in_every_way_and_give_way_to_their_panel() {
    let closes: [fn(&mut Harness); 4] = [
        |h| h.type_char('v'),
        |h| h.press(KeyCode::Esc),
        |h| h.click_on("Close [Esc]"),
        |h| h.click_on("v/Esc: close"),
    ];
    for close in closes {
        let folder = folder();
        let mut h = klondike(&folder);
        h.type_char('v');
        h.advance_secs(20);
        close(&mut h);
        assert!(h.modal().is_none());
        assert_clock_goes_on(&mut h);
    }
    assert!(!stays_open_beside_panels('v', true));
    assert!(stays_open_beside_panels('v', false));
}

/// Everything the focus reaches in quick options, in order, by what stands behind its marker.
const QUICK_RING: [&str; 19] = [
    "Maximum volume ..",
    "Game music ..",
    "Effects ..",
    "Glow around ..",
    "Target marks ..",
    "Guide ..",
    "Possible moves ..",
    "Auto-finish ..",
    "Quick move ..",
    "Waste card (e) ..",
    "Message when no move is left ..",
    "Hints may use ..",
    "Stock cards remembered ..",
    "Best move ..",
    "New game [n] ◄",
    "Restart [R] ◄",
    "Winnable? [w] ◄",
    "Best move [b] ◄",
    "Close [Esc] ◄",
];

fn quick_options(folder: &TempDir, change: impl FnOnce(&mut Settings)) -> Harness {
    let mut h = klondike_with(folder, change);
    h.type_char('o');
    h
}

/// Walks once around the focus ring and gives what it reached.
fn walk(h: &mut Harness, key: KeyCode) -> Vec<&'static str> {
    let mut reached = Vec::new();
    for _ in 0..=QUICK_RING.len() {
        let text = h.text();
        let here = QUICK_RING
            .into_iter()
            .find(|name| text.contains(&format!("► {name}")))
            .expect("the focus is marked");
        if reached.first() == Some(&here) {
            return reached;
        }
        reached.push(here);
        h.press(key);
    }
    reached
}

#[test]
fn j_ovl_03_the_focus_walks_all_rows_and_buttons_both_ways() {
    let folder = folder();
    let mut h = quick_options(&folder, |settings| settings.audio.game_music.enabled = true);
    let mut backwards = QUICK_RING;
    backwards[1..].reverse();
    for (key, ring) in [
        (KeyCode::Tab, QUICK_RING),
        (KeyCode::Down, QUICK_RING),
        (KeyCode::BackTab, backwards),
        (KeyCode::Up, backwards),
    ] {
        assert_eq!(walk(&mut h, key), ring, "{key:?}");
    }
}

#[test]
fn j_ovl_03_a_switch_that_is_off_takes_what_needs_it_out_of_reach() {
    for (change, unreachable) in [
        (
            (|settings| settings.audio.enabled = false) as fn(&mut Settings),
            &["Game music ..", "Effects .."][..],
        ),
        (
            |settings| settings.quick_move = false,
            &["Waste card (e) .."][..],
        ),
        (
            |settings| settings.best_move = false,
            &["Best move [b] ◄"][..],
        ),
    ] {
        let folder = folder();
        let mut h = quick_options(&folder, change);
        let reached = walk(&mut h, KeyCode::Tab);
        let mut expected = QUICK_RING.to_vec();
        expected.retain(|name| !unreachable.contains(name));
        assert_eq!(reached, expected);
    }
}

#[test]
fn j_ovl_03_without_the_best_move_its_button_is_not_drawn() {
    for best_move in [true, false] {
        let folder = folder();
        let mut h = quick_options(&folder, |settings| settings.best_move = best_move);
        assert_eq!(h.find("Best move [b]").is_some(), best_move);
    }
}

#[test]
fn j_ovl_03_a_blocked_row_is_in_parentheses_and_leads_to_its_switch() {
    for (change, row, value, blocker) in [
        (
            (|settings| settings.audio.enabled = false) as fn(&mut Settings),
            "Game music ..",
            "(On ",
            "► Maximum volume ..",
        ),
        (
            (|settings| settings.audio.enabled = false) as fn(&mut Settings),
            "Effects ..",
            "(On ",
            "► Maximum volume ..",
        ),
        (
            |settings| settings.quick_move = false,
            "Waste card (e) ..",
            "(To the best pile)",
            "► Quick move ..",
        ),
    ] {
        let folder = folder();
        let mut h = quick_options(&folder, |settings| {
            settings.audio.game_music.enabled = true;
            change(settings);
        });
        let before = h.saved_settings();
        let drawn = row_of(&mut h, row);
        assert!(drawn.contains(value), "{drawn}");
        h.press(KeyCode::BackTab);
        assert_hidden(&mut h, blocker);
        h.click_on(row);
        assert_shown(&mut h, blocker);
        assert_eq!(h.saved_settings(), before);
    }
}

/// The line of the screen that shows `label`.
fn row_of(h: &mut Harness, label: &str) -> String {
    let (_, row) = h.find(label).expect("the row is drawn");
    h.lines()[usize::from(row)].clone()
}

#[test]
fn j_ovl_03_the_arrows_and_a_click_change_a_row_at_once() {
    let folder = folder();
    let mut h = quick_options(&folder, |_| {});
    for _ in 0..4 {
        h.press(KeyCode::Down);
    }
    let shown = h.saved_settings().target_marks;
    h.press(KeyCode::Right);
    assert_eq!(h.saved_settings().target_marks, !shown);
    h.press(KeyCode::Left);
    assert_eq!(h.saved_settings().target_marks, shown);
    h.click_on("Target marks ..");
    assert_eq!(h.saved_settings().target_marks, !shown);

    for _ in 0..4 {
        h.press(KeyCode::BackTab);
    }
    h.press(KeyCode::Left);
    assert_eq!(h.saved_settings().audio.master, 75);
    h.press(KeyCode::Right);
    assert_eq!(h.saved_settings().audio.master, 80);
}

#[test]
fn j_ovl_03_a_volume_is_set_by_a_click_and_a_drag_on_its_track() {
    for (label, level) in [
        (
            "Maximum volume ..",
            (|settings| settings.audio.master) as fn(&Settings) -> u8,
        ),
        ("Game music ..", |settings| settings.audio.game_music.level),
        ("Effects ..", |settings| settings.audio.effects.level),
    ] {
        let folder = folder();
        let mut h = quick_options(&folder, |settings| settings.audio.game_music.enabled = true);
        let (_, row) = h.find(label).expect("the row is drawn");
        let line = row_of(&mut h, label);
        let track = line.chars().position(|cell| cell == '[');
        let track = track.and_then(|column| u16::try_from(column).ok());
        let left = track.expect("the volume is drawn") + 1;
        h.click(left, row);
        let low = level(&h.saved_settings());
        assert!(low < 10, "{label} {low}");
        h.mouse(MouseEventKind::Down(MouseButton::Left), (left, row));
        h.mouse(MouseEventKind::Drag(MouseButton::Left), (left + 20, row));
        h.mouse(MouseEventKind::Up(MouseButton::Left), (left + 20, row));
        assert_eq!(level(&h.saved_settings()), 100, "{label}");
    }
}

#[test]
fn j_ovl_03_the_buttons_act_like_their_keys() {
    let restarts: [fn(&mut Harness); 3] = [
        |h| h.type_char('R'),
        |h| h.click_on("Restart [R]"),
        |h| press_button(h, "Restart [R]"),
    ];
    let new_games: [fn(&mut Harness); 3] = [
        |h| h.type_char('n'),
        |h| h.click_on("New game [n]"),
        |h| press_button(h, "New game [n]"),
    ];
    for (asks, question) in [(restarts, RESTART_QUESTION), (new_games, NEW_GAME_QUESTION)] {
        for ask in asks {
            let folder = folder();
            let mut h = klondike(&folder);
            play_seed_five_move(&mut h);
            h.type_char('o');
            ask(&mut h);
            assert_shown(&mut h, question);
            assert_hidden(&mut h, "Quick options");
            h.press(KeyCode::Esc);
            assert!(h.modal().is_none());
            assert_eq!(moves(&h), 1);
        }
    }
}

/// Walks to the button `label` with the arrows, from the last button to the left, and presses it.
fn press_button(h: &mut Harness, label: &str) {
    h.press(KeyCode::BackTab);
    let focused = format!("► {label} ◄");
    h.press_until(KeyCode::Left, |h| h.text().contains(&focused));
    h.press(KeyCode::Enter);
}

#[test]
fn j_ovl_03_the_check_answers_inside_the_window_and_the_best_move_closes_it() {
    let checks: [fn(&mut Harness); 2] =
        [|h| h.type_char('w'), |h| press_button(h, "Winnable? [w]")];
    let hints: [fn(&mut Harness); 2] = [|h| h.type_char('b'), |h| press_button(h, "Best move [b]")];
    for (check, hint) in checks.into_iter().zip(hints) {
        let folder = folder();
        let mut h = quick_options(&folder, |_| {});
        assert_hidden(&mut h, "This deal: ");
        check(&mut h);
        h.advance_secs(0);
        assert!(matches!(h.modal(), Some(Modal::Quick(_))));
        assert_shown(&mut h, "║ This deal: ? unknown");
        h.press(KeyCode::Esc);
        h.type_char('o');
        hint(&mut h);
        assert!(h.modal().is_none());
    }
}

#[test]
fn j_ovl_04_the_pause_ends_with_the_game_as_it_was() {
    let ends: [fn(&mut Harness); 4] = [
        |h| h.press(KeyCode::Esc),
        |h| h.press(KeyCode::Enter),
        |h| {
            h.press(KeyCode::Tab);
            h.press(KeyCode::Left);
            assert_shown(h, "► Continue ◄");
            h.press(KeyCode::Enter);
        },
        |h| h.click_on("Continue"),
    ];
    for end in ends {
        let folder = folder();
        let mut h = klondike(&folder);
        let board = h.lines()[2..27].to_vec();
        h.type_char('p');
        assert_shown(&mut h, "► Continue ◄");
        h.advance_secs(20);
        end(&mut h);
        assert!(h.modal().is_none());
        assert_eq!(h.lines()[2..27], board);
        assert_clock_goes_on(&mut h);
    }
}

#[test]
fn j_ovl_04_the_pause_hides_the_side_panels_and_keeps_the_clock_in_sight() {
    let folder = folder();
    let mut h = Setup {
        size: STANDARD_SIZE,
        ..returning(|_| {})
    }
    .open(folder.path());
    start_klondike(&mut h);
    h.type_char('p');
    for hidden in ["Guide", "Possible moves", "♠", "Do:"] {
        assert_hidden(&mut h, hidden);
    }
    h.advance_secs(20);
    assert!(h.lines()[0].contains("Time 0:00"), "{}", h.text());
}

#[test]
fn j_ovl_04_a_restart_from_the_pause_asks_first() {
    let restarts: [fn(&mut Harness); 3] = [
        |h| {
            h.press(KeyCode::Tab);
            h.press(KeyCode::Enter);
        },
        |h| {
            h.press(KeyCode::Right);
            h.press(KeyCode::Enter);
        },
        |h| h.click_on("Restart"),
    ];
    for restart in restarts {
        let folder = folder();
        let mut h = klondike(&folder);
        play_seed_five_move(&mut h);
        h.type_char('p');
        restart(&mut h);
        assert_shown(&mut h, RESTART_QUESTION);
        assert_eq!(moves(&h), 1);
        h.click_on("Yes");
        assert!(h.modal().is_none());
        assert_eq!((h.screen(), moves(&h)), (Screen::Board, 0));
    }
}
