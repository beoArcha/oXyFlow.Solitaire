//! The Gameplay tab of Settings, the clearing of the history, the theme file of the player and a
//! language given on the command line, by keys and by mouse.

use std::fs;
use std::path::Path;

use oxysol::storage::SqliteStorage;
use oxysol::theme::load_user_theme_from;
use oxysol_core::{DrawCount, GameOptions, Session, Variant};
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::i18n::Locale;
use oxysol_tui::theme::ThemeId;
use oxysol_tui::{ExportFormat, ExportView, Outcome, Screen, Settings, Storage};
use tempfile::TempDir;

use crate::support::board::{assert_hidden, assert_shown, folder, returning};
use crate::support::harness::{Harness, STANDARD_SIZE, Setup};
use crate::support::play::Hand;
use crate::support::settings::{
    click_row, focus_row, focused_row, ink, labels, muted, open_settings, rows, value,
};

type Input = fn(&mut Harness);

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);

const GAMEPLAY_ROWS: [&str; 11] = [
    "Auto-finish",
    "Quick move",
    "Waste card (e)",
    "Wrong drop",
    "While carrying",
    "Hints may use",
    "Stock cards remembered",
    "Best move",
    "Message when no move is left",
    "Guide",
    "Possible moves",
];

const OPTION_ROWS: [&str; 12] = [
    "Stock passes",
    "Empty column takes",
    "Dealing a row",
    "Free cells",
    "King and Ace",
    "After a King",
    "King and Ace",
    "Stock draw",
    "Column moves",
    "Extra move (merci)",
    "Gaps in grid",
    "Reserve cards",
];

const SYSTEM_ROWS: [&str; 5] = [
    "Contents",
    "File format",
    "Process priority",
    "Reset all settings",
    "Clear history and statistics",
];

const RESET_ALL: &str = "Reset all settings";
const CLEAR_HISTORY: &str = "Clear history and statistics";

/// An achievement and the time it was earned, as an earlier run left them.
const ACHIEVEMENT: &str = "first_win";

fn gameplay(folder: &TempDir) -> Harness {
    let mut h = returning(|_| {}).open(folder.path());
    open_settings(&mut h, "Gameplay");
    h
}

fn storage(h: &Harness) -> SqliteStorage {
    SqliteStorage::open_file(h.db_file()).expect("the harness database opens a second time")
}

#[test]
fn j_set_12_the_list_holds_every_row_without_scrolling_at_standard_size() {
    let folder = folder();
    let mut h = Setup {
        size: STANDARD_SIZE,
        ..returning(|_| {})
    }
    .open(folder.path());
    for (tab, expected) in [
        ("Gameplay", &GAMEPLAY_ROWS[..]),
        ("System", &SYSTEM_ROWS[..]),
    ] {
        open_settings(&mut h, tab);
        assert_eq!(labels(&mut h), expected, "{tab}");
        assert_hidden(&mut h, "(row ");
        h.resize(100, 30);
        assert_eq!(labels(&mut h), expected, "{tab} at 100x30");
        assert_hidden(&mut h, "(row ");
        for label in expected {
            assert_eq!(focused_row(&mut h).as_deref(), Some(*label), "{tab}");
            h.press(KeyCode::Down);
        }
        assert_eq!(focused_row(&mut h).as_deref(), Some(expected[0]), "{tab}");
        h.press(KeyCode::Esc);
    }
}

#[test]
fn j_set_12_the_rules_tab_reaches_every_row_at_standard_size_and_fits_at_120_by_40() {
    let mut rules = vec!["Winnable deals only"];
    rules.extend(OPTION_ROWS);
    let folder = folder();
    let mut h = Setup {
        size: STANDARD_SIZE,
        ..returning(|_| {})
    }
    .open(folder.path());
    open_settings(&mut h, "Rules");
    h.resize(120, 40);
    assert_eq!(labels(&mut h), rules, "Rules at 120x40");
    assert_hidden(&mut h, "(row ");
    h.resize(100, 30);
    for label in &rules {
        assert_eq!(focused_row(&mut h).as_deref(), Some(*label), "Rules");
        h.press(KeyCode::Down);
    }
    assert_eq!(focused_row(&mut h).as_deref(), Some(rules[0]), "Rules");
    h.press(KeyCode::Esc);
}

#[test]
fn j_set_12_a_switch_blocks_the_row_that_depends_on_it() {
    let folder = folder();
    let mut h = gameplay(&folder);
    for (switch, off, row) in [
        ("Quick move", "Off", "Waste card (e)"),
        (
            "Hints may use",
            "Hidden cards too",
            "Stock cards remembered",
        ),
        ("Hints may use", "Only the rules", "Stock cards remembered"),
    ] {
        let start = value(&mut h, row);
        focus_row(&mut h, switch);
        h.press_until(KeyCode::Right, |h| !value(h, row).starts_with('('));
        assert_ne!(ink(&mut h, row), muted());
        h.press_until(KeyCode::Right, |h| value(h, switch) == off);
        let blocked = format!("({})", start.trim_matches(['(', ')']));
        assert_eq!(value(&mut h, row), blocked);
        assert_eq!(ink(&mut h, row), muted());
        h.press(KeyCode::Down);
        assert_ne!(focused_row(&mut h).as_deref(), Some(row));
        click_row(&mut h, row);
        assert_eq!(focused_row(&mut h).as_deref(), Some(switch));
        assert_eq!(
            (value(&mut h, switch), value(&mut h, row)),
            (off.to_owned(), blocked)
        );
    }
}

#[test]
fn j_set_12_every_game_option_goes_round_all_its_values() {
    let folder = folder();
    let mut h = returning(|_| {}).open(folder.path());
    open_settings(&mut h, "Rules");
    for label in OPTION_ROWS {
        h.press(KeyCode::Down);
        assert_eq!(focused_row(&mut h).as_deref(), Some(label));
        let start = focused_value(&mut h);
        h.press(KeyCode::Right);
        assert_ne!(focused_value(&mut h), start);
        assert_ne!(h.saved_settings().game_options, GameOptions::DEFAULT);
        h.press_until(KeyCode::Right, |h| focused_value(h) == start);
        assert_eq!(h.saved_settings().game_options, GameOptions::DEFAULT);
    }
}

#[test]
fn j_set_12_the_game_options_stay_for_the_next_run() {
    let folder = folder();
    let mut h = returning(|_| {}).open(folder.path());
    open_settings(&mut h, "Rules");
    let chosen = OPTION_ROWS.map(|label| {
        h.press(KeyCode::Down);
        assert_eq!(focused_row(&mut h).as_deref(), Some(label));
        let start = focused_value(&mut h);
        click_focused_next(&mut h);
        let chosen = focused_value(&mut h);
        assert_ne!(chosen, start, "{label}");
        chosen
    });
    drop(h);
    let mut h = Setup::default().open(folder.path());
    open_settings(&mut h, "Rules");
    assert_eq!(
        OPTION_ROWS.map(|label| {
            h.press(KeyCode::Down);
            assert_eq!(focused_row(&mut h).as_deref(), Some(label));
            focused_value(&mut h)
        }),
        chosen
    );
}

fn focused_value(h: &mut Harness) -> String {
    rows(h)
        .into_iter()
        .find(|row| row.focused)
        .expect("a row has focus")
        .value
}

fn click_focused_next(h: &mut Harness) {
    let (row, line) = h
        .lines()
        .into_iter()
        .enumerate()
        .find(|(_, line)| line.contains("► ") && line.contains(" .."))
        .expect("focused row is drawn");
    let col = line[..line.rfind('►').expect("right arrow")]
        .chars()
        .count();
    h.click(
        u16::try_from(col).expect("row fits u16"),
        u16::try_from(row).expect("screen fits u16"),
    );
}

#[test]
fn j_set_12_winnable_deals_only_is_the_switch_of_the_game_menu() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = returning(|_| {}).open(folder.path());
        open_settings(&mut h, "Rules");
        hand.step(&mut h, "Winnable deals only", true);
        assert!(h.saved_settings().winnable_only);
        h.press(KeyCode::Esc);
        h.click_on("New game");
        assert_eq!(h.screen(), Screen::GameSelect);
        assert_shown(&mut h, "w: Winnable deals only  ● On");
    }
}

#[test]
fn j_set_12_the_export_choices_are_saved() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = returning(|_| {}).open(folder.path());
        open_settings(&mut h, "System");
        hand.step(&mut h, "Contents", true);
        hand.step(&mut h, "File format", true);
        assert_eq!(value(&mut h, "Contents"), "The whole game");
        assert_eq!(value(&mut h, "File format"), "TOML");
        let saved = h.saved_settings();
        assert_eq!(saved.export_view, ExportView::Full);
        assert_eq!(saved.export_format, ExportFormat::Toml);
    }
}

/// A run with a won game in the history, an achievement and a game to resume.
fn with_history(folder: &TempDir) -> Harness {
    let h = Setup {
        saved_game: Some(Session::new(KLONDIKE, 5)),
        ..returning(|_| {})
    }
    .open(folder.path());
    let mut storage = storage(&h);
    let won = storage
        .start_game(Variant::Golf, 51, GameOptions::DEFAULT, true)
        .expect("the game enters the history");
    storage
        .finish_game(won, Outcome::Won, 60_000, 46)
        .expect("the win is written");
    storage
        .record_achievement(ACHIEVEMENT, 0)
        .expect("the achievement is written");
    h
}

#[test]
fn j_set_13_reset_all_keeps_language_low_vision_and_data() {
    let answers: [(Input, bool); 5] = [
        (|h| h.press(KeyCode::Enter), false),
        (|h| h.press(KeyCode::Esc), false),
        (|h| h.click_on("► No ◄"), false),
        (
            |h| {
                h.press(KeyCode::Left);
                h.press(KeyCode::Enter);
            },
            true,
        ),
        (|h| h.click_on("[ Yes ]"), true),
    ];
    for (index, (answer, resets)) in answers.into_iter().enumerate() {
        let folder = folder();
        let h = with_history(&folder);
        let mut custom = Settings::default().with_low_vision(true, false);
        custom.locale = Locale::EnUs;
        custom.theme = ThemeId::HighContrast;
        custom.audio.master = 25;
        custom.auto_finish = false;
        custom.export_format = ExportFormat::Toml;
        storage(&h)
            .save_settings(&custom)
            .expect("the custom settings are saved");
        drop(h);
        let mut h = Setup::default().open(folder.path());

        let counters = storage(&h).counters().expect("the counters are read");
        open_settings(&mut h, "System");
        focus_row(&mut h, RESET_ALL);
        if index % 2 == 0 {
            h.press(KeyCode::Enter);
        } else {
            h.click_on("Reset...");
        }
        assert_shown(&mut h, "Reset all settings to their defaults?");
        assert_shown(&mut h, "Language, low vision");
        assert_shown(&mut h, "► No ◄");
        answer(&mut h);
        assert!(h.modal().is_none());

        let saved = h.saved_settings();
        if resets {
            assert_eq!(saved.audio.master, Settings::default().audio.master);
            assert!(saved.auto_finish);
            assert_eq!(saved.export_format, ExportFormat::Json);
        } else {
            assert_eq!(saved.audio.master, 25);
            assert!(!saved.auto_finish);
            assert_eq!(saved.export_format, ExportFormat::Toml);
        }
        assert_eq!(saved.locale, Locale::EnUs);
        assert!(saved.low_vision);
        assert_eq!(saved.theme, ThemeId::HighContrast);
        let left = storage(&h);
        assert_eq!(left.history().expect("history").len(), 2);
        assert!(left.load_game().is_ok_and(|game| game.is_some()));
        assert_eq!(left.earned_achievements().expect("achievements").len(), 1);
        assert_eq!(left.counters().expect("counters"), counters);
    }
}

#[test]
fn j_set_13_a_yes_clears_the_history_and_keeps_the_saved_game() {
    let answers: [(Input, bool); 5] = [
        (|h| h.press(KeyCode::Enter), false),
        (|h| h.press(KeyCode::Esc), false),
        (|h| h.click_on("► No ◄"), false),
        (
            |h| {
                h.press(KeyCode::Left);
                h.press(KeyCode::Enter);
            },
            true,
        ),
        (|h| h.click_on("[ Yes ]"), true),
    ];
    for (index, (answer, clears)) in answers.into_iter().enumerate() {
        let folder = folder();
        let mut h = with_history(&folder);
        let counters = storage(&h).counters().expect("the counters are read");
        open_settings(&mut h, "System");
        focus_row(&mut h, CLEAR_HISTORY);
        if index % 2 == 0 {
            h.press(KeyCode::Enter);
        } else {
            h.click_on("Clear...");
        }
        assert_shown(&mut h, "Clear all game history, statistics");
        assert_shown(&mut h, "► No ◄");
        answer(&mut h);
        assert!(h.modal().is_none());

        let left = storage(&h);
        let history = left.history().expect("the history is read");
        assert_eq!(history.len(), if clears { 0 } else { 2 });
        assert!(left.load_game().is_ok_and(|game| game.is_some()));
        assert!(
            left.earned_achievements()
                .is_ok_and(|earned| earned.len() == 1)
        );
        assert!(left.counters().is_ok_and(|kept| kept == counters));

        h.press(KeyCode::Esc);
        h.click_on("Statistics");
        let empty = "No games played yet.";
        if clears {
            assert_shown(&mut h, empty);
        } else {
            assert_hidden(&mut h, empty);
        }
        h.press(KeyCode::Esc);
        h.click_on("Resume");
        assert_eq!(h.screen(), Screen::Board);
    }
}

/// A run whose `theme.toml` holds `text`, if any, by a player who chose `theme` before.
fn with_theme_file(folder: &Path, text: Option<&str>, theme: ThemeId) -> Harness {
    let file = folder.join("theme.toml");
    if let Some(text) = text {
        fs::write(&file, text).expect("the theme file is written");
    }
    Setup {
        user_theme: load_user_theme_from(&file),
        ..returning(|settings| settings.theme = theme)
    }
    .open(folder)
}

/// A theme file that passes every check.
fn theme_file() -> String {
    let nord = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/themes/nord.toml");
    fs::read_to_string(nord).expect("the built-in theme is read")
}

#[test]
fn j_set_14_a_good_theme_file_is_the_last_theme() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = with_theme_file(folder.path(), Some(&theme_file()), ThemeId::ChocolateBox);
        assert!(h.modal().is_none());
        open_settings(&mut h, "Display");
        hand.step(&mut h, "Theme", true);
        assert_eq!(value(&mut h, "Theme"), "Custom");
        hand.step(&mut h, "Theme", true);
        assert_eq!(value(&mut h, "Theme"), "Dark");
    }
}

#[test]
fn j_set_14_a_bad_theme_file_alerts_at_the_start_and_is_not_offered() {
    let unreadable = "text = 7";
    let dim = theme_file().replace(
        "text = { rgb = [236, 239, 244]",
        "text = { rgb = [60, 66, 80]",
    );
    for (text, alert) in [
        (Some(unreadable), "could not be read"),
        (Some(dim.as_str()), "failed the contrast check"),
        (None, "was not found"),
    ] {
        for hand in Hand::BOTH {
            let folder = folder();
            let theme = match text {
                Some(_) => ThemeId::ChocolateBox,
                None => ThemeId::Custom,
            };
            let mut h = with_theme_file(folder.path(), text, theme);
            assert!(h.modal().is_some(), "{alert}");
            assert_shown(&mut h, alert);
            match hand {
                Hand::Keys => h.press(KeyCode::Enter),
                Hand::Mouse => h.click_on("► OK ◄"),
            }
            assert!(h.modal().is_none());
            open_settings(&mut h, "Display");
            let forward = text.is_some();
            let (shown, next) = if forward {
                ("Chocolate Box", "Dark")
            } else {
                ("Dark", "Chocolate Box")
            };
            assert_eq!(value(&mut h, "Theme"), shown);
            hand.step(&mut h, "Theme", forward);
            assert_eq!(value(&mut h, "Theme"), next);
        }
    }
}

/// A run started with `--lang de-DE` by a player whose language is Polish, on the settings screen.
fn german_run(folder: &TempDir) -> Harness {
    let mut h = Setup {
        start_locale: Some(Locale::DeDe),
        ..returning(|settings| settings.locale = Locale::PlPl)
    }
    .open(folder.path());
    h.click_on("Einstellungen");
    assert_eq!(h.screen(), Screen::Settings);
    h
}

#[test]
fn j_set_15_another_setting_keeps_the_stored_language() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = german_run(&folder);
        let auto_finish = labels(&mut h).remove(5);
        hand.step(&mut h, &auto_finish, true);
        let saved = h.saved_settings();
        assert_eq!((saved.locale, saved.auto_finish), (Locale::PlPl, false));
        assert_eq!(h.app.settings().locale, Locale::DeDe);
        drop(h);
        let mut h = Setup::default().open(folder.path());
        assert_shown(&mut h, "Ustawienia");
    }
}

#[test]
fn j_set_15_a_language_chosen_in_the_settings_is_saved() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = german_run(&folder);
        let language = labels(&mut h).pop().expect("the tab has rows");
        hand.step(&mut h, &language, true);
        assert_eq!(h.app.settings().locale, h.saved_settings().locale);
        assert_ne!(h.saved_settings().locale, Locale::PlPl);
        assert_ne!(h.saved_settings().locale, Locale::DeDe);
    }
}
