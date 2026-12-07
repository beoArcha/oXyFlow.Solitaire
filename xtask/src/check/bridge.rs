//! The `dev-bridge` step of `check`: the `oxysol` tests that exist only with that feature.

use crate::affected::ROOT;

/// The `dev_bridge` module, plus the command-line tests of the script flags, whose test names do
/// not carry the feature name.
const FILTERS: [&str; 2] = ["dev_bridge", "cli::dev_script_tests"];

/// The number of tests `FILTERS` selected in `oxysol` when the step was written; the step fails
/// below it, so a renamed module cannot make it run nothing and still pass, while a new bridge
/// test needs no change here.
pub const TESTS: usize = 60;

/// The command of the step: the two targets that hold the tests, and the filters after `--`, so
/// the harness runs only those tests instead of the whole package.
pub fn args() -> Vec<&'static str> {
    let mut args = vec![
        "test",
        "-p",
        ROOT,
        "--features",
        "dev-bridge",
        "--lib",
        "--test",
        "integration",
        "--",
        "--quiet",
    ];
    args.extend(FILTERS);
    args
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
    fn the_passed_counts_of_both_test_binaries_are_summed() {
        let tail = [
            "test result: ok. 32 passed; 0 failed; 2 filtered out; finished in 0.21s".to_owned(),
            "     Running tests/integration/main.rs (target/debug/deps/integration-1234)"
                .to_owned(),
            "test result: ok. 28 passed; 0 failed; 0 ignored; finished in 1.20s".to_owned(),
        ];
        assert_eq!(count_passed(&tail), TESTS);
    }

    #[test]
    fn lines_that_are_not_a_result_line_do_not_count() {
        assert_eq!(passed("running 60 tests"), None);
        assert_eq!(
            passed("test result: FAILED. 1 passed; 1 failed; finished in 0.01s"),
            Some(1)
        );
    }
}
