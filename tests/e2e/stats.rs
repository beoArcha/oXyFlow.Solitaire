//! The statistics: the summary and the history, replaying a game, copying its seed and checking
//! whether games can be won, by keys and by mouse.

use oxysol_core::{DrawCount, GameOptions, StockPasses, Variant};
use oxysol_tui::caps::{ColorDepth, TerminalCaps};
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::settings::GlyphMode;
use oxysol_tui::theme::Token;
use oxysol_tui::{AssistCounters, Lane, Outcome, Screen, Settings, Zone};
use tempfile::TempDir;

use crate::support::board::{assert_hidden, assert_shown, dealt, folder, returning};
use crate::support::deals::wins::KLONDIKE_WIN;
use crate::support::harness::{Harness, Setup, WIDE_SIZE};
use crate::support::player::is_refused;
use crate::support::solver::{Finding, SolverDesk};
use crate::support::tables::{
    Played, assert_list_moves, assert_scroll_bar_moves, drop_table, focused_of, ink_of,
    open_by_keys, rows, theme_color, write_history,
};

type Input = fn(&mut Harness);

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);

const EMPTY: &str = "No games played yet. Start one from the main menu.";
const LOAD_FAILED: &str = "The game history could not be read.";

/// The buttons that act on a game.
const GAME_BUTTONS: [&str; 4] = [
    "Play again",
    "c: Copy seed",
    "w: Check",
    "Shift+W: Check all",
];

fn open_with(folder: &TempDir, setup: Setup, games: &[Played]) -> Harness {
    let mut h = setup.open(folder.path());
    write_history(&h, games);
    open_by_keys(&mut h, "Statistics");
    assert_eq!(h.screen(), Screen::Stats);
    h
}

fn history(h: &mut Harness) -> Vec<String> {
    rows(h, "Restarts")
}

fn summary(h: &mut Harness) -> Vec<String> {
    let mut rows = rows(h, "Fewest moves");
    if let Some(end) = rows.iter().position(|row| row.starts_with("History,")) {
        rows.truncate(end);
    }
    rows
}

/// Moves the focus to the button `label` with Tab and presses it.
fn press_button(h: &mut Harness, label: &str) {
    let label = format!("► {label} ◄");
    h.press_until(KeyCode::Tab, |h| h.text().contains(&label));
    h.press(KeyCode::Enter);
}

#[test]
fn j_sta_01_an_empty_history_says_so_and_offers_only_the_way_back() {
    let opens: [Input; 2] = [
        |h| open_by_keys(h, "Statistics"),
        |h| h.click_on("Statistics"),
    ];
    let leaves: [Input; 3] = [
        |h| h.press(KeyCode::Esc),
        |h| {
            h.press(KeyCode::Tab);
            assert_shown(h, "► Esc: Back ◄");
            h.press(KeyCode::Enter);
        },
        |h| h.click_on("[ Esc: Back ]"),
    ];
    let folder = folder();
    let mut h = returning(|_| {}).open(folder.path());
    for open in opens {
        for leave in leaves {
            open(&mut h);
            assert_eq!(h.screen(), Screen::Stats);
            assert_shown(&mut h, EMPTY);
            for button in GAME_BUTTONS {
                assert_hidden(&mut h, button);
            }
            for key in ['c', 'w', 'W'] {
                assert!(is_refused(&mut h, |h| h.type_char(key)), "{key}");
            }
            assert!(is_refused(&mut h, |h| h.press(KeyCode::Enter)));
            leave(&mut h);
            assert_eq!(h.screen(), Screen::MainMenu);
        }
    }
}

/// Four Klondike games with undo and two without, then two Golf games, the last one in progress.
fn mixed_games() -> [Played; 8] {
    let klondike = |seed, outcome, seconds, moves| Played {
        end: Some((outcome, seconds, moves)),
        ..Played::won(KLONDIKE, seed)
    };
    let quick_moves = |quick, manual| AssistCounters {
        quick,
        manual,
        finish: 4,
        failed: 2,
        longest_streak: 7,
        ..AssistCounters::default()
    };
    [
        Played {
            assist: quick_moves(8, 2),
            ..klondike(11, Outcome::Won, 125, 90)
        },
        klondike(12, Outcome::Won, 100, 110),
        klondike(13, Outcome::Abandoned, 30, 12),
        Played {
            assist: quick_moves(17, 3),
            ..klondike(14, Outcome::Won, 200, 100)
        },
        Played {
            undo_allowed: false,
            restarts: 2,
            ..klondike(15, Outcome::Won, 3661, 130)
        },
        Played {
            undo_allowed: false,
            ..klondike(16, Outcome::Won, 3725, 140)
        },
        Played {
            end: Some((Outcome::Abandoned, 5, 1)),
            ..Played::won(Variant::Golf, 17)
        },
        Played {
            undo_allowed: false,
            restarts: 1,
            end: None,
            ..Played::won(Variant::Golf, 18)
        },
    ]
}

#[test]
fn j_sta_02_the_summary_and_the_history_at_the_minimum_size() {
    let folder = folder();
    let mut h = open_with(&folder, returning(|_| {}), &mixed_games());
    assert_shown(
        &mut h,
        "Won No restart Win rate Best time Fewest moves Streak",
    );
    for wide_only in ["Best streak", "Assisted"] {
        assert_hidden(&mut h, wide_only);
    }
    assert_eq!(
        summary(&mut h),
        [
            "Klondike, Draw 1 (undo) 4 3 - 75% 1:40 90 1",
            "Klondike, Draw 1 (no undo) 2 2 1 100% 1:01:01 130 2",
            "Golf (undo) 1 0 - 0% - - 0",
            "Games in progress are not counted.",
        ]
    );
    assert_shown(&mut h, "History, newest first, times in UTC ");
    assert_shown(&mut h, " Game 1 of 8");
    assert_eq!(
        history(&mut h),
        [
            "► 2023-11-15 05:13 Golf 18 · In progress - - 1",
            "2023-11-15 04:13 Golf 17 · Abandoned 0:05 1 -",
            "2023-11-15 03:13 Klondike, Draw 1 16 · Won 1:02:05 140 0",
            "2023-11-15 02:13 Klondike, Draw 1 15 · Won 1:01:01 130 2",
            "2023-11-15 01:13 Klondike, Draw 1 14 · Won 3:20 100 -",
            "2023-11-15 00:13 Klondike, Draw 1 13 · Abandoned 0:30 12 -",
            "2023-11-14 23:13 Klondike, Draw 1 12 · Won 1:40 110 -",
            "2023-11-14 22:13 Klondike, Draw 1 11 · Won 2:05 90 -",
        ]
    );
}

#[test]
fn j_sta_02_a_wide_screen_adds_the_best_streak_and_the_assisted_games() {
    let folder = folder();
    let setup = Setup {
        size: WIDE_SIZE,
        zone: Zone::Local { minutes: 90 },
        ..returning(|_| {})
    };
    let mut h = open_with(&folder, setup, &mixed_games());
    assert_shown(&mut h, "Fewest moves Streak Best streak Assisted");
    assert_eq!(
        summary(&mut h),
        [
            "Klondike, Draw 1 (undo) 4 3 - 75% 1:40 90 1 2 1",
            "Klondike, Draw 1 (no undo) 2 2 1 100% 1:01:01 130 2 2 0",
            "Golf (undo) 1 0 - 0% - - 0 0 0",
            "Games in progress are not counted.",
        ]
    );
    assert_shown(&mut h, "History, newest first, local time ");
    assert_shown(&mut h, " Game 1 of 8");
    let rows = history(&mut h);
    assert!(rows[0].starts_with("► 2023-11-15 06:43 Golf 18 "));
    assert!(rows[7].starts_with("2023-11-14 23:43 Klondike, Draw 1 11 "));
}

#[test]
fn j_sta_02_no_restart_waits_for_the_end_of_a_game_without_undo() {
    let folder = folder();
    let open = Played {
        undo_allowed: false,
        end: None,
        ..Played::won(Variant::Golf, 2)
    };
    let games = [Played::won(KLONDIKE, 1), open];
    let mut h = open_with(&folder, returning(|_| {}), &games);
    assert_shown(&mut h, "Won Win rate");
    assert_hidden(&mut h, "No restart");
    assert_eq!(
        summary(&mut h),
        [
            "Klondike, Draw 1 (undo) 1 1 100% 1:40 50 1",
            "Games in progress are not counted.",
        ]
    );
}

#[test]
fn j_sta_02_the_line_below_tells_the_quick_moves_of_the_selected_game() {
    let folder = folder();
    let mut h = open_with(&folder, returning(|_| {}), &mixed_games());
    let assisted = "Quick moves: 17 of 20 (85%) · missed 2 · best run 7 · auto-finish 4 · assisted";
    let not_assisted = "Quick moves: 8 of 10 (80%) · missed 2 · best run 7 · auto-finish 4";
    assert_hidden(&mut h, "Quick moves:");
    h.click_on("01:13 Klondike");
    assert_shown(&mut h, assisted);
    h.press(KeyCode::Down);
    assert_hidden(&mut h, "Quick moves:");
    h.press(KeyCode::End);
    assert_shown(&mut h, not_assisted);
    assert_hidden(&mut h, "· assisted");
}

#[test]
fn j_sta_02_a_long_history_scrolls_by_every_key_and_by_mouse() {
    const GAMES: usize = 40;
    let games: Vec<Played> = (1..=40).map(|n| Played::won(Variant::Golf, n)).collect();
    let folder = folder();
    let mut h = open_with(&folder, returning(|_| {}), &games);
    let shown = |h: &mut Harness| {
        let rows = history(h);
        let number = |row: &str| {
            let seed = row.split_once("Golf ").expect("a row names its game").1;
            let seed = seed.split(' ').next().and_then(|seed| seed.parse().ok());
            GAMES + 1 - seed.unwrap_or(0_usize)
        };
        let selected = number(focused_of(&rows, "►").expect("the selected game is visible"));
        assert_shown(h, &format!("Game {selected} of {GAMES}"));
        (
            number(&rows[0])..number(&rows[rows.len() - 1]) + 1,
            selected,
        )
    };
    assert_list_moves(&mut h, GAMES, shown);
    assert_scroll_bar_moves(&mut h, GAMES, shown);
}

#[test]
fn j_sta_03_a_game_is_played_again_with_its_options_and_undo_mode() {
    let strict = GameOptions {
        klondike_passes: StockPasses::Three,
        ..GameOptions::DEFAULT
    };
    let games = [
        Played {
            options: strict,
            undo_allowed: false,
            ..Played::won(KLONDIKE, 21)
        },
        Played::won(Variant::Golf, 22),
    ];
    let replays: [Input; 3] = [
        |h| h.press(KeyCode::Enter),
        |h| press_button(h, "Play again"),
        |h| h.click_on("Play again"),
    ];
    for replay in replays {
        for (row, expected) in [
            (0, (Variant::Golf, 22, GameOptions::DEFAULT, true)),
            (1, (KLONDIKE, 21, strict, false)),
        ] {
            let folder = folder();
            let mut h = open_with(&folder, returning(|_| {}), &games);
            for _ in 0..row {
                h.press(KeyCode::Down);
            }
            replay(&mut h);
            assert_eq!(dealt(&h), expected);
        }
    }
}

#[test]
fn j_sta_04_the_seed_is_copied_or_shown_where_it_cannot_be() {
    let copies: [Input; 3] = [
        |h| h.type_char('c'),
        |h| press_button(h, "c: Copy seed"),
        |h| h.click_on("c: Copy seed"),
    ];
    let games = [31, 32].map(|seed| Played::won(KLONDIKE, seed));
    for copy in copies {
        for (has_clipboard, notice, token) in [
            (true, "Copied klondike_one 31", Token::Accent),
            (
                false,
                "Could not copy the deal — it is shown here: klondike_one 31",
                Token::Error,
            ),
        ] {
            let folder = folder();
            let setup = Setup {
                copies_and_exports: has_clipboard,
                ..returning(|_| {})
            };
            let mut h = open_with(&folder, setup, &games);
            h.press(KeyCode::Down);
            copy(&mut h);
            assert_shown(&mut h, notice);
            assert_eq!(ink_of(&mut h, notice), theme_color(token));
            assert_eq!(
                h.copied(),
                if has_clipboard {
                    &["klondike_one 31"][..]
                } else {
                    &[]
                }
            );
            h.press(KeyCode::Up);
            assert_hidden(&mut h, notice);
        }
    }
}

/// Three games nobody checked; the newest one is a deal with a known win.
fn unchecked_games() -> [Played; 3] {
    [
        Played::won(Variant::Golf, 41),
        Played::won(KLONDIKE, 42),
        Played {
            options: KLONDIKE_WIN.options,
            ..Played::won(KLONDIKE_WIN.variant, KLONDIKE_WIN.seed)
        },
    ]
}

/// The seed the solver works on.
fn asked_seed(desk: &SolverDesk) -> Option<u64> {
    desk.running(Lane::Deals).map(|query| query.seed)
}

/// The signs of the checks in the history.
fn signs(h: &mut Harness) -> Vec<String> {
    let rows = history(h);
    let sign = |row: &String| {
        let words = row.split(' ');
        let found = words.filter(|word| ["√", "×", "?", "·"].contains(word));
        found.collect()
    };
    rows.iter().map(sign).collect()
}

#[test]
fn j_sta_03_04_buttons_take_left_and_right_keep_row_marked_and_name_enter() {
    let games = [Played::won(KLONDIKE, 31), Played::won(Variant::Golf, 32)];
    let unicode_caps = TerminalCaps {
        color: ColorDepth::TrueColor,
        unicode: true,
        remote: false,
    };
    let ascii_caps = TerminalCaps {
        color: ColorDepth::Ansi16,
        unicode: false,
        remote: false,
    };
    for (caps, glyph_mode, mark) in [
        (unicode_caps, GlyphMode::Unicode, "● "),
        (ascii_caps, GlyphMode::Ascii, "* "),
    ] {
        let folder = folder();
        let setup = Setup {
            caps,
            stored_settings: Some(Settings {
                low_vision_offered: true,
                glyph_mode,
                ..Settings::for_caps(&caps)
            }),
            ..returning(|_| {})
        };
        let mut h = setup.open(folder.path());
        write_history(&h, &games);
        h.click_on("Statistics");
        assert_eq!(h.screen(), Screen::Stats);
        h.press(KeyCode::Down);
        h.press(KeyCode::Right);
        h.press(KeyCode::Left);
        assert_shown(&mut h, "31");
        assert!(
            h.lines()
                .iter()
                .all(|line| !line.trim_start().starts_with(mark)),
            "list has focus marker before Tab"
        );
        h.press(KeyCode::Tab);
        let marked_rows: Vec<String> = h
            .lines()
            .into_iter()
            .filter(|line| line.trim_start().starts_with(mark))
            .collect();
        assert_eq!(marked_rows.len(), 1, "{marked_rows:?}");
        assert!(marked_rows[0].contains("31"), "{marked_rows:?}");

        let pointer = if caps.unicode { "►" } else { ">" };
        for (button, enter_label) in [
            ("c: Copy seed", "Enter: Copy seed"),
            ("w: Check", "Enter: Check"),
            ("Shift+W: Check all", "Enter: Check all"),
            ("Esc: Back", "Enter: Back"),
            ("Play again", "Enter: Play again"),
        ] {
            h.press(KeyCode::Right);
            assert_shown(&mut h, &format!("{pointer} {button}"));
            let footer = h.lines().last().cloned().unwrap_or_default();
            assert!(footer.contains(enter_label), "{enter_label}: {footer}");
        }
        for (button, enter_label) in [
            ("Esc: Back", "Enter: Back"),
            ("Shift+W: Check all", "Enter: Check all"),
            ("w: Check", "Enter: Check"),
            ("c: Copy seed", "Enter: Copy seed"),
            ("Play again", "Enter: Play again"),
        ] {
            h.press(KeyCode::Left);
            assert_shown(&mut h, &format!("{pointer} {button}"));
            let footer = h.lines().last().cloned().unwrap_or_default();
            assert!(footer.contains(enter_label), "{enter_label}: {footer}");
        }

        h.click_on("c: Copy seed");
        assert_shown(&mut h, &format!("{pointer} c: Copy seed"));
        let footer = h.lines().last().cloned().unwrap_or_default();
        assert!(footer.contains("Enter: Copy seed"), "{footer}");
        let marked_after_click: Vec<String> = h
            .lines()
            .into_iter()
            .filter(|line| line.trim_start().starts_with(mark))
            .collect();
        assert_eq!(marked_after_click.len(), 1, "{marked_after_click:?}");
        assert!(
            marked_after_click[0].contains("31"),
            "{marked_after_click:?}"
        );
    }
}

#[test]
fn j_sta_05_one_game_or_all_are_checked_and_a_check_can_be_stopped() {
    let ways: [[Input; 3]; 3] = [
        [
            |h| h.type_char('w'),
            |h| h.type_char('W'),
            |h| h.type_char('t'),
        ],
        [
            |h| press_button(h, "w: Check"),
            |h| press_button(h, "Shift+W: Check all"),
            |h| h.type_char('t'),
        ],
        [
            |h| h.click_on("w: Check"),
            |h| h.click_on("Shift+W: Check all"),
            |h| h.click_on("Checking winnable"),
        ],
    ];
    for [check, check_all, stop] in ways {
        let desk = SolverDesk::default();
        let folder = folder();
        let setup = Setup {
            solver: Some(desk.clone()),
            ..returning(|_| {})
        };
        let mut h = open_with(&folder, setup, &unchecked_games());
        assert_eq!(signs(&mut h), ["·", "·", "·"]);

        check(&mut h);
        assert_eq!(
            (desk.asked(), asked_seed(&desk)),
            (1, Some(KLONDIKE_WIN.seed))
        );
        assert_shown(&mut h, "Checking winnable: 0 of 1");
        assert!(is_refused(&mut h, |h| h.type_char('w')));
        assert_eq!(desk.asked(), 1);
        let win = KLONDIKE_WIN.moves();
        desk.answer(Lane::Deals, Finding::Win(win, None));
        h.advance_secs(1);
        assert_shown(&mut h, "Winnable check finished (1)");
        assert_eq!(signs(&mut h), ["√", "·", "·"]);

        check(&mut h);
        assert_shown(&mut h, "This game is already checked");
        assert_eq!(desk.asked(), 1);

        check_all(&mut h);
        assert_eq!((desk.asked(), asked_seed(&desk)), (3, Some(42)));
        assert_shown(&mut h, "Checking winnable: 0 of 2");
        desk.answer(Lane::Deals, Finding::NoWin);
        h.advance_secs(1);
        assert_shown(&mut h, "Checking winnable: 1 of 2");
        assert_eq!(asked_seed(&desk), Some(41));
        stop(&mut h);
        assert_hidden(&mut h, "Checking winnable");
        assert_eq!(asked_seed(&desk), None);
        assert_eq!(signs(&mut h), ["√", "×", "·"]);

        check_all(&mut h);
        assert_eq!((desk.asked(), asked_seed(&desk)), (4, Some(41)));
        desk.answer(Lane::Deals, Finding::Unknown);
        h.advance_secs(1);
        assert_shown(&mut h, "Winnable check finished (1)");
        check_all(&mut h);
        assert_shown(&mut h, "Every game is already checked");
        assert_eq!(desk.asked(), 4);

        h.press(KeyCode::Esc);
        h.click_on("Statistics");
        assert_eq!(signs(&mut h), ["√", "×", "?"], "the answers are saved");
    }
}

#[test]
fn j_sta_06_a_history_that_cannot_be_read_is_told_and_the_way_back_works() {
    let opens: [Input; 2] = [
        |h| open_by_keys(h, "Statistics"),
        |h| h.click_on("Statistics"),
    ];
    for open in opens {
        let folder = folder();
        let mut h = returning(|_| {}).open(folder.path());
        write_history(&h, &mixed_games());
        drop_table(&h, "games");
        open(&mut h);
        assert_eq!((h.screen(), h.modal()), (Screen::Stats, None));
        assert_shown(&mut h, LOAD_FAILED);
        assert_eq!(ink_of(&mut h, LOAD_FAILED), theme_color(Token::Error));
        assert_hidden(&mut h, EMPTY);
        for button in GAME_BUTTONS {
            assert_hidden(&mut h, button);
        }
        h.click_on("Esc: Back");
        assert_eq!(h.screen(), Screen::MainMenu);
    }
}
