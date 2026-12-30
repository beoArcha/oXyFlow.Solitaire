//! Command-line games and languages: the child-process checks of the help and the errors, and
//! the in-process start of the real application with the real SQLite storage.

use std::path::Path;

use oxysol::storage::SqliteStorage;
use oxysol_core::{DrawCount, Variant};
use oxysol_tui::caps::{ColorDepth, TerminalCaps};
use oxysol_tui::i18n::{self, Locale};
use oxysol_tui::settings::Settings;
use oxysol_tui::{Screen, Storage};
use ratatui::style::Color;

use crate::support::harness::{Harness, Setup};
use crate::support::program::Home;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);

/// The application started with `--game`, `--seed` and, when `locale` is given, `--lang`.
fn starting_at(folder: &Path, game: Variant, seed: u64, locale: Option<Locale>) -> Harness {
    Setup {
        start_game: Some(game),
        start_seed: Some(seed),
        start_locale: locale,
        durable_storage: true,
        ..Setup::default()
    }
    .open(folder)
}

fn canonical_games() -> String {
    Variant::ALL
        .iter()
        .map(|variant| variant.spec().name)
        .collect::<Vec<_>>()
        .join(", ")
}

fn offered_languages() -> String {
    Locale::offered()
        .iter()
        .map(|locale| locale.id())
        .collect::<Vec<_>>()
        .join(", ")
}

#[test]
fn j_per_03_lang_chooses_the_language_of_the_help_and_the_version() {
    for args in [["--lang", "pl", "--help"], ["--help", "--lang", "pl-PL"]] {
        let home = Home::new();
        let run = home.run(&args);
        assert!(run.succeeded(), "{args:?}: {:?}", run.stderr());
        let stdout = run.stdout();
        assert!(stdout.contains("Użycie: oxysol [opcje]"), "{stdout}");
        assert!(stdout.contains("Kody wyjścia:"), "{stdout}");
        assert!(stdout.contains("--game <id>"), "{stdout}");
        assert!(stdout.contains("--lang <tag>"), "{stdout}");
    }
    let home = Home::new();
    let run = home.run(&["--lang", "pl", "--version"]);
    assert!(run.succeeded(), "{:?}", run.stderr());
    assert!(run.stdout().contains("Licencja"), "{:?}", run.stdout());
}

#[test]
fn j_per_03_lang_chooses_the_language_of_an_error_anywhere_on_the_line() {
    for args in [
        ["--lang", "pl", "--no-such-flag"],
        ["--no-such-flag", "--lang", "pl"],
    ] {
        let home = Home::new();
        let run = home.run(&args);
        assert_eq!(run.code(), Some(2), "{args:?}: {:?}", run.stderr());
        let stderr = run.stderr();
        assert!(
            stderr.contains("nieznany argument: --no-such-flag"),
            "{stderr}"
        );
        assert!(stderr.contains("Spróbuj `oxysol --help`"), "{stderr}");
    }
    let home = Home::new();
    let run = home.run(&["--lang", "pl", "--game", "no_such_game"]);
    assert_eq!(run.code(), Some(2));
    let stderr = run.stderr();
    assert!(
        stderr.contains("nieznana gra `no_such_game`; wybierz jedną z:"),
        "{stderr}"
    );
    assert!(stderr.lines().any(|line| line == canonical_games()));
}

#[test]
fn j_per_03_an_unknown_game_is_a_usage_error_that_lists_the_canonical_ids() {
    let home = Home::new();
    let run = home.run(&["--lang", "en-US", "--game", "no_such_game"]);
    assert_eq!(run.code(), Some(2), "{:?}", run.stderr());
    let stderr = run.stderr();
    assert!(
        stderr.contains("unknown game `no_such_game`; choose one of:"),
        "{stderr}"
    );
    assert!(
        stderr.lines().any(|line| line == canonical_games()),
        "{stderr}"
    );
    assert!(stderr.contains("--help"), "{stderr}");
}

#[test]
fn j_per_03_an_unknown_or_incomplete_language_lists_the_offered_ids_and_exits_with_two() {
    for bad in ["xx", "zh-TW", "ko-KR"] {
        let home = Home::new();
        let run = home.run(&["--lang", "en-US", "--lang", bad]);
        assert_eq!(run.code(), Some(2), "{bad}: {:?}", run.stderr());
        let stderr = run.stderr();
        assert!(
            stderr.contains(&format!("unknown language `{bad}`; choose one of:")),
            "{stderr}"
        );
        assert!(
            stderr.lines().any(|line| line == offered_languages()),
            "{stderr}"
        );
    }
}

#[test]
fn j_per_03_a_missing_value_for_game_or_lang_exits_with_two() {
    for flag in ["--game", "--lang"] {
        let home = Home::new();
        let run = home.run(&["--lang", "en-US", flag]);
        assert_eq!(run.code(), Some(2), "{flag}: {:?}", run.stderr());
        assert!(
            run.stderr()
                .contains(&format!("missing value for flag `{flag}`")),
            "{:?}",
            run.stderr()
        );
    }
}

#[test]
fn j_per_03_a_valid_game_with_version_exits_without_starting_the_game() {
    let home = Home::new();
    let run = home.run(&["--game", "klondike", "--seed", "5", "--version"]);
    assert!(run.succeeded(), "{:?}", run.stderr());
    assert!(
        run.stdout()
            .contains(&format!("oXySol {}", env!("OXYSOL_VERSION"))),
        "{:?}",
        run.stdout()
    );
}

#[test]
fn j_per_03_the_command_line_game_starts_on_the_board_with_its_seed_and_language() {
    i18n::set_locale(Locale::EnUs);
    let folder = tempfile::tempdir().expect("a folder for the started game");
    let mut h = starting_at(folder.path(), KLONDIKE, 5, Some(Locale::PlPl));
    assert_eq!(h.screen(), Screen::Board);
    let text = h.text();
    assert!(text.contains("ziarno 5"), "{text}");
    assert!(text.contains("Ruchy: 0"), "{text}");
    assert_eq!(h.app.settings().locale, Locale::PlPl);
    assert_eq!(i18n::locale(), Locale::PlPl);
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn j_per_03_a_saved_game_is_given_up_by_the_command_line_game_and_another_settings_save_keeps_the_saved_language()
 {
    i18n::set_locale(Locale::EnUs);
    let folder = tempfile::tempdir().expect("a folder for the saved game");
    let db_file = folder.path().join("oxysol.db");
    {
        let first = starting_at(folder.path(), KLONDIKE, 9, None);
        assert_eq!(first.screen(), Screen::Board);
    }
    let mut storage = SqliteStorage::open_file(&db_file).expect("the database opens");
    assert!(
        storage
            .save_settings(&Settings {
                locale: Locale::PlPl,
                ..Settings::default()
            })
            .is_ok()
    );
    drop(storage);

    let mut second = starting_at(folder.path(), Variant::Golf, 5, Some(Locale::DeDe));
    assert_eq!(second.screen(), Screen::Board);
    second.press(oxysol_tui::crossterm::event::KeyCode::Char('o'));
    second.press(oxysol_tui::crossterm::event::KeyCode::Right);
    second.press(oxysol_tui::crossterm::event::KeyCode::Esc);

    let storage = SqliteStorage::open_file(&db_file).expect("the database opens again");
    let history = storage.history().expect("the history reads back");
    assert_eq!(history.len(), 2, "{history:?}");
    assert_eq!(history[0].variant, KLONDIKE);
    assert_eq!(history[0].outcome, Some(oxysol_tui::Outcome::Abandoned));
    assert_eq!(history[1].variant, Variant::Golf);
    assert_eq!(history[1].seed, 5);
    let saved = storage.load_settings().expect("the settings read back");
    assert!(
        saved
            .as_ref()
            .is_some_and(|settings| settings.locale == Locale::PlPl),
        "{saved:?}"
    );
    assert_eq!(i18n::locale(), Locale::DeDe);
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn j_per_03_ascii_and_16_colors_draw_the_board_with_nothing_else() {
    let args = ["--ascii", "--colors", "16", "--version"];
    assert!(Home::new().run(&args).succeeded());

    let folder = tempfile::tempdir().expect("a folder for the plain terminal");
    let mut h = Setup {
        caps: TerminalCaps {
            color: ColorDepth::Ansi16,
            unicode: false,
            remote: false,
        },
        start_game: Some(KLONDIKE),
        start_seed: Some(5),
        durable_storage: true,
        ..Setup::default()
    }
    .open(folder.path());
    assert_eq!(h.screen(), Screen::Board);
    let text = h.text();
    assert!(text.is_ascii(), "{text}");
    for cell in h.buffer().content() {
        for color in [cell.fg, cell.bg] {
            assert!(
                !matches!(color, Color::Rgb(..) | Color::Indexed(_)),
                "{color:?}"
            );
        }
    }
}
