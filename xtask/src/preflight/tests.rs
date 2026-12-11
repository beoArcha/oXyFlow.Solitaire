//! Tests of the preflight. The repository tests build a temporary repository per test.

use std::fs;

use super::card::{self, Card};
use super::git;
use super::glob::matches;
use super::{PreflightError, parse_options};
use crate::test_support::{TempRepo, run_git};

const TASK_LIST: &str = "# Phase 4\n\
\n\
### O-64 — `cargo xtask preflight` and a local CI mode\n\
\n\
- **Owner:** Haiku\n\
- **Files:** `xtask/src/**`, `docs/tech/workflow.md`, `AGENTS.md`\n\
- **Shared files:** `docs/tech/decisions.md`\n\
- **Scope:** C2, C3 (P2).\n\
\n\
### O-65 — Release provenance\n\
\n\
- **Files:** `.github/workflows/release.yml`\n";

fn commit(repo: &TempRepo, file: &str) {
    fs::write(repo.path().join(file), format!("{file}\n")).expect("write a file");
    run_git(repo.path(), &["add", "-A"]);
    run_git(repo.path(), &["commit", "-q", "-m", file]);
}

fn words(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

#[test]
fn counts_commits_behind_and_ahead_of_the_base() {
    let repo = TempRepo::new("preflight-divergence");
    commit(&repo, "README.md");
    run_git(repo.path(), &["checkout", "-q", "-b", "feature"]);
    commit(&repo, "first.txt");
    commit(&repo, "second.txt");
    run_git(repo.path(), &["checkout", "-q", "main"]);
    commit(&repo, "upstream.txt");
    run_git(repo.path(), &["checkout", "-q", "feature"]);
    assert_eq!(
        git::divergence(repo.path(), "main").expect("count divergence"),
        (1, 2)
    );
}

#[test]
fn a_branch_without_new_commits_is_neither_behind_nor_ahead() {
    let repo = TempRepo::new("preflight-level");
    commit(&repo, "README.md");
    assert_eq!(
        git::divergence(repo.path(), "main").expect("count divergence"),
        (0, 0)
    );
}

#[test]
fn a_missing_base_is_an_error() {
    let repo = TempRepo::new("preflight-missing-base");
    commit(&repo, "README.md");
    assert!(matches!(
        git::divergence(repo.path(), "origin/absent"),
        Err(PreflightError::Git { .. })
    ));
}

#[test]
fn changed_files_include_commits_edits_and_untracked_files() {
    let repo = TempRepo::new("preflight-changed");
    commit(&repo, "README.md");
    run_git(repo.path(), &["checkout", "-q", "-b", "feature"]);
    commit(&repo, "committed.txt");
    fs::write(repo.path().join("README.md"), "edited\n").expect("edit a tracked file");
    fs::write(repo.path().join("untracked.txt"), "new\n").expect("write an untracked file");
    assert_eq!(
        git::changed_files(repo.path(), "main").expect("list changed files"),
        words(&["README.md", "committed.txt", "untracked.txt"])
    );
}

#[test]
fn an_unchanged_branch_has_no_changed_files() {
    let repo = TempRepo::new("preflight-unchanged");
    commit(&repo, "README.md");
    assert_eq!(
        git::changed_files(repo.path(), "main").expect("list changed files"),
        Vec::<String>::new()
    );
}

#[test]
fn parse_counts_reads_behind_then_ahead() {
    assert_eq!(git::parse_counts("3\t5\n"), Some((3, 5)));
    assert_eq!(git::parse_counts("3\n"), None);
    assert_eq!(git::parse_counts("x y"), None);
}

#[test]
fn card_files_and_shared_files_are_read_from_the_card_bullets() {
    let card = card::parse(TASK_LIST, "O-64").expect("the card exists");
    assert_eq!(
        card.patterns,
        words(&[
            "xtask/src/**",
            "docs/tech/workflow.md",
            "AGENTS.md",
            "docs/tech/decisions.md",
        ])
    );
}

#[test]
fn a_card_names_its_files_and_not_the_others() {
    let card = card::parse(TASK_LIST, "O-64").expect("the card exists");
    assert!(card.names("xtask/src/preflight/mod.rs"));
    assert!(card.names("docs/tech/workflow.md"));
    assert!(!card.names(".github/workflows/release.yml"));
    assert!(!card.names("xtask/Cargo.toml"));
}

#[test]
fn a_card_id_must_match_the_whole_heading_id() {
    assert!(card::parse(TASK_LIST, "O-6").is_none());
    assert!(card::parse(TASK_LIST, "O-65").is_some());
}

#[test]
fn an_unknown_card_is_an_error() {
    let repo = TempRepo::new("preflight-unknown-card");
    fs::create_dir_all(repo.path().join("docs").join("task_list")).expect("create the task list");
    fs::write(repo.path().join("docs/task_list/phase-4.md"), TASK_LIST)
        .expect("write the task list");
    assert!(matches!(
        card::find(repo.path(), "O-99"),
        Err(PreflightError::UnknownCard { id }) if id == "O-99"
    ));
}

#[test]
fn a_known_card_is_found_in_the_task_list_folder() {
    let repo = TempRepo::new("preflight-known-card");
    fs::create_dir_all(repo.path().join("docs").join("task_list")).expect("create the task list");
    fs::write(repo.path().join("docs/task_list/phase-4.md"), TASK_LIST)
        .expect("write the task list");
    let card = card::find(repo.path(), "O-65").expect("the card exists");
    assert_eq!(card.patterns, words(&[".github/workflows/release.yml"]));
}

#[test]
fn a_card_without_a_files_line_names_nothing() {
    let text = "### O-70 — Plain\n\n- **Scope:** nothing\n";
    let card: Card = card::parse(text, "O-70").expect("the card exists");
    assert!(card.patterns.is_empty());
    assert!(!card.names("README.md"));
}

#[test]
fn a_files_bullet_wrapped_over_two_lines_yields_every_path() {
    let text =
        "### O-70 — Wrapped\n\n- **Files:** `a.rs`, `b.rs`,\n  `c.rs`\n- **Scope:** nothing\n";

    let card = card::parse(text, "O-70").expect("the card exists");

    assert_eq!(card.patterns, words(&["a.rs", "b.rs", "c.rs"]));
}

#[test]
fn a_files_bullet_wrapped_over_three_lines_yields_every_path() {
    let text = "### O-70 — Wrapped\n\n- **Files:** `a.rs`,\n  `b.rs`, `c.rs`,\n  `d.rs`\n- **Scope:** nothing\n";

    let card = card::parse(text, "O-70").expect("the card exists");

    assert_eq!(card.patterns, words(&["a.rs", "b.rs", "c.rs", "d.rs"]));
}

#[test]
fn a_following_problem_bullet_is_not_read_as_files() {
    let text =
        "### O-70 — Wrapped\n\n- **Files:** `a.rs`,\n  `b.rs`\n- **Problem:** see `decoy.rs`\n";

    let card = card::parse(text, "O-70").expect("the card exists");

    assert_eq!(card.patterns, words(&["a.rs", "b.rs"]));
}

#[test]
fn a_files_value_stops_at_a_blank_line() {
    let text = "### O-70 — Wrapped\n\n- **Files:** `a.rs`,\n  `b.rs`\n\n`decoy.rs`\n";

    let card = card::parse(text, "O-70").expect("the card exists");

    assert_eq!(card.patterns, words(&["a.rs", "b.rs"]));
}

#[test]
fn a_star_or_plus_item_ends_the_files_value() {
    let text =
        "### O-70 — Wrapped\n\n- **Files:** `a.rs`,\n  `b.rs`\n* see `star.rs`\n+ see `plus.rs`\n";

    let card = card::parse(text, "O-70").expect("the card exists");

    assert_eq!(card.patterns, words(&["a.rs", "b.rs"]));
}

#[test]
fn a_numbered_item_ends_the_files_value() {
    let text = "### O-70 — Wrapped\n\n- **Files:** `a.rs`,\n  `b.rs`\n1. see `decoy.rs`\n";

    let card = card::parse(text, "O-70").expect("the card exists");

    assert_eq!(card.patterns, words(&["a.rs", "b.rs"]));
}

#[test]
fn a_wrapped_shared_files_bullet_yields_every_path() {
    let text =
        "### O-70 — Wrapped\n\n- **Shared files:** `a.rs`,\n  `b.rs`\n- **Scope:** nothing\n";

    let card = card::parse(text, "O-70").expect("the card exists");

    assert_eq!(card.patterns, words(&["a.rs", "b.rs"]));
}

#[test]
fn double_star_matches_any_depth_and_zero_segments() {
    assert!(matches("xtask/src/**", "xtask/src/main.rs"));
    assert!(matches("xtask/src/**", "xtask/src/lint/mod.rs"));
    assert!(!matches("xtask/src/**", "xtask/Cargo.toml"));
    assert!(!matches("xtask/src/**", "xtask/srcx/main.rs"));
    assert!(matches("**/*.md", "AGENTS.md"));
    assert!(matches("**/*.md", "docs/tech/workflow.md"));
}

#[test]
fn star_and_question_mark_stay_inside_one_segment() {
    assert!(matches("docs/*.md", "docs/a.md"));
    assert!(!matches("docs/*.md", "docs/tech/a.md"));
    assert!(matches("xtask/src/check*", "xtask/src/check_result.rs"));
    assert!(matches("docs/?.md", "docs/a.md"));
    assert!(!matches("docs/?.md", "docs/ab.md"));
}

#[test]
fn an_exact_path_matches_only_itself() {
    assert!(matches("AGENTS.md", "AGENTS.md"));
    assert!(!matches("AGENTS.md", "docs/AGENTS.md"));
}

#[test]
fn braces_match_each_alternative() {
    assert!(matches(
        "crates/core/src/solver/{packed,hash,mod}.rs",
        "crates/core/src/solver/packed.rs"
    ));
    assert!(matches(
        "crates/core/src/solver/{packed,hash,mod}.rs",
        "crates/core/src/solver/hash.rs"
    ));
    assert!(matches(
        "crates/core/src/solver/{packed,hash,mod}.rs",
        "crates/core/src/solver/mod.rs"
    ));
}

#[test]
fn braces_match_nothing_else() {
    assert!(!matches(
        "crates/core/src/solver/{packed,hash,mod}.rs",
        "crates/core/src/solver/other.rs"
    ));
    assert!(!matches(
        "crates/core/src/solver/{packed,hash,mod}.rs",
        "crates/core/src/solver/{packed,hash,mod}.rs"
    ));
    assert!(!matches(
        "crates/core/src/solver/{packed,hash,mod}.rs",
        "crates/core/src/solver/packedhash.rs"
    ));
}

#[test]
fn braces_beside_a_star_match() {
    assert!(matches(
        "xtask/src/check/{bridge,mod}*.rs",
        "xtask/src/check/bridge.rs"
    ));
    assert!(matches(
        "xtask/src/check/{bridge,mod}*.rs",
        "xtask/src/check/mod_foo.rs"
    ));
    assert!(!matches(
        "xtask/src/check/{bridge,mod}*.rs",
        "xtask/src/check/other.rs"
    ));
}

#[test]
fn braces_beside_double_star_match() {
    assert!(matches("**/{packed,hash}.rs", "packed.rs"));
    assert!(matches(
        "**/{packed,hash}.rs",
        "crates/core/src/solver/hash.rs"
    ));
    assert!(!matches(
        "**/{packed,hash}.rs",
        "crates/core/src/solver/mod.rs"
    ));
}

#[test]
fn an_unmatched_open_brace_matches_only_the_literal_path() {
    assert!(matches("docs/{a.rs", "docs/{a.rs"));
    assert!(!matches("docs/{a.rs", "docs/a.rs"));
}

#[test]
fn options_read_card_base_and_ci() {
    let flags = words(&["--card", "O-64", "--base", "origin/dev", "--ci"]);
    let options = parse_options(&flags).expect("the flags fit");
    assert_eq!(options.card.as_deref(), Some("O-64"));
    assert_eq!(options.base, "origin/dev");
    assert!(options.ci);
}

#[test]
fn options_default_to_origin_main_without_card_or_ci() {
    let options = parse_options(&[]).expect("no flags fit");
    assert_eq!(options.card, None);
    assert_eq!(options.base, "origin/main");
    assert!(!options.ci);
}

#[test]
fn options_reject_a_flag_without_its_value_or_an_unknown_flag() {
    assert!(parse_options(&words(&["--card"])).is_none());
    assert!(parse_options(&words(&["--base"])).is_none());
    assert!(parse_options(&words(&["--quick"])).is_none());
}
