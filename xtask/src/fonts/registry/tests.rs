//! Tests of the registry file: its rules, and that no assigned code point changes its meaning.

use super::{FontsError, SEASON_CODES, parse_registry};
use std::collections::BTreeMap;
use std::path::Path;

const SEED_REGISTRY: &str = include_str!("../../../../assets/cards/codepoints.toml");

/// Every code point that was ever given out, with the glyph it means. A line may be added and
/// never changed or removed: a font on the computer of a player has the old meaning.
const ASSIGNED: &str = include_str!("../../../tests/fixtures/fonts/assigned.tsv");
const SEASON: &str = "[[season]]\nid = \"easter\"\nfirst = \"E450\"\nlast = \"E45F\"\n";

fn registry_path() -> &'static Path {
    Path::new("codepoints.toml")
}

#[test]
fn test_gate_real_registry_parses_and_keeps_core_keys() {
    let glyphs = parse_registry(registry_path(), SEED_REGISTRY).unwrap();

    assert_eq!(glyphs.get("fronts/international/spade"), Some(&0xE6BC));
    assert_eq!(glyphs.get("fronts/italian/coin"), Some(&0xE6C7));
    assert_eq!(glyphs.get("fronts/international/king"), Some(&0xE6D2));
    assert_eq!(glyphs.get("backs/ornament/mosaic-br"), Some(&0xE6E1));
}

#[test]
fn test_synthetic_registry_counts_its_entries() {
    let text = "[glyphs]\n\"fronts/international/spade\" = \"E6BC\"\n\"fronts/international/heart\" = \"E6BD\"\n";

    let glyphs = parse_registry(registry_path(), text).unwrap();

    assert_eq!(glyphs.len(), 2);
}

#[test]
fn test_registry_rejects_code_point_outside_range() {
    let text = "[glyphs]\n\"fronts/international/spade\" = \"E6BB\"\n";
    assert!(rejection(text).contains("U+E6BC–U+E6FF"));
    let plane16 = "[glyphs]\n\"fronts/international/spade\" = \"10E6C0\"\n";
    assert!(rejection(plane16).contains("fronts/international/spade"));
}

#[test]
fn test_registry_rejects_duplicate_code_point() {
    let text = "[glyphs]\n\"fronts/international/spade\" = \"E6BC\"\n\"fronts/international/heart\" = \"E6BC\"\n";
    let reason = rejection(text);
    assert!(reason.contains("both use U+E6BC"), "{reason}");
}

#[test]
fn test_registry_rejects_bad_key() {
    let text = "[glyphs]\n\"fronts/International/spade\" = \"E6BC\"\n";
    assert!(rejection(text).contains("fronts/International/spade"));
    let wrong_group = "[glyphs]\n\"tiles/international/spade\" = \"E6BC\"\n";
    assert!(rejection(wrong_group).contains("tiles/international/spade"));
}

#[test]
fn test_registry_needs_glyphs_table_and_valid_reserved_ranges() {
    assert!(rejection("title = \"x\"\n").contains("[glyphs]"));
    let reversed = "[glyphs]\n\"backs/lattice/tile\" = \"E6D8\"\n\n[[reserved]]\nfirst = \"E6FF\"\nlast = \"E6E0\"\n";
    assert!(rejection(reversed).contains("[[reserved]]"));
}

#[test]
fn test_every_assigned_code_point_keeps_its_meaning() {
    let glyphs = parse_registry(registry_path(), SEED_REGISTRY).unwrap();
    let registry: BTreeMap<String, &str> = glyphs
        .iter()
        .map(|(key, code)| (format!("{code:04X}"), key.as_str()))
        .collect();
    let assigned: BTreeMap<String, &str> = ASSIGNED
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(code, key)| (code.to_owned(), key))
        .collect();
    assert_eq!(assigned.len(), ASSIGNED.lines().count());
    for (code, key) in &assigned {
        assert_eq!(
            registry.get(code),
            Some(key),
            "U+{code} changed its meaning"
        );
    }
    for (code, key) in &registry {
        assert!(
            assigned.contains_key(code),
            "add `{key}`, U+{code}, to tests/fixtures/fonts/assigned.tsv"
        );
    }
}

#[test]
fn test_every_season_has_a_block_and_a_card_back() {
    let glyphs = parse_registry(registry_path(), SEED_REGISTRY).unwrap();
    let table: toml::Table = SEED_REGISTRY.parse().unwrap();
    let seasons = table["season"].as_array().unwrap();
    assert_eq!(seasons.len(), 25);
    for season in seasons {
        let id = season["id"].as_str().unwrap();
        let pictures = format!("seasons/{id}/");
        assert!(glyphs.keys().any(|key| key.starts_with(&pictures)), "{id}");
        let back = if id == "winter-holidays" {
            "snowman"
        } else {
            id
        };
        assert!(glyphs.contains_key(&format!("backs/{back}/tile")), "{id}");
    }
    assert!(
        glyphs
            .values()
            .filter(|code| SEASON_CODES.contains(*code))
            .count()
            > 200
    );
}

#[test]
fn test_season_glyph_must_lie_in_the_block_of_its_season() {
    let good = format!(
        "[glyphs]\n\"seasons/easter/bunny-l\" = \"E450\"\n\"seasons/easter/bunny-r\" = \"E451\"\n\
         \"backs/easter/tile\" = \"E45B\"\n{SEASON}"
    );
    assert_eq!(parse_registry(registry_path(), &good).unwrap().len(), 3);
    for (key, code) in [
        ("backs/easter/tile", "E460"),
        ("backs/hanami/tile", "E45B"),
        ("fronts/international/spade", "E45B"),
        ("seasons/easter/bunny-l", "E6F0"),
    ] {
        let reason = rejection(&format!("[glyphs]\n\"{key}\" = \"{code}\"\n{SEASON}"));
        assert!(reason.contains("not in the block"), "{key}: {reason}");
    }
}

#[test]
fn test_season_picture_needs_two_neighbouring_halves() {
    for entries in [
        "\"seasons/easter/bunny-l\" = \"E450\"\n",
        "\"seasons/easter/bunny-r\" = \"E451\"\n",
        "\"seasons/easter/bunny\" = \"E450\"\n",
        "\"seasons/easter/bunny-l\" = \"E450\"\n\"seasons/easter/bunny-r\" = \"E452\"\n",
    ] {
        let reason = rejection(&format!("[glyphs]\n{entries}{SEASON}"));
        assert!(reason.contains("both halves"), "{reason}");
    }
}

#[test]
fn test_season_blocks_do_not_overlap_and_stay_in_the_season_range() {
    let twice = SEASON.replace("easter", "hanami").replace("E450", "E45F");
    assert!(rejection(&format!("[glyphs]\n{SEASON}{twice}")).contains("overlaps"));
    let outside = SEASON.replace("E45F", "E6C0");
    assert!(rejection(&format!("[glyphs]\n{outside}")).contains("[[season]]"));
}

fn rejection(text: &str) -> String {
    match parse_registry(registry_path(), text) {
        Err(FontsError::Registry { reason, .. }) => reason,
        other => panic!("expected a registry error, got {other:?}"),
    }
}
