//! How a game ends: the win dialog with its celebration, its sound and the personal bests, and the
//! dialogs of a game that can go no further, by keys and by mouse.

use oxysol_core::PileRef;
use oxysol_tui::crossterm::event::{KeyCode, MouseButton, MouseEventKind};
use oxysol_tui::{Lane, Modal, Screen, Settings};
use tempfile::TempDir;

use crate::support::board::{
    assert_hidden, assert_now, assert_shown, cards_in, click_pile, focus_tableau, folder, moves,
    open_deal, returning,
};
use crate::support::deals::positions::{FREECELL_NO_MOVES, FREECELL_NO_WIN, GOLF_NO_MOVES};
use crate::support::deals::wins::KLONDIKE_WIN;
use crate::support::harness::{Harness, Setup};
use crate::support::solver::{Finding, SolverDesk};

/// The moves of `KLONDIKE_WIN` before the one that wins.
const MOVES_BEFORE_THE_WIN: usize = 119;

/// The moves of each deal before the one that leaves no legal move.
const GOLF_MOVES_BEFORE_THE_END: usize = 15;
const FREECELL_MOVES_BEFORE_THE_END: usize = 3;

/// The moves of `FREECELL_NO_WIN`.
const MOVES_TO_A_LOST_POSITION: usize = 5;

/// Seconds after which every celebration has ended.
const CELEBRATION_SECONDS: u64 = 10;

/// The seconds of play before the win, and how the dialog tells them.
const SECONDS_OF_PLAY: u64 = 65;
const TIME_OF_PLAY: &str = "Time: 1:05";

/// What the win dialog shows while the celebration plays, and never after it.
const SKIP: &str = "Skip [Esc]";

const BEST_TIME: &str = "Best time for Klondike, Draw 1!";
const FEWEST_MOVES: &str = "Fewest moves for Klondike, Draw 1!";

fn before_the_win(folder: &TempDir, change: impl FnOnce(&mut Settings)) -> Harness {
    open_deal(
        folder.path(),
        &KLONDIKE_WIN,
        returning(change),
        MOVES_BEFORE_THE_WIN,
    )
}

/// The win dialog as the winning move has just opened it.
fn won(folder: &TempDir, change: impl FnOnce(&mut Settings)) -> Harness {
    let mut h = before_the_win(folder, change);
    h.advance_secs(SECONDS_OF_PLAY);
    h.type_char('e');
    assert!(matches!(h.modal(), Some(Modal::Win(_))));
    h
}

#[test]
fn j_ovl_05_the_celebration_plays_to_its_end_or_is_skipped() {
    let ends: [fn(&mut Harness); 4] = [
        |h| h.advance_secs(CELEBRATION_SECONDS),
        |h| h.press(KeyCode::Esc),
        |h| h.click_on(SKIP),
        |h| {
            h.press(KeyCode::BackTab);
            assert_shown(h, "► Skip [Esc] ◄");
            h.press(KeyCode::Enter);
        },
    ];
    let mut last_pictures = Vec::new();
    for end in ends {
        let folder = folder();
        let mut h = won(&folder, |_| {});
        assert_shown(&mut h, "The game is solved.");
        assert_shown(&mut h, "Moves: 120");
        assert_shown(&mut h, TIME_OF_PLAY);
        assert_shown(&mut h, SKIP);
        end(&mut h);
        assert_hidden(&mut h, SKIP);
        last_pictures.push(picture(&mut h));
        assert!(h.modal().is_some());
        h.press(KeyCode::Esc);
        assert!(h.modal().is_none());
        assert_now(&mut h, "Now: Game won");
    }
    assert!(last_pictures.iter().all(|shown| *shown == last_pictures[0]));
}

/// The rows of the win dialog from its first line to the time.
fn picture(h: &mut Harness) -> Vec<String> {
    let lines = h.lines();
    let rows = lines
        .iter()
        .skip_while(|line| !line.contains("The game is solved."))
        .take_while(|line| !line.contains("Time: "));
    rows.map(|line| line.chars().skip(17).take(66).collect())
        .collect()
}

#[test]
fn j_ovl_05_reduced_motion_shows_the_last_picture_at_once() {
    let folder_of_all = folder();
    let mut h = won(&folder_of_all, |_| {});
    h.advance_secs(CELEBRATION_SECONDS);
    let last = picture(&mut h);

    let folder = folder();
    let mut h = won(&folder, |settings| settings.reduced_motion = true);
    assert_hidden(&mut h, SKIP);
    assert_eq!(picture(&mut h), last);
    h.press(KeyCode::Esc);
    assert!(h.modal().is_none());
}

#[test]
fn j_ovl_05_the_focus_reaches_every_control_both_ways() {
    let ring = [
        "► New game ◄",
        "► Same seed ◄",
        "► Menu ◄",
        "► Win effects",
        "► Mute now [x] ◄",
        "► Mute always [Shift+X] ◄",
        "► Skip [Esc] ◄",
    ];
    let folder = folder();
    let mut h = won(&folder, |_| {});
    for (key, backwards) in [
        (KeyCode::Tab, false),
        (KeyCode::Down, false),
        (KeyCode::BackTab, true),
        (KeyCode::Up, true),
    ] {
        for step in 0..=ring.len() {
            let at = if backwards { ring.len() - step } else { step };
            assert_shown(&mut h, ring[at % ring.len()]);
            if step < ring.len() {
                h.press(key);
            }
        }
    }
}

#[test]
fn j_ovl_05_the_volume_of_the_win_is_saved() {
    let folder = folder();
    let mut h = won(&folder, |_| {});
    let level = |h: &Harness| h.saved_settings().audio.win_music.level;
    h.type_char('-');
    assert_eq!(level(&h), 95);
    h.type_char('+');
    assert_eq!(level(&h), 100);

    let (column, row) = h.find("[▬▬▬").expect("the volume is drawn");
    let (first, last) = ((column + 1, row), (column + 21, row));
    h.click(first.0, first.1);
    assert!(level(&h) < 10, "{}", level(&h));
    h.mouse(MouseEventKind::Down(MouseButton::Left), first);
    h.mouse(MouseEventKind::Drag(MouseButton::Left), last);
    h.mouse(MouseEventKind::Up(MouseButton::Left), last);
    assert_eq!(level(&h), 100);
}

#[test]
fn j_ovl_05_the_win_is_muted_now_or_for_good() {
    let mutes: [[fn(&mut Harness); 3]; 2] = [
        [
            |h| h.type_char('x'),
            |h| h.type_char('X'),
            |h| h.type_char('X'),
        ],
        [
            |h| h.click_on("Mute now [x]"),
            |h| h.click_on("Mute always [Shift+X]"),
            |h| h.click_on("Win sound on [Shift+X]"),
        ],
    ];
    for [now, always, again] in mutes {
        let folder = folder();
        let mut h = won(&folder, |_| {});
        now(&mut h);
        assert_shown(&mut h, "Muted now");
        assert!(h.saved_settings().audio.win_music.enabled);
        always(&mut h);
        assert_shown(&mut h, "Win effects  Off");
        assert!(!h.saved_settings().audio.win_music.enabled);
        again(&mut h);
        assert_shown(&mut h, "Win effects  On");
        assert!(h.saved_settings().audio.win_music.enabled);
    }
}

#[test]
fn j_ovl_05_the_buttons_lead_on() {
    for by_click in [false, true] {
        for (steps, label) in ["New game", "Same seed", "Menu"].into_iter().enumerate() {
            let folder = folder();
            let mut h = won(&folder, |_| {});
            press_button(&mut h, steps, label, by_click);
            assert!(h.modal().is_none());
            match label {
                "New game" => assert_eq!(h.screen(), Screen::GameSelect),
                "Menu" => assert_eq!(h.screen(), Screen::MainMenu),
                _ => {
                    assert_eq!((h.screen(), moves(&h)), (Screen::Board, 0));
                    let session = h.app.board().session().expect("a game runs");
                    assert_eq!(session.seed(), KLONDIKE_WIN.seed);
                }
            }
        }
    }
}

/// Presses the button `label` of a dialog, `steps` buttons to the right of the focus.
fn press_button(h: &mut Harness, steps: usize, label: &str, by_click: bool) {
    if by_click {
        let (column, row) = last_place_of(h, label);
        h.click(column, row);
        return;
    }
    for _ in 0..steps {
        h.press(KeyCode::Right);
    }
    assert_shown(h, &format!("► {label} ◄"));
    h.press(KeyCode::Enter);
}

/// The last row of a dialog over the board that shows `label`: its buttons.
fn last_place_of(h: &mut Harness, label: &str) -> (u16, u16) {
    let lines = h.lines();
    let found = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.contains('║'))
        .filter_map(|(row, line)| Some((row, line.find(label).map(|at| (line, at))?)))
        .next_back();
    let (row, (line, at)) = found.expect("the button is drawn");
    let column = line[..at].chars().count();
    (
        u16::try_from(column).expect("a column of the screen"),
        u16::try_from(row).expect("a row of the screen"),
    )
}

/// Wins the deal after `seconds`, with a king that leaves its foundation and comes back when
/// `detour`, and gives what the win dialog says about personal bests: the time and the moves.
fn win_after(folder: &TempDir, seconds: u64, detour: bool) -> (bool, bool) {
    let mut h = before_the_win(folder, |_| {});
    let mut left = seconds;
    if detour {
        for pile in [
            PileRef::Foundation(1),
            PileRef::Tableau(0),
            PileRef::Tableau(0),
            PileRef::Foundation(1),
        ] {
            click_pile(&mut h, pile);
            h.advance_secs(1);
            left -= 1;
        }
        assert_eq!(moves(&h), MOVES_BEFORE_THE_WIN + 2);
    }
    h.advance_secs(left);
    h.type_char('e');
    let text = h.text();
    assert!(text.contains("You won"), "{text}");
    (text.contains(BEST_TIME), text.contains(FEWEST_MOVES))
}

#[test]
fn j_ovl_05_only_a_better_win_is_a_personal_best() {
    let folder = folder();
    for (seconds, detour, bests, why) in [
        (60, true, (false, false), "the first win"),
        (60, false, (false, true), "fewer moves in the same time"),
        (30, false, (true, false), "less time with the same moves"),
        (30, false, (false, false), "a tie"),
    ] {
        assert_eq!(win_after(&folder, seconds, detour), bests, "{why}");
    }
}

/// The last card of `GOLF_NO_MOVES` turned from the stock.
fn golf_dead_end(folder: &TempDir, change: impl FnOnce(&mut Settings)) -> Harness {
    let mut h = open_deal(
        folder.path(),
        &GOLF_NO_MOVES,
        returning(change),
        GOLF_MOVES_BEFORE_THE_END,
    );
    assert!(h.modal().is_none());
    h.type_char('s');
    h
}

/// The last free cell of `FREECELL_NO_MOVES` filled.
fn freecell_dead_end(folder: &TempDir, change: impl FnOnce(&mut Settings)) -> Harness {
    let mut h = open_deal(
        folder.path(),
        &FREECELL_NO_MOVES,
        returning(change),
        FREECELL_MOVES_BEFORE_THE_END,
    );
    assert!(h.modal().is_none());
    focus_tableau(&mut h, 3);
    h.type_char('a');
    assert_eq!(cards_in(&h, PileRef::Cell(3)), 1);
    h
}

/// Presses every button of the dialog that `open` leads to, by key and by mouse; the position has
/// `played` moves.
fn assert_ways_out(open: impl Fn(&TempDir) -> Harness, labels: &[&str], played: usize) {
    for by_click in [false, true] {
        for (steps, label) in labels.iter().enumerate() {
            let folder = folder();
            let mut h = open(&folder);
            press_button(&mut h, steps, label, by_click);
            assert!(h.modal().is_none(), "{label}: {}", h.text());
            match *label {
                "Undo" => assert_eq!((h.screen(), moves(&h)), (Screen::Board, played - 1)),
                "Restart" => assert_eq!((h.screen(), moves(&h)), (Screen::Board, 0)),
                "New game" => assert_eq!(h.screen(), Screen::GameSelect),
                _ => assert_eq!(h.screen(), Screen::MainMenu),
            }
        }
    }
}

const WITH_UNDO: [&str; 4] = ["Undo", "Restart", "New game", "Menu"];
const WITHOUT_UNDO: [&str; 3] = ["Restart", "New game", "Menu"];

#[test]
fn j_ovl_06_the_move_that_leaves_none_opens_the_dialog() {
    let ends: [fn(&TempDir) -> Harness; 2] = [
        |folder| golf_dead_end(folder, |_| {}),
        |folder| freecell_dead_end(folder, |_| {}),
    ];
    for end in ends {
        let folder = folder();
        let mut h = end(&folder);
        assert_eq!(h.modal(), Some(&Modal::no_moves(true)));
        assert_shown(&mut h, "This game can no longer be won.");
        assert_shown(&mut h, "► Undo ◄");
        h.press(KeyCode::Esc);
        assert!(h.modal().is_none());
        assert_now(&mut h, "Now: No legal moves");
        h.type_char('h');
        assert_eq!(h.modal(), Some(&Modal::no_moves(true)));
    }
}

#[test]
fn j_ovl_06_the_buttons_lead_out_of_the_dead_end() {
    assert_ways_out(
        |folder| golf_dead_end(folder, |_| {}),
        &WITH_UNDO,
        GOLF_MOVES_BEFORE_THE_END + 1,
    );
}

#[test]
fn j_ovl_06_a_game_without_undo_has_no_button_for_it() {
    let folder = folder();
    let mut h = golf_dead_end(&folder, |settings| settings.undo_allowed = false);
    assert_eq!(h.modal(), Some(&Modal::no_moves(false)));
    assert_shown(&mut h, "► Restart ◄");
    assert_ways_out(
        |folder| golf_dead_end(folder, |settings| settings.undo_allowed = false),
        &WITHOUT_UNDO,
        GOLF_MOVES_BEFORE_THE_END + 1,
    );
}

#[test]
fn j_ovl_06_with_the_switch_off_the_dialog_waits_for_the_hint_key() {
    let folder = folder();
    let mut h = golf_dead_end(&folder, |settings| settings.no_moves_dialog = false);
    assert!(h.modal().is_none());
    assert_now(
        &mut h,
        "Now: No legal moves: this game can no longer be won",
    );
    h.type_char('h');
    assert_eq!(h.modal(), Some(&Modal::no_moves(true)));
}

#[test]
fn j_ovl_06_a_best_move_that_is_not_found_leads_to_the_dialog() {
    for no_moves_dialog in [true, false] {
        let folder = folder();
        let desk = SolverDesk::default();
        let setup = Setup {
            solver: Some(desk.clone()),
            ..returning(|settings| settings.no_moves_dialog = no_moves_dialog)
        };
        let mut h = open_deal(folder.path(), &GOLF_NO_MOVES, setup, usize::MAX);
        assert!(h.modal().is_none());
        h.type_char('b');
        desk.answer(Lane::Position, Finding::Unknown);
        h.advance_secs(0);
        assert_eq!(h.modal(), Some(&Modal::no_moves(true)));
    }
}

/// `FREECELL_NO_WIN`, which still has legal moves, with the dialog of its lost position. Only the
/// best move asks the solver, which finds no win.
fn lost_position(
    folder: &TempDir,
    undo_allowed: bool,
    no_moves_dialog: bool,
    key: char,
) -> Harness {
    let desk = SolverDesk::default();
    let setup = Setup {
        solver: Some(desk.clone()),
        ..returning(|settings| {
            settings.no_moves_dialog = no_moves_dialog;
            settings.undo_allowed = undo_allowed;
        })
    };
    let mut h = open_deal(
        folder.path(),
        &FREECELL_NO_WIN,
        setup,
        MOVES_TO_A_LOST_POSITION,
    );
    assert!(h.modal().is_none());
    let asked = desk.asked();
    h.type_char(key);
    let by_solver = key == 'b';
    assert_eq!(desk.asked() - asked, usize::from(by_solver));
    if by_solver {
        desk.answer(Lane::Position, Finding::NoWin);
        h.advance_secs(0);
    }
    h
}

#[test]
fn j_ovl_07_a_lost_position_says_so_whatever_the_switch_says() {
    for (key, no_moves_dialog) in [('h', true), ('h', false), ('b', true), ('b', false)] {
        let folder = folder();
        let mut h = lost_position(&folder, true, no_moves_dialog, key);
        assert_eq!(h.modal(), Some(&Modal::no_win(true)), "{key}");
        assert_shown(&mut h, "No win is possible from here");
        assert_shown(&mut h, "No sequence of moves leads to a win.");
        h.press(KeyCode::Esc);
        assert!(h.modal().is_none());
        assert_eq!(moves(&h), MOVES_TO_A_LOST_POSITION);
    }
}

#[test]
fn j_ovl_07_the_buttons_lead_out_as_without_moves() {
    for (undo_allowed, labels) in [(true, &WITH_UNDO[..]), (false, &WITHOUT_UNDO[..])] {
        assert_ways_out(
            |folder| lost_position(folder, undo_allowed, true, 'h'),
            labels,
            MOVES_TO_A_LOST_POSITION,
        );
    }
}
