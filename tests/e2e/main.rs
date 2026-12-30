//! End-to-end tests: the built binary as a child process with `OXYSOL_HOME` in a temporary folder,
//! which never starts the terminal interface, and the journeys of `docs/tech/ui-test-plan.md` on
//! the in-process harness. The name of a journey test starts with the ID of its journey.
#![allow(
    clippy::expect_used,
    reason = "a helper that cannot prepare its fixture fails the test that asked for it; clippy.toml \
              allows `expect` only inside a `#[test]` function"
)]

use std::path::Path;

use oxysol::logging::{LEVEL_VARIABLE, RELAUNCH_VARIABLE};
use oxysol::panic_hook::TEST_PANIC_VARIABLE;
use oxysol::paths::{HOME_VARIABLE, LOG_FILE, PORTABLE_DATA_DIR, PORTABLE_MARKER, PREV_LOG_FILE};

use crate::support::program::{Home, built_binary, help, run_beside, run_with_home, version};

mod achievements;
mod belle_lucie;
mod board_margins;
mod board_moves;
mod board_panels;
mod board_solver;
mod board_undo_hints;
mod board_windows;
mod canfield;
mod cli;
mod deals;
mod endings;
mod failures;
mod freecell;
mod game_menu;
mod global_keys;
mod golf;
mod help;
mod help_dock;
mod klondike;
mod main_menu;
mod notices;
mod persistence;
mod player;
mod player_silence;
mod pyramid;
mod scenarios;
mod scorpion;
mod seed_flow;
mod settings;
mod settings_gameplay;
mod settings_sound;
mod size_notice;
mod spider;
mod stats;
mod support;
mod tripeaks;
mod winnable_search;
mod yukon;

#[test]
fn j_per_03_version_prints_the_version_the_copyright_and_the_licence() {
    let run = version();
    assert!(run.succeeded(), "{:?}", run.code());
    let stdout = run.stdout();
    assert!(
        stdout.contains(&format!("oXySol {}", env!("OXYSOL_VERSION"))),
        "stdout was {stdout:?}"
    );
    assert!(
        stdout.contains(&format!("oXySol {}.", major_minor(&metadata_version()))),
        "stdout was {stdout:?}"
    );
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 2, "stdout was {stdout:?}");
    assert!(lines[1].contains(env!("CARGO_PKG_AUTHORS")), "{stdout:?}");
    assert!(lines[1].contains(env!("CARGO_PKG_LICENSE")), "{stdout:?}");
}

fn major_minor(version: &str) -> String {
    version.splitn(3, '.').take(2).collect::<Vec<_>>().join(".")
}

fn metadata_version() -> String {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("metadata.toml");
    let text = std::fs::read_to_string(manifest).unwrap_or_default();
    let table = toml::from_str::<toml::Table>(&text).unwrap_or_default();
    table
        .get("project")
        .and_then(|project| project.get("version"))
        .and_then(toml::Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

#[test]
fn j_per_03_help_prints_the_options_and_exits_zero() {
    let run = help();
    assert!(run.succeeded(), "{:?}", run.code());
    let stdout = run.stdout();
    for option in [
        "-V, --version",
        "-h, --help",
        "--ascii",
        "--colors",
        "--no-fullscreen",
        "-f, -fs, --fullscreen",
        "--seed",
        "--priority",
        "-n, --new-window",
        "--game <id>",
        "--lang <tag>",
        "Exit codes:",
        "  0  success",
        "  1  the game stopped because of an error",
        "  2  wrong arguments or no console window could be opened",
        "OXYSOL_HOME",
        "oxysol.portable",
        "OXYSOL_LOG",
    ] {
        assert!(
            stdout.contains(option),
            "{option} is missing from {stdout:?}"
        );
    }
}

#[test]
fn j_per_03_an_unknown_argument_exits_with_two() {
    let home = Home::new();
    let run = home.run(&["--no-such-flag"]);
    assert_eq!(run.code(), Some(2));
    assert!(
        run.stderr().contains("--help"),
        "stderr was {:?}",
        run.stderr()
    );
}

#[test]
fn j_per_03_a_wrong_value_exits_with_two() {
    let home = Home::new();
    for args in [["--seed", "abc"], ["--colors", "8"]] {
        let run = home.run(&args);
        assert_eq!(
            run.code(),
            Some(2),
            "{args:?}: stderr was {:?}",
            run.stderr()
        );
        assert!(
            run.stderr().contains("--help"),
            "{args:?}: stderr was {:?}",
            run.stderr()
        );
    }
}

#[test]
fn j_per_03_a_seed_with_the_version_exits_zero() {
    let home = Home::new();
    let run = home.run(&["--seed", "5", "--version"]);
    assert!(
        run.succeeded(),
        "exit code was {:?}, stderr was {:?}",
        run.code(),
        run.stderr()
    );
    assert!(
        run.stdout()
            .contains(&format!("oXySol {}", env!("OXYSOL_VERSION"))),
        "stdout was {:?}",
        run.stdout()
    );
}

#[test]
fn j_per_04_an_unwritable_home_exits_with_one_and_names_the_database() {
    let dir = tempfile::tempdir().expect("a folder for the broken home");
    let file = dir.path().join("home-is-a-file");
    std::fs::write(&file, b"").expect("a file where the home should be");
    let run = run_with_home(&file, &[], &[]);
    assert_eq!(run.code(), Some(1), "stderr was {:?}", run.stderr());
    assert!(
        run.stderr().contains(&file.display().to_string()),
        "stderr was {:?}",
        run.stderr()
    );
}

fn assert_log_hides_folder(log: &str, folder: &Path) {
    let text = folder.display().to_string();
    let forward = text.replace('\\', "/");
    let back = text.replace('/', "\\");
    for form in [text, forward, back] {
        assert!(
            !log.contains(&form),
            "the log names the folder {form:?}: {log:?}"
        );
    }
}

#[test]
fn j_per_04_a_portable_copy_keeps_its_data_beside_the_marker() {
    let dir = tempfile::tempdir().expect("a folder for the portable copy");
    let name = built_binary()
        .file_name()
        .expect("the file name of the built program");
    let program = dir.path().join(name);
    std::fs::copy(built_binary(), &program).expect("a copy of the program");
    std::fs::write(dir.path().join(PORTABLE_MARKER), b"").expect("the portable marker");
    let run = run_beside(&program, &[], &[(TEST_PANIC_VARIABLE, "1")]);
    let data_dir = dir.path().join(PORTABLE_DATA_DIR);
    let log =
        std::fs::read_to_string(data_dir.join(LOG_FILE)).expect("the log of the portable copy");
    assert!(run.code().is_some_and(|code| code != 0), "{:?}", run.code());
    assert!(log.contains("oXySol starting"), "log was {log:?}");
    assert!(log.contains("storage_mode=portable"), "log was {log:?}");
    assert_log_hides_folder(&log, &data_dir);
}

#[test]
fn j_per_04_the_log_hides_the_data_folder_at_the_start() {
    let home = Home::new();
    let run = home.run_with(&[], &[(TEST_PANIC_VARIABLE, "1")]);
    assert!(!run.succeeded(), "{:?}", run.code());
    let log = std::fs::read_to_string(home.path().join(LOG_FILE)).expect("the start log");
    assert!(log.contains("oXySol starting"), "log was {log:?}");
    assert!(
        log.contains("storage_mode=home_override"),
        "log was {log:?}"
    );
    assert_log_hides_folder(&log, home.path());
}

#[test]
fn j_per_04_the_log_hides_the_data_folder_at_trace_level() {
    let home = Home::new();
    let run = home.run_with(
        &[],
        &[(TEST_PANIC_VARIABLE, "1"), (LEVEL_VARIABLE, "trace")],
    );
    assert!(!run.succeeded(), "{:?}", run.code());
    let log = std::fs::read_to_string(home.path().join(LOG_FILE)).expect("the trace log");
    assert!(log.contains("oXySol starting"), "log was {log:?}");
    assert_log_hides_folder(&log, home.path());
}

#[test]
fn j_per_04_the_log_hides_the_data_folder_after_an_unreadable_theme() {
    use std::sync::Arc;

    use oxysol::paths::AppPaths;
    use oxysol_tui::theme::UserTheme;

    let dir = tempfile::tempdir().expect("a folder for the theme");
    let paths = AppPaths::in_dir(dir.path());
    std::fs::create_dir(paths.theme_file()).expect("a folder at theme.toml");
    let log_file = paths.log_file();
    let sink = Arc::new(std::fs::File::create(&log_file).expect("the log file"));
    let subscriber = tracing_subscriber::fmt()
        .with_writer(Arc::clone(&sink))
        .with_ansi(false)
        .with_max_level(tracing::Level::TRACE)
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        let user_theme = oxysol::theme::load_user_theme(&paths);
        assert!(matches!(user_theme, UserTheme::Unreadable { .. }));
        let _harness = crate::support::harness::Setup {
            user_theme,
            durable_storage: true,
            ..Default::default()
        }
        .open(dir.path());
    });
    drop(sink);
    let log = std::fs::read_to_string(&log_file).expect("the theme error log");
    assert!(
        log.contains("user theme could not be loaded"),
        "log was {log:?}"
    );
    assert!(log.contains("theme.toml"), "log was {log:?}");
    assert_log_hides_folder(&log, dir.path());
}

#[test]
fn the_child_gets_a_fixed_language_and_no_variable_of_the_host() {
    let home = Home::new();
    let command = home.command(&["--version"], &[]);
    let envs: Vec<(String, Option<String>)> = command
        .get_envs()
        .map(|(name, value)| {
            (
                name.to_string_lossy().into_owned(),
                value.map(|value| value.to_string_lossy().into_owned()),
            )
        })
        .collect();
    for name in [
        "LANG",
        "LC_MESSAGES",
        "TERM",
        "COLORTERM",
        "SSH_CONNECTION",
        "WT_SESSION",
        "OXYSOL_LOG",
        "OXYSOL_TEST_PANIC",
        RELAUNCH_VARIABLE,
    ] {
        assert!(
            envs.iter()
                .any(|(key, value)| key == name && value.is_none()),
            "{name} reaches the child: {envs:?}"
        );
    }
    assert!(
        envs.iter()
            .any(|(key, value)| key == "LC_ALL" && value.as_deref() == Some("en_US.UTF-8")),
        "{envs:?}"
    );
    assert!(
        envs.iter().any(|(key, value)| key == HOME_VARIABLE
            && value.as_deref().map(Path::new) == Some(home.path())),
        "{envs:?}"
    );
}

#[cfg(not(feature = "dev-bridge"))]
#[test]
fn default_build_rejects_dev_bridge_and_hides_it_from_help() {
    let home = Home::new();
    let rejected = home.run(&["--dev-bridge"]);
    assert_eq!(rejected.code(), Some(2));

    let rejected_log = home.run(&["--dev-log", "bridge.jsonl"]);
    assert_eq!(rejected_log.code(), Some(2));

    let output = help();
    assert!(output.succeeded());
    let stdout = output.stdout();
    assert!(!stdout.contains("dev-bridge"), "help was {stdout:?}");
    assert!(!stdout.contains("dev-log"), "help was {stdout:?}");
}

#[test]
fn a_panic_leaves_a_log_record_and_a_failing_exit_code() {
    let home = Home::new();
    let run = home.run_with(&[], &[(TEST_PANIC_VARIABLE, "1")]);
    assert!(!run.succeeded(), "{:?}", run.code());
    let log = std::fs::read_to_string(home.path().join(LOG_FILE)).unwrap_or_default();
    assert!(log.contains("oXySol starting"), "log was {log:?}");
    assert!(log.contains("oxysol::critical"), "log was {log:?}");
    assert!(
        log.contains("panic requested by OXYSOL_TEST_PANIC"),
        "log was {log:?}"
    );
    assert!(
        run.stderr().contains(LOG_FILE),
        "stderr was {:?}",
        run.stderr()
    );
}

#[test]
fn a_second_start_keeps_the_previous_run_and_its_panic_in_the_previous_log() {
    let home = Home::new();
    let first = home.run_with(&[], &[(TEST_PANIC_VARIABLE, "1")]);
    assert!(!first.succeeded(), "{:?}", first.code());
    let first_log =
        std::fs::read_to_string(home.path().join(LOG_FILE)).expect("the first run's log");
    assert!(
        first_log.contains("oXySol starting"),
        "log was {first_log:?}"
    );
    assert!(
        first_log.contains("oxysol::critical"),
        "log was {first_log:?}"
    );
    assert!(
        first_log.contains("panic requested by OXYSOL_TEST_PANIC"),
        "log was {first_log:?}"
    );

    let second = home.run_with(&[], &[(TEST_PANIC_VARIABLE, "1")]);
    assert!(!second.succeeded(), "{:?}", second.code());
    let previous =
        std::fs::read_to_string(home.path().join(PREV_LOG_FILE)).expect("the previous run's log");
    let current =
        std::fs::read_to_string(home.path().join(LOG_FILE)).expect("the second run's log");
    assert_eq!(previous, first_log);
    assert!(
        previous.contains("oXySol starting") && previous.contains("oxysol::critical"),
        "previous log was {previous:?}"
    );
    assert!(current.contains("oXySol starting"), "log was {current:?}");
    assert!(current.contains("oxysol::critical"), "log was {current:?}");
}

#[test]
fn a_relaunched_child_appends_to_the_present_log() {
    let home = Home::new();
    let first = home.run_with(&[], &[(TEST_PANIC_VARIABLE, "1")]);
    assert!(!first.succeeded(), "{:?}", first.code());
    let first_log =
        std::fs::read_to_string(home.path().join(LOG_FILE)).expect("the first run's log");

    let second = home.run_with(&[], &[(TEST_PANIC_VARIABLE, "1"), (RELAUNCH_VARIABLE, "1")]);
    assert!(!second.succeeded(), "{:?}", second.code());
    let current = std::fs::read_to_string(home.path().join(LOG_FILE)).expect("the shared log");
    assert!(current.starts_with(&first_log), "log was {current:?}");
    assert!(current.len() > first_log.len(), "log was {current:?}");
    assert!(
        !home.path().join(PREV_LOG_FILE).exists(),
        "a relaunch does not move the present log"
    );
}
