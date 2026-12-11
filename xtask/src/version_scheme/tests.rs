use std::fs;

use super::{
    GitError, Semver, assemble, build_version, effective_version, merges_since_version_change,
    parse_semver, release_tag, source_fallback, watched_files, windows_file_version,
};
use crate::test_support::{TempDir, TempRepo, run_git};

#[test]
fn the_merge_count_is_added_to_the_patch() {
    assert_eq!(assemble("0.4.0", 0), "0.4.0");
    assert_eq!(assemble("0.4.0", 12), "0.4.12");
    assert_eq!(assemble("0.4.5", 3), "0.4.8");
}

#[test]
fn a_version_that_is_not_three_numbers_falls_back() {
    assert_eq!(assemble("0.4", 3), "0.4+src");
    assert_eq!(assemble("0.4.x", 3), "0.4.x+src");
    assert_eq!(assemble("0.4.0.1", 3), "0.4.0.1+src");
}

#[test]
fn the_fallback_keeps_the_metadata_version_and_marks_the_source() {
    assert_eq!(source_fallback("0.4.0"), "0.4.0+src");
}

#[test]
fn the_tag_is_the_version_with_a_v() {
    assert_eq!(release_tag("0.4.12"), "v0.4.12");
}

#[test]
fn a_suffix_is_ignored_when_reading_the_numbers() {
    let expected = Semver {
        major: 0,
        minor: 4,
        patch: 0,
    };
    assert_eq!(parse_semver("0.4.0+src"), Some(expected));
    assert_eq!(parse_semver("0.4.0-dev.2"), Some(expected));
    assert_eq!(parse_semver("0.4"), None);
}

#[test]
fn the_windows_file_version_packs_sixteen_bits_per_part() {
    assert_eq!(windows_file_version("0.4.12"), Some(0x0000_0004_000C_0000));
    assert_eq!(
        windows_file_version("1.2.3+src"),
        Some(0x0001_0002_0003_0000)
    );
    assert_eq!(
        windows_file_version("0.4.99999"),
        Some(0x0000_0004_FFFF_0000)
    );
    assert_eq!(windows_file_version("nope"), None);
}

fn commit(repo: &TempRepo, file: &str, text: &str) {
    fs::write(repo.path().join(file), text).expect("write a fixture file");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", file]);
}

fn set_version(repo: &TempRepo, version: &str) {
    let text = format!("[project]\nname = \"oXySol\"\nversion = \"{version}\"\n");
    commit(repo, "metadata.toml", &text);
}

#[test]
fn every_commit_after_the_version_line_is_one_merge() {
    let repo = TempRepo::new("version-count");
    set_version(&repo, "0.4.0");
    assert_eq!(
        merges_since_version_change(repo.path()).expect("count merges"),
        0
    );
    commit(&repo, "a.txt", "a");
    commit(&repo, "b.txt", "b");
    assert_eq!(
        merges_since_version_change(repo.path()).expect("count merges"),
        2
    );
    assert_eq!(
        effective_version(repo.path(), "0.4.0").expect("the version is counted"),
        "0.4.2"
    );
}

#[test]
fn changing_the_version_line_restarts_the_count() {
    let repo = TempRepo::new("version-restart");
    set_version(&repo, "0.4.0");
    commit(&repo, "a.txt", "a");
    commit(&repo, "b.txt", "b");
    set_version(&repo, "0.5.0");
    commit(&repo, "c.txt", "c");
    assert_eq!(
        effective_version(repo.path(), "0.5.0").expect("the version is counted"),
        "0.5.1"
    );
}

#[test]
fn other_changes_to_the_metadata_do_not_restart_the_count() {
    let repo = TempRepo::new("version-metadata");
    set_version(&repo, "0.4.0");
    commit(&repo, "a.txt", "a");
    let text = "[project]\nname = \"oXySol\"\nversion = \"0.4.0\"\ndescription = \"x\"\n";
    commit(&repo, "metadata.toml", text);
    assert_eq!(
        merges_since_version_change(repo.path()).expect("count merges"),
        2
    );
}

#[test]
fn a_directory_without_history_falls_back_to_the_source_marker() {
    let repo = TempRepo::new("version-empty");
    assert!(matches!(
        merges_since_version_change(repo.path()),
        Err(GitError::Failed { .. } | GitError::NoBase)
    ));
    assert_eq!(build_version(repo.path(), "0.4.0"), "0.4.0+src");
}

#[test]
fn a_repository_that_never_set_the_version_has_no_base() {
    let repo = TempRepo::new("version-no-base");
    commit(&repo, "a.txt", "a");
    assert!(matches!(
        merges_since_version_change(repo.path()),
        Err(GitError::NoBase)
    ));
}

#[test]
fn the_watched_files_include_head_and_the_metadata() {
    let repo = TempRepo::new("version-watched");
    set_version(&repo, "0.4.0");
    let files = watched_files(repo.path());
    assert!(files.iter().any(|file| file.ends_with("HEAD")), "{files:?}");
    assert!(
        files.iter().any(|file| file.ends_with("metadata.toml")),
        "{files:?}"
    );
}

#[test]
fn a_shallow_clone_falls_back_to_the_source_marker() {
    let origin = TempRepo::new("version-shallow-origin");
    set_version(&origin, "0.4.0");
    commit(&origin, "a.txt", "a");
    commit(&origin, "b.txt", "b");
    let target = TempDir::new("version-shallow-target");
    let url = format!("file://{}", origin.path().display()).replace('\\', "/");
    run_git(
        target.path(),
        &[
            "-c",
            "protocol.file.allow=always",
            "clone",
            "-q",
            "--depth",
            "1",
            &url,
            "shallow",
        ],
    );
    let shallow = target.path().join("shallow");
    assert!(matches!(
        merges_since_version_change(&shallow),
        Err(GitError::Shallow)
    ));
    assert_eq!(build_version(&shallow, "0.4.0"), "0.4.0+src");
}
