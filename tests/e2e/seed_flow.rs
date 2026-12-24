//! "New game from seed": the game, then a typed seed, a game played before or a curated deal.

use std::path::Path;

use oxysol_core::curated::{self, Difficulty};
use oxysol_core::{DrawCount, GameOptions, StockPasses, SuitCount, Variant};
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::{Modal, Screen, Settings, Zone};

use crate::support::board::KLONDIKE_ONE_LABEL;
use crate::support::harness::{Harness, Setup};
use crate::support::menu::focused;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const CHOICES: [&str; 4] = [
    "Type a seed",
    "Played seeds",
    "Random replay",
    "Difficulty levels",
];
const GAMES_TITLE: &str = "New game from seed: choose a game";
const OPTIONS_PROMPT: &str = "Choose where the seed comes from.";
const NONE_PLAYED: &str = "No game of this variant has been played yet.";

fn answered() -> Settings {
    Settings {
        low_vision_offered: true,
        ..Settings::default()
    }
}

/// Goes from the main menu to the seed options of the game named `label`.
fn open_options(h: &mut Harness, label: &str) {
    h.click_on("New game from seed");
    h.focus_variant(label);
    h.press(KeyCode::Enter);
    assert_options(h, label);
}

fn assert_options(h: &mut Harness, label: &str) {
    let text = h.text();
    for part in [&format!("New game from seed: {label}"), OPTIONS_PROMPT] {
        assert!(text.contains(part), "{part}: {text}");
    }
    for choice in CHOICES {
        assert!(text.contains(choice), "{choice}: {text}");
    }
}

/// Opens the choice named `choice` of the seed options with the keys.
fn choose(h: &mut Harness, choice: &str) {
    for _ in CHOICES {
        if focused(h).as_deref() == Some(choice) {
            break;
        }
        h.press(KeyCode::Down);
    }
    assert_eq!(focused(h).as_deref(), Some(choice));
    h.press(KeyCode::Enter);
}

/// The game on the board: its variant, seed, rule options and whether undo is on.
fn dealt(h: &Harness) -> (Variant, u64, GameOptions, bool) {
    assert_eq!((h.screen(), h.modal()), (Screen::Board, None));
    let board = h.app.board();
    let record = board.session().expect("a game is on the board").record();
    (
        record.variant,
        record.seed,
        record.options,
        board.undo_allowed(),
    )
}

fn assert_nothing_started(h: &Harness) {
    assert_eq!((h.screen(), h.modal()), (Screen::MainMenu, None));
    assert!(h.app.board().session().is_none());
}

#[test]
fn j_sed_01_the_game_is_chosen_first_and_then_the_source_of_the_seed() {
    for by_click in [false, true] {
        let folder = tempfile::tempdir().expect("a folder for the database");
        let mut h = Setup::returning_player().open(folder.path());
        if by_click {
            h.click_on("New game from seed");
        } else {
            h.press(KeyCode::Down);
            h.press(KeyCode::Enter);
        }
        let games = h.text();
        for part in [GAMES_TITLE, "Enter Seed options"] {
            assert!(games.contains(part), "{part}: {games}");
        }
        assert!(!games.contains("Winnable deals"), "{games}");
        h.type_char('w');
        assert_eq!(h.text(), games);
        assert!(!h.app.settings().winnable_only);

        if by_click {
            h.click_on(KLONDIKE_ONE_LABEL);
        } else {
            h.focus_variant(KLONDIKE_ONE_LABEL);
            h.press(KeyCode::Enter);
        }
        assert_options(&mut h, KLONDIKE_ONE_LABEL);
        assert_nothing_started(&h);
    }
}

#[test]
fn j_sed_02_a_wrong_seed_says_what_is_wrong_and_a_right_one_deals() {
    for by_click in [false, true] {
        let folder = tempfile::tempdir().expect("a folder for the database");
        let mut h = Setup::returning_player().open(folder.path());
        open_options(&mut h, KLONDIKE_ONE_LABEL);
        choose(&mut h, "Type a seed");
        let submit = |h: &mut Harness| {
            if by_click {
                h.click_on("Continue ]");
            } else {
                h.press(KeyCode::Enter);
            }
        };
        for (typed, error) in [
            ("", "Type a seed first."),
            (
                "abc",
                "A seed is a whole number: use the digits 0 to 9 only.",
            ),
            (
                "99999999999999999999999",
                "This seed is too large. The largest seed is 18446744073709551615.",
            ),
        ] {
            if by_click {
                h.click_on("Back ]");
                assert_options(&mut h, KLONDIKE_ONE_LABEL);
                h.click_on("Type a seed");
            } else {
                h.press(KeyCode::Esc);
                choose(&mut h, "Type a seed");
            }
            for c in typed.chars() {
                h.type_char(c);
            }
            submit(&mut h);
            let text = h.text();
            for part in [typed, error] {
                assert!(text.contains(part), "{part}: {text}");
            }
            assert_nothing_started(&h);
        }
        h.press(KeyCode::Esc);
        choose(&mut h, "Type a seed");
        h.type_char('5');
        submit(&mut h);
        assert_eq!(dealt(&h), (KLONDIKE, 5, GameOptions::DEFAULT, true));
    }
}

#[test]
fn j_sed_02_the_field_takes_the_letters_that_are_shortcuts_elsewhere() {
    let folder = tempfile::tempdir().expect("a folder for the database");
    let mut h = Setup::returning_player().open(folder.path());
    open_options(&mut h, KLONDIKE_ONE_LABEL);
    choose(&mut h, "Type a seed");
    for c in ['?', 'i', 'q'] {
        h.type_char(c);
    }
    assert!(h.text().contains("[ ?iq"), "{}", h.text());
    assert_nothing_started(&h);

    h.press(KeyCode::Tab);
    h.type_char('?');
    assert!(matches!(h.modal(), Some(Modal::Help(_))));
}

#[test]
fn j_sed_03_without_a_played_game_both_replays_refuse() {
    let folder = tempfile::tempdir().expect("a folder for the database");
    play_once(
        folder.path(),
        Variant::Spider(SuitCount::One),
        13,
        answered(),
    );
    let mut h = Setup::returning_player().open(folder.path());
    let started = h.app.board().session().is_some();
    open_options(&mut h, KLONDIKE_ONE_LABEL);
    for by_click in [false, true] {
        for choice in ["Played seeds", "Random replay"] {
            assert!(!h.text().contains(NONE_PLAYED));
            if by_click {
                h.click_on(choice);
            } else {
                choose(&mut h, choice);
            }
            assert!(h.text().contains(NONE_PLAYED), "{}", h.text());
            assert_options(&mut h, KLONDIKE_ONE_LABEL);
            assert_eq!(h.screen(), Screen::MainMenu);
            assert_eq!(h.app.board().session().is_some(), started);
            h.press(KeyCode::Up);
        }
    }
}

/// Deals `seed` of `variant` in a run of its own under `settings` and leaves the game unfinished.
fn play_once(folder: &Path, variant: Variant, seed: u64, settings: Settings) {
    let h = Setup {
        start_game: Some(variant),
        start_seed: Some(seed),
        ..Setup::with_settings(settings)
    }
    .open(folder);
    assert_eq!(h.app.board().session().map(|s| s.record().seed), Some(seed));
}

/// Two Klondike games, the older one played last, and a Spider game that ends the second of them.
fn played_folder() -> tempfile::TempDir {
    let folder = tempfile::tempdir().expect("a folder for the history");
    let strict = Settings {
        game_options: strict_passes(),
        undo_allowed: false,
        ..answered()
    };
    play_once(folder.path(), KLONDIKE, 11, strict);
    play_once(folder.path(), KLONDIKE, 12, answered());
    play_once(
        folder.path(),
        Variant::Spider(SuitCount::One),
        13,
        answered(),
    );
    let h = Setup::returning_player().open(folder.path());
    let db_file = h.db_file().to_path_buf();
    drop(h);
    let conn = rusqlite::Connection::open(db_file).expect("the history opens");
    for (seed, started_at) in [(11, "2026-01-01 23:45"), (12, "2026-01-01 08:05")] {
        let changed = conn
            .execute(
                "UPDATE games SET started_at = strftime('%s', ?2) * 1000 WHERE seed = ?1",
                rusqlite::params![seed, started_at],
            )
            .expect("the start is moved");
        assert_eq!(changed, 1);
    }
    folder
}

fn strict_passes() -> GameOptions {
    GameOptions {
        klondike_passes: StockPasses::Three,
        ..GameOptions::DEFAULT
    }
}

fn open_history(folder: &Path) -> Harness {
    let mut h = Setup {
        zone: Zone::Local { minutes: 120 },
        ..Setup::returning_player()
    }
    .open(folder);
    open_options(&mut h, KLONDIKE_ONE_LABEL);
    h
}

#[test]
fn j_sed_04_a_played_seed_is_replayed_with_its_options_and_undo_mode() {
    let strict = (KLONDIKE, 11, strict_passes(), false);
    let standard = (KLONDIKE, 12, GameOptions::DEFAULT, true);
    for by_click in [false, true] {
        for (down, seed, expected) in [(0, "seed 11", strict), (1, "seed 12", standard)] {
            let folder = played_folder();
            let mut h = open_history(folder.path());
            choose(&mut h, "Played seeds");
            let rows: Vec<String> = h
                .lines()
                .iter()
                .filter(|line| line.contains("· seed "))
                .map(|line| line.replace('►', " ").trim().to_owned())
                .collect();
            assert_eq!(
                rows,
                [
                    "2026-01-02 01:45 · Abandoned · seed 11",
                    "2026-01-01 10:05 · Abandoned · seed 12",
                ]
            );
            if by_click {
                h.click_on(seed);
            } else {
                for _ in 0..down {
                    h.press(KeyCode::Down);
                }
                h.press(KeyCode::Enter);
            }
            assert_eq!(dealt(&h), expected);
        }
    }
}

#[test]
fn j_sed_04_the_random_replay_deals_a_played_game_of_the_variant() {
    for by_click in [false, true] {
        let folder = played_folder();
        let mut h = open_history(folder.path());
        if by_click {
            h.click_on("Random replay");
        } else {
            choose(&mut h, "Random replay");
        }
        let game = dealt(&h);
        let played = [
            (KLONDIKE, 11, strict_passes(), false),
            (KLONDIKE, 12, GameOptions::DEFAULT, true),
        ];
        assert!(played.contains(&game), "{game:?}");
    }
}

#[test]
fn j_sed_05_the_levels_list_fifteen_deals_from_very_easy_to_very_hard() {
    let names = ["Very easy", "Easy", "Medium", "Hard", "Very hard"];
    let expected: Vec<(String, u64)> = Difficulty::ALL
        .into_iter()
        .zip(names)
        .flat_map(|(level, name)| {
            curated::seeds(KLONDIKE, level)
                .iter()
                .map(move |seed| (format!("{name}: {seed}"), *seed))
        })
        .collect();
    assert_eq!(expected.len(), 15);
    let picks = [(0, false), (7, false), (14, true)];
    for (index, by_click) in picks {
        let folder = tempfile::tempdir().expect("a folder for the database");
        let mut h = Setup::returning_player().open(folder.path());
        open_options(&mut h, KLONDIKE_ONE_LABEL);
        if by_click {
            h.click_on("Difficulty levels");
        } else {
            choose(&mut h, "Difficulty levels");
        }
        let rows: Vec<String> = h
            .lines()
            .iter()
            .map(|line| line.replace('►', " ").trim().to_owned())
            .filter(|line| {
                names
                    .iter()
                    .any(|name| line.starts_with(&format!("{name}: ")))
            })
            .collect();
        let labels: Vec<&String> = expected.iter().map(|(label, _)| label).collect();
        assert_eq!(rows.iter().collect::<Vec<_>>(), labels);

        let (label, seed) = &expected[index];
        if by_click {
            h.click_on(label);
        } else {
            for _ in 0..index {
                h.press(KeyCode::Down);
            }
            h.press(KeyCode::Enter);
        }
        assert_eq!(dealt(&h), (KLONDIKE, *seed, GameOptions::DEFAULT, true));
    }
}

#[test]
fn j_sed_05_a_game_without_curated_deals_says_so() {
    let folder = tempfile::tempdir().expect("a folder for the database");
    let mut h = Setup::returning_player().open(folder.path());
    open_options(&mut h, "La Belle Lucie");
    choose(&mut h, "Difficulty levels");
    let text = h.text();
    assert!(
        text.contains("No curated deals for this game yet."),
        "{text}"
    );
    h.press(KeyCode::Enter);
    assert_nothing_started(&h);
}

#[test]
fn j_sed_06_the_levels_are_refused_under_changed_rules() {
    let folder = tempfile::tempdir().expect("a folder for the database");
    let settings = Settings {
        game_options: strict_passes(),
        ..answered()
    };
    let mut h = Setup::with_settings(settings).open(folder.path());
    open_options(&mut h, KLONDIKE_ONE_LABEL);
    let by_keys: fn(&mut Harness) = |h| choose(h, "Difficulty levels");
    let by_click: fn(&mut Harness) = |h| h.click_on("Difficulty levels");
    for open in [by_keys, by_click] {
        open(&mut h);
        let text = h.text();
        assert!(
            text.contains("The levels are rated for the standard rules."),
            "{text}"
        );
        assert_options(&mut h, KLONDIKE_ONE_LABEL);
        assert_nothing_started(&h);
    }
}

#[test]
fn j_sed_07_back_leaves_one_level_at_a_time() {
    let folder = played_folder();
    for (choice, page) in [
        ("Type a seed", "Type a seed: a whole number"),
        ("Played seeds", "Games you have played in this game"),
        ("Difficulty levels", "Three curated deals for each level"),
    ] {
        for by_click in [false, true] {
            let mut h = open_history(folder.path());
            choose(&mut h, choice);
            assert!(h.text().contains(page), "{}", h.text());
            let back = |h: &mut Harness, button: &str| {
                if by_click {
                    h.click_on(button);
                } else {
                    h.press(KeyCode::Esc);
                }
            };
            let button = if choice == "Type a seed" {
                "Back ]"
            } else {
                "Esc Back"
            };
            back(&mut h, button);
            assert_options(&mut h, KLONDIKE_ONE_LABEL);
            back(&mut h, "Esc Back");
            assert!(h.text().contains(GAMES_TITLE), "{}", h.text());
            back(&mut h, "Esc Back");
            assert_eq!(focused(&mut h).as_deref(), Some("New game from seed"));
            assert_eq!((h.screen(), h.modal()), (Screen::MainMenu, None));
        }
    }
}
