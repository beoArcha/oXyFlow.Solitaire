//! Tests of the flag parsers of `main.rs`.

use super::*;

fn words(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

fn is_usage_error<T>(result: &Result<T, XtaskError>) -> bool {
    matches!(result, Err(XtaskError::Usage(_)))
}

#[test]
fn empty_flags_mean_full_mode() {
    assert!(matches!(parse_check(&[]), Ok(Mode::Full)));
}

#[test]
fn quick_flag_means_quick_mode() {
    assert!(matches!(parse_check(&words(&["--quick"])), Ok(Mode::Quick)));
}

#[test]
fn pr_flag_takes_the_following_base() {
    assert!(matches!(
        parse_check(&words(&["--pr", "origin/main"])),
        Ok(Mode::Pr(ref base)) if base == "origin/main"
    ));
}

#[test]
fn pr_flag_without_a_base_is_a_usage_error() {
    assert!(is_usage_error(&parse_check(&words(&["--pr"]))));
}

#[test]
fn unknown_or_extra_flags_are_usage_errors_for_check() {
    assert!(is_usage_error(&parse_check(&words(&[
        "--base",
        "origin/main"
    ]))));
    assert!(is_usage_error(&parse_check(&words(&["--quick", "extra"]))));
    assert!(is_usage_error(&parse_check(&words(&["--pr", "a", "b"]))));
}

#[test]
fn base_flag_takes_its_value() {
    assert!(matches!(
        parse_base(&words(&["--base", "origin/main"])),
        Ok(ref base) if base == "origin/main"
    ));
}

#[test]
fn base_flag_without_a_value_is_a_usage_error() {
    assert!(is_usage_error(&parse_base(&words(&["--base"]))));
}

#[test]
fn a_wrong_flag_name_is_a_usage_error_for_base() {
    assert!(is_usage_error(&parse_base(&words(&[
        "--pr",
        "origin/main"
    ]))));
}

#[test]
fn extra_flags_after_the_base_value_are_a_usage_error() {
    assert!(is_usage_error(&parse_base(&words(&[
        "--base",
        "origin/main",
        "extra"
    ]))));
}

#[test]
fn no_flags_is_a_usage_error_for_base() {
    assert!(is_usage_error(&parse_base(&[])));
}

#[test]
fn absent_flag_is_false() {
    assert_eq!(parse_flag(&[], "--check").ok(), Some(false));
}

#[test]
fn present_flag_is_true() {
    assert_eq!(parse_flag(&words(&["--check"]), "--check").ok(), Some(true));
}

#[test]
fn a_repeated_flag_is_still_true() {
    assert_eq!(
        parse_flag(&words(&["--check", "--check"]), "--check").ok(),
        Some(true)
    );
}

#[test]
fn an_unexpected_flag_is_a_usage_error_for_parse_flag() {
    assert!(is_usage_error(&parse_flag(&words(&["--quick"]), "--check")));
}

#[test]
fn an_unexpected_flag_after_the_allowed_one_is_a_usage_error() {
    assert!(is_usage_error(&parse_flag(
        &words(&["--check", "--quick"]),
        "--check"
    )));
}

#[test]
fn no_flags_mean_effective_output() {
    assert_eq!(parse_version_flags(&[]).ok(), Some(Output::Effective));
}

#[test]
fn base_flag_means_metadata_output() {
    assert_eq!(
        parse_version_flags(&words(&["--base"])).ok(),
        Some(Output::Metadata)
    );
}

#[test]
fn tag_flag_means_tag_output() {
    assert_eq!(
        parse_version_flags(&words(&["--tag"])).ok(),
        Some(Output::Tag)
    );
}

#[test]
fn two_version_flags_are_a_usage_error() {
    assert!(is_usage_error(&parse_version_flags(&words(&[
        "--base", "--tag"
    ]))));
    assert!(is_usage_error(&parse_version_flags(&words(&[
        "--tag", "--base"
    ]))));
}

#[test]
fn an_unknown_version_flag_is_a_usage_error() {
    assert!(is_usage_error(&parse_version_flags(&words(&["--quick"]))));
}
