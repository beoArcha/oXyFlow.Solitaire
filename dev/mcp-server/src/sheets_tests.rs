//! Tests of the audio manifest, the music sheets and the format explanation.

use std::fs;
use std::path::{Path, PathBuf};

use crate::sheets::{
    AUDIO_DIR_REL, FORMAT_DOC_REL, MANIFEST_REL, SHEET_EXTENSION, SheetError, read_format_doc,
    read_pieces, read_sheet,
};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

struct ManifestEntry {
    id: String,
    kind: String,
    title: String,
    tags: Vec<String>,
    style: Option<String>,
    file: String,
}

fn manifest_entries() -> Vec<ManifestEntry> {
    let text = fs::read_to_string(repo_root().join(MANIFEST_REL)).unwrap();
    let value: toml::Value = toml::from_str(&text).unwrap();
    value["sound"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| ManifestEntry {
            id: entry["id"].as_str().unwrap().to_owned(),
            kind: entry["kind"].as_str().unwrap().to_owned(),
            title: entry["title"].as_str().unwrap().to_owned(),
            tags: entry["tags"]
                .as_array()
                .unwrap()
                .iter()
                .map(|tag| tag.as_str().unwrap().to_owned())
                .collect(),
            style: entry
                .get("style")
                .and_then(toml::Value::as_str)
                .map(str::to_owned),
            file: entry["file"].as_str().unwrap().to_owned(),
        })
        .collect()
}

#[test]
fn the_listed_pieces_equal_the_manifest() {
    let expected = manifest_entries();
    let listed = read_pieces(&repo_root()).unwrap();
    assert_eq!(listed.len(), expected.len());
    for (piece, entry) in listed.iter().zip(&expected) {
        assert_eq!(piece.id, entry.id);
        assert_eq!(piece.kind, entry.kind);
        assert_eq!(piece.title, entry.title);
        assert_eq!(piece.tags, entry.tags);
        assert_eq!(piece.style, entry.style);
    }
}

#[test]
fn every_manifest_entry_gives_its_sheet() {
    let root = repo_root();
    for entry in manifest_entries() {
        let source = read_sheet(&root, &entry.id, entry.style.as_deref())
            .unwrap_or_else(|err| panic!("{}: {err}", entry.id));
        let sheet_rel = Path::new(&entry.file).with_extension(SHEET_EXTENSION);
        let expected = fs::read_to_string(root.join(AUDIO_DIR_REL).join(sheet_rel)).unwrap();
        assert_eq!(source.text, expected, "{}", entry.id);
        assert_eq!(source.piece.id, entry.id);
        assert_eq!(source.piece.kind, entry.kind);
        assert_eq!(source.piece.title, entry.title);
        assert_eq!(source.piece.tags, entry.tags);
        assert_eq!(source.piece.style, entry.style);
        assert!(!source.text.is_empty(), "{}", entry.id);
    }
}

#[test]
fn an_effect_sheet_is_chosen_by_style_and_the_first_entry_by_default() {
    let root = repo_root();
    let default = read_sheet(&root, "card_flip", None).unwrap();
    let retro = read_sheet(&root, "card_flip", Some("retro")).unwrap();
    assert_eq!(default.piece.style.as_deref(), Some("default"));
    assert_eq!(retro.piece.style.as_deref(), Some("retro"));
    assert_ne!(default.text, retro.text);

    let unknown = read_sheet(&root, "card_flip", Some("nope")).unwrap_err();
    assert!(matches!(unknown, SheetError::UnknownStyle { .. }));
    assert!(unknown.to_string().contains("unknown style `nope`"));
    assert!(unknown.to_string().contains("default, retro"));

    let unstyled = read_sheet(&root, "calm_001", Some("default")).unwrap_err();
    assert!(matches!(unstyled, SheetError::StyleNotUsed { .. }));
    assert!(unstyled.to_string().contains("has no style"));
}

#[test]
fn an_unknown_id_is_refused_with_the_valid_ids() {
    let error = read_sheet(&repo_root(), "no_such_piece", None).unwrap_err();
    assert!(matches!(error, SheetError::UnknownId { .. }));
    let message = error.to_string();
    assert!(
        message.contains("unknown piece `no_such_piece`"),
        "{message}"
    );
    assert!(message.contains("calm_001"), "{message}");
    assert!(message.contains("snowman_bow"), "{message}");
}

#[test]
fn a_path_is_refused_as_an_id() {
    let root = repo_root();
    for id in [
        "../x",
        "..\\x",
        "/etc/passwd",
        "C:\\Windows\\win.ini",
        "assets/audio/music/calm_001.mst",
        "calm_001.mst",
    ] {
        let error = read_sheet(&root, id, None).unwrap_err();
        assert!(matches!(error, SheetError::PathId { .. }), "{id}: {error}");
        let message = error.to_string();
        assert!(message.contains("is a path, not a piece id"), "{message}");
        assert!(message.contains("never a path"), "{message}");
    }
}

#[test]
fn an_entry_without_a_sheet_gets_a_clear_error() {
    let dir = tempfile::tempdir().unwrap();
    let music = dir.path().join("assets").join("audio").join("music");
    fs::create_dir_all(&music).unwrap();
    fs::write(
        dir.path()
            .join("assets")
            .join("audio")
            .join("manifest.toml"),
        r#"version = 1

[[sound]]
id = "ghost"
kind = "music"
title = "Ghost"
tags = ["in-game", "calm"]
file = "music/ghost.mid"
"#,
    )
    .unwrap();

    let error = read_sheet(dir.path(), "ghost", None).unwrap_err();
    assert!(matches!(error, SheetError::MissingSheet { .. }));
    let message = error.to_string();
    assert!(
        message.contains("piece `ghost` has no music sheet"),
        "{message}"
    );
    assert!(
        message.contains("assets/audio/music/ghost.mst"),
        "{message}"
    );
}

#[test]
fn an_invalid_manifest_reports_the_source() {
    let dir = tempfile::tempdir().unwrap();
    let audio = dir.path().join("assets").join("audio");
    fs::create_dir_all(&audio).unwrap();
    fs::write(audio.join("manifest.toml"), "not valid toml = [").unwrap();
    let error = read_pieces(dir.path()).unwrap_err();
    assert!(matches!(error, SheetError::Manifest { .. }));
    assert!(error.to_string().contains("invalid audio manifest"));
}

#[test]
fn the_format_explanation_is_the_architecture_document() {
    let root = repo_root();
    let text = read_format_doc(&root).unwrap();
    let expected = fs::read_to_string(root.join(FORMAT_DOC_REL)).unwrap();
    assert_eq!(text, expected);
    assert!(text.contains("## How to read a sheet"), "missing guide");
    assert!(text.contains("## Grammar"), "missing grammar");
    let guide = text.find("## How to read a sheet").unwrap();
    let grammar = text.find("## Grammar").unwrap();
    assert!(guide < grammar);
}
