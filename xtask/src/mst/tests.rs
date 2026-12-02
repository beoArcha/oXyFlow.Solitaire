mod fixtures;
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
fn empty_tree_and_real_repo_pass_check() {
    let empty = TempDir::new("mst-empty");
    fs::create_dir_all(empty.path().join("assets/audio")).unwrap();
    let built = build_at(empty.path()).unwrap();
    assert!(built.diagnostics.is_empty());
    assert_eq!(
        fs::read_to_string(empty.path().join("assets/audio/manifest.toml")).unwrap(),
        "version = 1\n"
    );
    assert!(check_at(empty.path()).unwrap().is_empty());

    let repo = workspace_root().unwrap();
    assert!(
        check_at(&repo).unwrap().is_empty(),
        "real repository tree failed check: {:?}",
        check_at(&repo).unwrap()
    );
}

#[test]
fn build_manifest_equals_expected_text_and_is_idempotent() {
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

    let second = build_at(dir.path()).unwrap();
    assert!(second.diagnostics.is_empty());
    assert_eq!(second.written_files, 0);
    assert_eq!(
        fs::read_to_string(dir.path().join("assets/audio/manifest.toml")).unwrap(),
        expected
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
fn changed_sheet_mid_hash_and_title_fail_naming_files() {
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
fn each_kind_of_orphan_fails_naming_file() {
    let dir = setup_fixture_tree("mst-orphan-mid-in-manifest");
    fs::remove_file(dir.path().join("assets/audio/win/fanfare.mst")).unwrap();
    let diags = diag_texts(dir.path());
    assert!(
        diags
            .iter()
            .any(|d| d.contains("assets/audio/win/fanfare.mid")),
        "expected orphan mid in manifest diagnostic, got: {diags:?}"
    );

    let dir = setup_fixture_tree("mst-orphan-missing-mid");
    fs::remove_file(dir.path().join("assets/audio/default/card_pick.mid")).unwrap();
    let diags = diag_texts(dir.path());
    assert!(
        diags
            .iter()
            .any(|d| d.contains("assets/audio/default/card_pick.mst")),
        "expected sheet missing mid diagnostic, got: {diags:?}"
    );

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

#[test]
fn fmt_check_and_repair_including_crlf() {
    let dir = TempDir::new("mst-fmt");
    let unformatted = "\
mst 1
kind effect
title \"Card Pick\"
tempo 120
tags board move
parts blip

blip   E5:16
";
    let mst_rel = "assets/audio/default/card_pick.mst";
    write_file(dir.path(), mst_rel, unformatted.as_bytes());

    let check_outcome = fmt_at(dir.path(), true).unwrap();
    assert!(check_outcome.diagnostics.is_empty());
    assert_eq!(check_outcome.unformatted, vec![mst_rel.to_owned()]);
    assert_eq!(
        fs::read_to_string(dir.path().join(mst_rel)).unwrap(),
        unformatted
    );

    let fmt_outcome = fmt_at(dir.path(), false).unwrap();
    assert!(fmt_outcome.diagnostics.is_empty());
    assert_eq!(fmt_outcome.unformatted, vec![mst_rel.to_owned()]);
    assert_eq!(
        fs::read_to_string(dir.path().join(mst_rel)).unwrap(),
        EFFECT_SHEET
    );

    let crlf = EFFECT_SHEET.replace('\n', "\r\n");
    write_file(dir.path(), mst_rel, crlf.as_bytes());
    let crlf_check = fmt_at(dir.path(), true).unwrap();
    assert_eq!(crlf_check.unformatted, vec![mst_rel.to_owned()]);

    let crlf_fmt = fmt_at(dir.path(), false).unwrap();
    assert_eq!(crlf_fmt.unformatted, vec![mst_rel.to_owned()]);
    assert_eq!(
        fs::read_to_string(dir.path().join(mst_rel)).unwrap(),
        EFFECT_SHEET
    );
    assert!(fmt_at(dir.path(), true).unwrap().unformatted.is_empty());
}

#[test]
fn untracked_midi_fails_and_legacy_list_exempts_only_named_sheets() {
    let dir = setup_fixture_tree("mst-untracked-midi");
    write_file(dir.path(), "assets/audio/default/stray.mid", b"MThd");
    let diags = diag_texts(dir.path());
    assert!(
        diags
            .iter()
            .any(|d| d.contains("assets/audio/default/stray.mid")),
        "expected untracked MIDI diagnostic, got: {diags:?}"
    );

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
    let dir = TempDir::new("mst-legacy-scope");
    write_file(
        dir.path(),
        "assets/audio/music/custom.mst",
        short_music.as_bytes(),
    );
    let outcome = build_at(dir.path()).unwrap();
    assert!(
        !outcome.diagnostics.is_empty(),
        "non-legacy short music sheet should fail checker rules"
    );

    let dir = TempDir::new("mst-legacy-allowed");
    write_file(
        dir.path(),
        "assets/audio/music/default.mst",
        short_music.as_bytes(),
    );
    let outcome = build_at(dir.path()).unwrap();
    assert!(
        outcome.diagnostics.is_empty(),
        "legacy sheet should bypass checker rules: {:?}",
        outcome.diagnostics
    );
}

#[test]
fn two_sheets_with_the_same_description_fail_naming_both_files() {
    let dir = TempDir::new("mst-duplicate-description");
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
    let built = build_at(dir.path()).unwrap();
    let build_texts: Vec<String> = built.diagnostics.iter().map(ToString::to_string).collect();
    assert!(
        build_texts.iter().any(|d| d.contains("first.mst")
            && d.contains("description is the same as")
            && d.contains("second.mst")),
        "expected duplicate description diagnostic, got: {build_texts:?}"
    );
    assert_eq!(built.written_files, 0);
    let check_texts = diag_texts(dir.path());
    assert!(
        check_texts
            .iter()
            .any(|d| d.contains("second.mst") && d.contains("description is the same as")),
        "expected duplicate description diagnostic, got: {check_texts:?}"
    );
}
