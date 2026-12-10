//! End-to-end tests of the built binary. Each test runs `oxysol` as a child process with
//! `OXYSOL_HOME` in a temporary folder. None of them starts the terminal interface.
#![allow(
    clippy::expect_used,
    reason = "a helper that cannot prepare its fixture fails the test that asked for it; clippy.toml \
              allows `expect` only inside a `#[test]` function"
)]

use std::path::Path;

use oxysol::panic_hook::TEST_PANIC_VARIABLE;
use oxysol::paths::LOG_FILE;

use crate::support::program::{Home, help, version};

mod support;

#[test]
fn version_prints_the_version_and_exits_zero() {
    let run = version();
    assert!(run.succeeded(), "{:?}", run.code());
    assert!(
        run.stdout()
            .contains(&format!("oXySol {}", env!("OXYSOL_VERSION"))),
        "stdout was {:?}",
        run.stdout()
    );
    assert!(
        run.stdout()
            .contains(&format!("oXySol {}.", major_minor(&metadata_version()))),
        "stdout was {:?}",
        run.stdout()
    );
}

#[test]
fn version_prints_the_copyright_and_the_licence_on_a_second_line() {
    let stdout = version().stdout();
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
fn help_prints_the_options_and_exits_zero() {
    let short = Home::new().run(&["-h"]);
    for (flag, run) in [("--help", help()), ("-h", &short)] {
        let stdout = run.stdout();
        assert!(run.succeeded(), "{flag}: {:?}", run.code());
        assert!(stdout.contains("--seed"), "{flag}: stdout was {stdout:?}");
        assert!(
            stdout.contains("-h, --help"),
            "{flag}: stdout was {stdout:?}"
        );
        assert!(
            stdout.contains("-fs, --fullscreen"),
            "{flag}: stdout was {stdout:?}"
        );
    }
}

#[test]
fn an_unknown_argument_exits_with_two() {
    let home = Home::new();
    let run = home.run(&["--no-such-flag"]);
    assert_eq!(run.code(), Some(2));
    assert!(
        run.stderr().contains("--help"),
        "stderr was {:?}",
        run.stderr()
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
