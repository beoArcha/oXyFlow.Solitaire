//! The `dev-bridge` step of `check`: the `oxysol` tests that exist only with that feature, the
//! `oxysol-mcp` tests, and the `oxysol-mcp` tests that drive the real built game.
//!
//! The feature is `dev-bridge`; the game's MCP server is a standalone program, so the old
//! in-game MCP integration tests no longer exist. The `oxysol-mcp` tests run in their own step
//! ([`mcp_args`]), and [`live_args`] runs the ignored ones against the program the bridge step
//! built.

use std::path::{Path, PathBuf};

use crate::DEV_BRIDGE_FEATURE;
use crate::affected::{MCP, ROOT};

/// The `dev_bridge` module, plus the command-line tests of the script flags, whose test names do
/// not carry the feature name.
const FILTERS: [&str; 2] = ["dev_bridge", "cli::dev_script_tests"];

/// The number of tests `FILTERS` selected in `oxysol` when the step was written; the step fails
/// below it, so a renamed module cannot make it run nothing and still pass, while a new bridge
/// test needs no change here.
pub const TESTS: usize = 116;

/// The number of tests of `oxysol-mcp` when the step was written; the step fails below it, so a
/// renamed test cannot make it run nothing and still pass.
pub const MCP_TESTS: usize = 20;

/// The number of tests `oxysol-mcp` has that drive the real game program.
pub const LIVE_TESTS: usize = 3;

/// The command of the step: the two targets that hold the tests, and the filters after `--`, so
/// the harness runs only those tests instead of the whole package.
pub fn args() -> Vec<&'static str> {
    let mut args = vec![
        "test",
        "-p",
        ROOT,
        "--features",
        DEV_BRIDGE_FEATURE,
        "--lib",
        "--test",
        "integration",
        "--",
        "--quiet",
    ];
    args.extend(FILTERS);
    args
}

/// The command of the `oxysol-mcp` step: every test target, so the test in `main.rs` runs too.
pub fn mcp_args() -> Vec<&'static str> {
    vec!["test", "-p", MCP, "--", "--quiet"]
}

/// The command that builds the program [`live_args`] drives, with the same target directory the
/// step's `cargo` uses.
pub fn build_args() -> Vec<&'static str> {
    vec![
        "build",
        "-p",
        ROOT,
        "--bin",
        ROOT,
        "--features",
        DEV_BRIDGE_FEATURE,
    ]
}

/// The command of the step that runs the ignored `oxysol-mcp` tests against the built program.
pub fn live_args() -> Vec<&'static str> {
    vec!["test", "-p", MCP, "--lib", "--", "--quiet", "--ignored"]
}

/// The built game program: the `debug` binary under the target directory, which is
/// `CARGO_TARGET_DIR` when set and `<root>/target` otherwise, as Cargo resolves it.
pub fn game_program(root: &Path) -> PathBuf {
    program_in(&target_dir(root))
}

fn target_dir(root: &Path) -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => {
            let dir = PathBuf::from(dir);
            if dir.is_absolute() {
                dir
            } else {
                root.join(dir)
            }
        }
        None => root.join("target"),
    }
}

fn program_in(target: &Path) -> PathBuf {
    target
        .join("debug")
        .join(format!("oxysol{}", std::env::consts::EXE_SUFFIX))
}

/// Sums the `N passed` of every test binary in the last lines of a step.
pub fn count_passed(tail: &[String]) -> usize {
    tail.iter().filter_map(|line| passed(line)).sum()
}

fn passed(line: &str) -> Option<usize> {
    let rest = line.strip_prefix("test result: ")?;
    let (count, _) = rest.split_once(" passed;")?;
    count.rsplit(' ').next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_step_asks_for_both_targets_and_the_filters() {
        assert_eq!(
            args(),
            [
                "test",
                "-p",
                "oxysol",
                "--features",
                "dev-bridge",
                "--lib",
                "--test",
                "integration",
                "--",
                "--quiet",
                "dev_bridge",
                "cli::dev_script_tests"
            ]
        );
    }

    #[test]
    fn the_mcp_step_asks_for_every_target() {
        assert_eq!(mcp_args(), ["test", "-p", "oxysol-mcp", "--", "--quiet"]);
    }

    #[test]
    fn the_live_step_runs_the_ignored_tests_of_the_mcp_lib() {
        assert_eq!(
            live_args(),
            [
                "test",
                "-p",
                "oxysol-mcp",
                "--lib",
                "--",
                "--quiet",
                "--ignored"
            ]
        );
    }

    #[test]
    fn the_game_program_lives_under_the_target_directory() {
        assert_eq!(
            program_in(Path::new("/repo/target")),
            Path::new("/repo/target/debug").join(format!("oxysol{}", std::env::consts::EXE_SUFFIX))
        );
    }

    #[test]
    fn the_passed_counts_of_both_test_binaries_are_summed() {
        let tail = [
            "test result: ok. 35 passed; 0 failed; 2 filtered out; finished in 0.21s".to_owned(),
            "     Running tests/integration/main.rs (target/debug/deps/integration-1234)"
                .to_owned(),
            "test result: ok. 35 passed; 0 failed; 0 ignored; finished in 1.20s".to_owned(),
        ];
        assert_eq!(count_passed(&tail), 70);
    }

    #[test]
    fn lines_that_are_not_a_result_line_do_not_count() {
        assert_eq!(passed("running 60 tests"), None);
    }

    #[test]
    fn a_failed_result_line_still_counts_its_passes() {
        assert_eq!(
            passed("test result: FAILED. 1 passed; 1 failed; finished in 0.01s"),
            Some(1)
        );
    }
}
