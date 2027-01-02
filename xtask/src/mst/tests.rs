mod credits;
mod fixtures;
mod piece_id;
mod pieces;
mod render;
mod render_errors;

use std::fs;
use std::path::Path;

use crate::check::workspace_root;
use crate::test_support::TempDir;

use super::fmt::fmt_at;
use super::manifest::sha512_hex;
use super::pipeline::{build_at, check_at};
use fixtures::{EFFECT_SHEET, MUSIC_SHEET, WIN_SHEET};

fn write_file(root: &Path, rel: &str, contents: &[u8]) {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, contents).unwrap();
}

fn setup_fixture_tree(label: &str) -> TempDir {
    let dir = TempDir::new(label);
    write_file(
        dir.path(),
        "assets/audio/music/waltz.mst",
        MUSIC_SHEET.as_bytes(),
    );
    write_file(
        dir.path(),
        "assets/audio/win/fanfare.mst",
        WIN_SHEET.as_bytes(),
    );
    write_file(
        dir.path(),
        "assets/audio/default/card_pick.mst",
        EFFECT_SHEET.as_bytes(),
    );
    write_file(
        dir.path(),
        "assets/audio/retro/card_pick.mst",
        EFFECT_SHEET.as_bytes(),
    );
    let built = build_at(dir.path()).unwrap();
    assert!(
        built.diagnostics.is_empty(),
        "unexpected build diagnostics: {:?}",
        built.diagnostics
    );
    dir
}

fn diag_texts(root: &Path) -> Vec<String> {
    check_at(root)
        .unwrap()
        .into_iter()
        .map(|d| d.to_string())
        .collect()
}

#[test]
fn an_empty_tree_builds_a_version_only_manifest() {
    let empty = TempDir::new("mst-empty");
    fs::create_dir_all(empty.path().join("assets/audio")).unwrap();

    let built = build_at(empty.path()).unwrap();

    assert!(built.diagnostics.is_empty());
    assert_eq!(
        fs::read_to_string(empty.path().join("assets/audio/manifest.toml")).unwrap(),
        "version = 1\n"
    );
}

#[test]
fn a_built_empty_tree_passes_check() {
    let empty = TempDir::new("mst-empty-built");
    fs::create_dir_all(empty.path().join("assets/audio")).unwrap();
    build_at(empty.path()).unwrap();

    let diagnostics = check_at(empty.path()).unwrap();

    assert!(diagnostics.is_empty());
}

#[test]
fn gate_the_real_repository_passes_check() {
    let repo = workspace_root().unwrap();

    let diagnostics = check_at(&repo).unwrap();

    assert!(
        diagnostics.is_empty(),
        "real repository tree failed check: {diagnostics:?}"
    );
}

#[test]
fn build_manifest_equals_the_expected_text() {
    let dir = setup_fixture_tree("mst-manifest");

    let waltz_hash =
        sha512_hex(&fs::read(dir.path().join("assets/audio/music/waltz.mid")).unwrap());
    let fanfare_hash =
        sha512_hex(&fs::read(dir.path().join("assets/audio/win/fanfare.mid")).unwrap());
    let default_pick_hash =
        sha512_hex(&fs::read(dir.path().join("assets/audio/default/card_pick.mid")).unwrap());
    let retro_pick_hash =
        sha512_hex(&fs::read(dir.path().join("assets/audio/retro/card_pick.mid")).unwrap());

    let expected = format!(
        "\
version = 1

[[sound]]
id = \"waltz\"
kind = \"music\"
title = \"Fixture Waltz\"
tags = [\"in-game\", \"jazz\"]
file = \"music/waltz.mid\"
sha512 = \"{waltz_hash}\"

[[sound]]
id = \"fanfare\"
kind = \"win\"
title = \"Fixture Fanfare\"
tags = [\"drums\"]
file = \"win/fanfare.mid\"
sha512 = \"{fanfare_hash}\"

[[sound]]
id = \"card_pick\"
style = \"default\"
kind = \"effect\"
title = \"Card Pick\"
tags = [\"board\", \"move\"]
file = \"default/card_pick.mid\"
sha512 = \"{default_pick_hash}\"

[[sound]]
id = \"card_pick\"
style = \"retro\"
kind = \"effect\"
title = \"Card Pick\"
tags = [\"board\", \"move\"]
file = \"retro/card_pick.mid\"
sha512 = \"{retro_pick_hash}\"
"
    );

    let actual = fs::read_to_string(dir.path().join("assets/audio/manifest.toml")).unwrap();

    assert_eq!(actual, expected);
}

#[test]
fn a_second_build_writes_nothing_and_leaves_the_manifest_unchanged() {
    let dir = setup_fixture_tree("mst-manifest-second-build");
    let manifest_path = dir.path().join("assets/audio/manifest.toml");
    let before = fs::read_to_string(&manifest_path).unwrap();

    let second = build_at(dir.path()).unwrap();

    assert!(second.diagnostics.is_empty());
    assert_eq!(second.written_files, 0);
    assert_eq!(fs::read_to_string(&manifest_path).unwrap(), before);
}

#[test]
fn a_crlf_manifest_is_not_rewritten_when_nothing_changed() {
    let dir = setup_fixture_tree("mst-manifest-crlf-unchanged");
    let manifest_path = dir.path().join("assets/audio/manifest.toml");
    let crlf = fs::read_to_string(&manifest_path)
        .unwrap()
        .replace('\n', "\r\n");
    fs::write(&manifest_path, &crlf).unwrap();

    let rebuilt = build_at(dir.path()).unwrap();

    assert!(rebuilt.diagnostics.is_empty());
    assert_eq!(rebuilt.written_files, 0);
    assert_eq!(fs::read_to_string(&manifest_path).unwrap(), crlf);
}

#[test]
fn a_crlf_manifest_keeps_crlf_when_content_changes() {
    let dir = setup_fixture_tree("mst-manifest-crlf-changed");
    let manifest_path = dir.path().join("assets/audio/manifest.toml");
    let original = fs::read_to_string(&manifest_path).unwrap();
    let stale_crlf = original
        .replace("Fixture Waltz", "Old Title")
        .replace('\n', "\r\n");
    fs::write(&manifest_path, &stale_crlf).unwrap();

    let rebuilt = build_at(dir.path()).unwrap();

    assert!(rebuilt.diagnostics.is_empty());
    assert_eq!(rebuilt.written_files, 1);
    assert_eq!(
        fs::read_to_string(&manifest_path).unwrap(),
        original.replace('\n', "\r\n")
    );
}

#[test]
fn build_with_one_bad_sheet_writes_nothing() {
    let dir = TempDir::new("mst-bad-build");
    write_file(
        dir.path(),
        "assets/audio/default/card_pick.mst",
        EFFECT_SHEET.as_bytes(),
    );
    write_file(
        dir.path(),
        "assets/audio/retro/broken.mst",
        b"mst 1\ntitle \"Broken\"\nkind effect\ntags board\ntempo 999\nparts blip\nblip E5:16\n",
    );

    let outcome = build_at(dir.path()).unwrap();

    assert!(!outcome.diagnostics.is_empty());
    assert_eq!(outcome.written_files, 0);
    assert!(
        !dir.path()
            .join("assets/audio/default/card_pick.mid")
            .exists()
    );
    assert!(!dir.path().join("assets/audio/retro/broken.mid").exists());
    assert!(!dir.path().join("assets/audio/manifest.toml").exists());
}

#[test]
fn changed_sheet_fails_naming_the_mid() {
    let dir = setup_fixture_tree("mst-changed-sheet");
    let modified_effect = EFFECT_SHEET.replace("blip E5:16", "blip G5:16");
    write_file(
        dir.path(),
        "assets/audio/default/card_pick.mst",
        modified_effect.as_bytes(),
    );

    let diags = diag_texts(dir.path());

    assert!(
        diags
            .iter()
            .any(|d| d.contains("assets/audio/default/card_pick.mid")),
        "expected changed sheet diagnostic naming mid, got: {diags:?}"
    );
}

#[test]
fn changed_mid_bytes_fail_naming_the_mid() {
    let dir = setup_fixture_tree("mst-changed-mid");
    let mid_path = dir.path().join("assets/audio/retro/card_pick.mid");
    let mut mid_bytes = fs::read(&mid_path).unwrap();
    mid_bytes[0] ^= 0xff;
    fs::write(&mid_path, mid_bytes).unwrap();

    let diags = diag_texts(dir.path());

    assert!(
        diags
            .iter()
            .any(|d| d.contains("assets/audio/retro/card_pick.mid")),
        "expected changed mid diagnostic, got: {diags:?}"
    );
}

#[test]
fn changed_manifest_hash_fails_naming_manifest_and_entry() {
    let dir = setup_fixture_tree("mst-changed-hash");
    let manifest_path = dir.path().join("assets/audio/manifest.toml");
    let manifest_text = fs::read_to_string(&manifest_path).unwrap();
    let target_hash =
        sha512_hex(&fs::read(dir.path().join("assets/audio/win/fanfare.mid")).unwrap());
    let wrong_hash = format!("0{}", &target_hash[1..]);
    fs::write(
        &manifest_path,
        manifest_text.replace(&target_hash, &wrong_hash),
    )
    .unwrap();

    let diags = diag_texts(dir.path());

    assert!(
        diags
            .iter()
            .any(|d| d.contains("assets/audio/manifest.toml") && d.contains("win/fanfare.mid")),
        "expected changed hash diagnostic, got: {diags:?}"
    );
}

#[test]
fn changed_manifest_title_fails_naming_manifest_and_entry() {
    let dir = setup_fixture_tree("mst-changed-title");
    let manifest_path = dir.path().join("assets/audio/manifest.toml");
    let manifest_text = fs::read_to_string(&manifest_path).unwrap();
    fs::write(
        &manifest_path,
        manifest_text.replace("Fixture Waltz", "Wrong Title"),
    )
    .unwrap();

    let diags = diag_texts(dir.path());

    assert!(
        diags
            .iter()
            .any(|d| d.contains("assets/audio/manifest.toml") && d.contains("music/waltz.mid")),
        "expected changed title diagnostic, got: {diags:?}"
    );
}

#[test]
fn a_mid_whose_sheet_was_removed_fails_naming_the_mid() {
    let dir = setup_fixture_tree("mst-orphan-mid-in-manifest");
    fs::remove_file(dir.path().join("assets/audio/win/fanfare.mst")).unwrap();

    let diags = diag_texts(dir.path());

    assert!(
        diags
            .iter()
            .any(|d| d.contains("assets/audio/win/fanfare.mid")),
        "expected orphan mid in manifest diagnostic, got: {diags:?}"
    );
}

#[test]
fn a_sheet_whose_mid_was_removed_fails_naming_the_sheet() {
    let dir = setup_fixture_tree("mst-orphan-missing-mid");
    fs::remove_file(dir.path().join("assets/audio/default/card_pick.mid")).unwrap();

    let diags = diag_texts(dir.path());

    assert!(
        diags
            .iter()
            .any(|d| d.contains("assets/audio/default/card_pick.mst")),
        "expected sheet missing mid diagnostic, got: {diags:?}"
    );
}

#[test]
fn a_manifest_entry_whose_sheet_and_mid_were_removed_fails_naming_the_entry() {
    let dir = setup_fixture_tree("mst-orphan-manifest-entry");
    fs::remove_file(dir.path().join("assets/audio/retro/card_pick.mst")).unwrap();
    fs::remove_file(dir.path().join("assets/audio/retro/card_pick.mid")).unwrap();

    let diags = diag_texts(dir.path());

    assert!(
        diags
            .iter()
            .any(|d| d.contains("assets/audio/manifest.toml") && d.contains("retro/card_pick.mid")),
        "expected orphan manifest entry diagnostic, got: {diags:?}"
    );
}

const UNFORMATTED_SHEET: &str = "\
mst 1
kind effect
title \"Card Pick\"
tempo 120
tags board move
parts blip

blip   E5:16
";

const MST_REL: &str = "assets/audio/default/card_pick.mst";

fn sheet_dir(label: &str, contents: &[u8]) -> TempDir {
    let dir = TempDir::new(label);
    write_file(dir.path(), MST_REL, contents);
    dir
}

#[test]
fn check_mode_reports_an_unformatted_sheet_without_writing_it() {
    let dir = sheet_dir("mst-fmt-check", UNFORMATTED_SHEET.as_bytes());

    let check_outcome = fmt_at(dir.path(), true).unwrap();

    assert!(check_outcome.diagnostics.is_empty());
    assert_eq!(check_outcome.unformatted, vec![MST_REL.to_owned()]);
    assert_eq!(
        fs::read_to_string(dir.path().join(MST_REL)).unwrap(),
        UNFORMATTED_SHEET
    );
}

#[test]
fn repair_mode_rewrites_an_unformatted_sheet_to_the_canonical_text() {
    let dir = sheet_dir("mst-fmt-repair", UNFORMATTED_SHEET.as_bytes());

    let fmt_outcome = fmt_at(dir.path(), false).unwrap();

    assert!(fmt_outcome.diagnostics.is_empty());
    assert_eq!(fmt_outcome.unformatted, vec![MST_REL.to_owned()]);
    assert_eq!(
        fs::read_to_string(dir.path().join(MST_REL)).unwrap(),
        EFFECT_SHEET
    );
}

#[test]
fn check_mode_reports_a_crlf_sheet_as_unformatted() {
    let crlf = EFFECT_SHEET.replace('\n', "\r\n");
    let dir = sheet_dir("mst-fmt-crlf-check", crlf.as_bytes());

    let crlf_check = fmt_at(dir.path(), true).unwrap();

    assert_eq!(crlf_check.unformatted, vec![MST_REL.to_owned()]);
}

#[test]
fn repair_mode_rewrites_a_crlf_sheet_with_lf() {
    let crlf = EFFECT_SHEET.replace('\n', "\r\n");
    let dir = sheet_dir("mst-fmt-crlf-repair", crlf.as_bytes());

    let crlf_fmt = fmt_at(dir.path(), false).unwrap();

    assert_eq!(crlf_fmt.unformatted, vec![MST_REL.to_owned()]);
    assert_eq!(
        fs::read_to_string(dir.path().join(MST_REL)).unwrap(),
        EFFECT_SHEET
    );
}

#[test]
fn a_repaired_crlf_sheet_passes_the_following_check() {
    let crlf = EFFECT_SHEET.replace('\n', "\r\n");
    let dir = sheet_dir("mst-fmt-repaired-check", crlf.as_bytes());
    fmt_at(dir.path(), false).unwrap();

    let following = fmt_at(dir.path(), true).unwrap();

    assert!(following.unformatted.is_empty());
}

#[test]
fn untracked_midi_fails() {
    let dir = setup_fixture_tree("mst-untracked-midi");
    write_file(dir.path(), "assets/audio/default/stray.mid", b"MThd");

    let diags = diag_texts(dir.path());
    assert!(
        diags
            .iter()
            .any(|d| d.contains("assets/audio/default/stray.mid")),
        "expected untracked MIDI diagnostic, got: {diags:?}"
    );
}

#[test]
fn a_music_sheet_below_the_duration_range_fails_and_nothing_is_written() {
    let short_music = "\
mst 1
title \"Short\"
description \"A short fixture tune that only the build tests read.\"
kind music
tags in-game calm
tempo 120
time 4/4
parts lead
order main

section main
lead | C4:1 |
";
    let dir = TempDir::new("mst-broken-rule");
    write_file(
        dir.path(),
        "assets/audio/music/custom.mst",
        short_music.as_bytes(),
    );
    let outcome = build_at(dir.path()).unwrap();

    let texts: Vec<String> = outcome
        .diagnostics
        .iter()
        .map(ToString::to_string)
        .collect();
    assert!(
        texts
            .iter()
            .any(|d| d.contains("assets/audio/music/custom.mst")
                && d.contains("duration 2 s is out of range for `music`, expected 60..=120 s")),
        "expected duration diagnostic, got: {texts:?}"
    );
    assert_eq!(outcome.written_files, 0);
}

fn duplicate_description_dir(label: &str) -> TempDir {
    let dir = TempDir::new(label);
    write_file(
        dir.path(),
        "assets/audio/music/first.mst",
        MUSIC_SHEET.as_bytes(),
    );
    write_file(
        dir.path(),
        "assets/audio/music/second.mst",
        MUSIC_SHEET.as_bytes(),
    );
    dir
}

#[test]
fn two_sheets_with_the_same_description_fail_the_build_and_write_nothing() {
    let dir = duplicate_description_dir("mst-duplicate-description-build");

    let built = build_at(dir.path()).unwrap();

    let build_texts: Vec<String> = built.diagnostics.iter().map(ToString::to_string).collect();
    assert!(
        build_texts.iter().any(|d| d.contains("first.mst")
            && d.contains("description is the same as")
            && d.contains("second.mst")),
        "expected duplicate description diagnostic, got: {build_texts:?}"
    );
    assert_eq!(built.written_files, 0);
}

#[test]
fn two_sheets_with_the_same_description_fail_the_check() {
    let dir = duplicate_description_dir("mst-duplicate-description-check");

    let check_texts = diag_texts(dir.path());

    assert!(
        check_texts
            .iter()
            .any(|d| d.contains("second.mst") && d.contains("description is the same as")),
        "expected duplicate description diagnostic, got: {check_texts:?}"
    );
}

#[test]
fn a_music_sheet_with_a_one_digit_id_fails_the_check_and_shows_the_three_digit_form() {
    let dir = TempDir::new("mst-piece-id-check");
    write_file(
        dir.path(),
        "assets/audio/music/menu_2.mst",
        MUSIC_SHEET.as_bytes(),
    );

    let check_texts = diag_texts(dir.path());

    assert!(
        check_texts
            .iter()
            .any(|d| { d.contains("assets/audio/music/menu_2.mst") && d.contains("menu_002") }),
        "expected numbered-series id diagnostic, got: {check_texts:?}"
    );
}
