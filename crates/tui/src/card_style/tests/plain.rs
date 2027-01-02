//! Checks for `assets/cards/seasons/plain.toml` against `assets/cards/codepoints.toml`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use ratatui::text::Span;
use serde::Deserialize;

use super::embedded;
use crate::settings::GlyphMode;
use crate::wgl4::is_wgl4;

const EXISTING_BACKS: &[&str] = &[
    "carnival",
    "lattice",
    "ornament",
    "snowman",
    "valentines-day",
];
const SUIT_SYMBOLS: &[char] = &['♠', '♣', '♥', '♦', '◊', '♤', '♧', '♡', '♢'];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlainFile {
    pictures: BTreeMap<String, PlainDrawing>,
    backs: BTreeMap<String, PlainBack>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlainDrawing {
    unicode: String,
    ascii: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlainBack {
    tile: PlainDrawing,
    mosaic: PlainMosaic,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlainMosaic {
    unicode: [String; 2],
    ascii: [String; 2],
}

#[derive(Deserialize)]
struct Registry {
    glyphs: BTreeMap<String, String>,
}

fn load_plain() -> PlainFile {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/cards/seasons/plain.toml");
    let text = fs::read_to_string(&path).expect("plain.toml must be readable");
    toml::from_str(&text).expect("plain.toml must parse")
}

fn load_registry() -> Registry {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/cards/codepoints.toml");
    let text = fs::read_to_string(&path).expect("codepoints.toml must be readable");
    toml::from_str(&text).expect("codepoints.toml must parse")
}

fn expected_keys(registry: &Registry) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut pictures = BTreeSet::new();
    let mut backs = BTreeSet::new();
    for key in registry.glyphs.keys() {
        if let Some(stem) = key.strip_suffix("-l")
            && stem.starts_with("seasons/")
        {
            pictures.insert(stem.to_owned());
        } else if let Some(stem) = key.strip_suffix("/tile")
            && let Some(id) = stem.strip_prefix("backs/")
            && !EXISTING_BACKS.contains(&id)
        {
            backs.insert(stem.to_owned());
        }
    }
    (pictures, backs)
}

fn check_unicode_char(key: &str, ch: char) {
    assert!(
        is_wgl4(ch) && !ch.is_control() && !matches!(ch, '\u{00A0}' | '\u{00AD}'),
        "{key}: U+{:04X} ({ch:?}) is not printable WGL4",
        u32::from(ch)
    );
    assert!(
        !(0xE000..=0xF8FF).contains(&u32::from(ch)),
        "{key}: U+{:04X} is in the Private Use Area",
        u32::from(ch)
    );
    let text = ch.to_string();
    assert_eq!(
        Span::raw(text.as_str()).width(),
        1,
        "{key}: U+{:04X} ({ch:?}) does not have width 1",
        u32::from(ch)
    );
}

fn check_unicode(key: &str, text: &str, width: usize) {
    assert_eq!(text.chars().count(), width, "{key}: expected {width} chars");
    assert_eq!(
        Span::raw(text).width(),
        width,
        "{key}: expected width {width}"
    );
    assert!(!text.trim().is_empty(), "{key}: drawing is only spaces");
    text.chars().for_each(|ch| check_unicode_char(key, ch));
}

fn check_ascii(key: &str, text: &str, width: usize) {
    assert_eq!(text.chars().count(), width, "{key}: expected {width} chars");
    assert_eq!(
        Span::raw(text).width(),
        width,
        "{key}: expected width {width}"
    );
    assert!(!text.trim().is_empty(), "{key}: drawing is only spaces");
    for ch in text.chars() {
        assert!(
            matches!(u32::from(ch), 0x20..=0x7E),
            "{key}: {ch:?} is not printable ASCII or space"
        );
    }
}

fn check_no_suits(key: &str, text: &str) {
    for ch in text.chars() {
        assert!(
            !SUIT_SYMBOLS.contains(&ch),
            "{key}: contains suit symbol {ch:?}"
        );
    }
}

fn season_of(key: &str) -> &str {
    key.split('/')
        .nth(1)
        .expect("season picture key has three segments")
}

#[test]
fn plain_season_drawings_match_codepoints_keys() {
    let plain = load_plain();
    let registry = load_registry();
    let (expected_pics, expected_backs) = expected_keys(&registry);
    let actual_pics: BTreeSet<String> = plain.pictures.keys().cloned().collect();
    let actual_backs: BTreeSet<String> = plain.backs.keys().cloned().collect();

    let missing_pics: Vec<&String> = expected_pics.difference(&actual_pics).collect();
    let extra_pics: Vec<&String> = actual_pics.difference(&expected_pics).collect();
    let missing_backs: Vec<&String> = expected_backs.difference(&actual_backs).collect();
    let extra_backs: Vec<&String> = actual_backs.difference(&expected_backs).collect();

    assert!(
        missing_pics.is_empty(),
        "missing pictures: {missing_pics:?}"
    );
    assert!(extra_pics.is_empty(), "extra pictures: {extra_pics:?}");
    assert!(missing_backs.is_empty(), "missing backs: {missing_backs:?}");
    assert!(extra_backs.is_empty(), "extra backs: {extra_backs:?}");
    assert_eq!(actual_pics.len(), 81);
    assert_eq!(actual_backs.len(), 22);
}

#[test]
fn plain_season_drawings_satisfy_width_and_character_sets() {
    let plain = load_plain();
    for (key, drawing) in &plain.pictures {
        check_unicode(key, &drawing.unicode, 2);
        check_ascii(key, &drawing.ascii, 2);
    }
    for (key, back) in &plain.backs {
        let tile = format!("{key}.tile");
        check_unicode(&tile, &back.tile.unicode, 1);
        check_ascii(&tile, &back.tile.ascii, 1);
        check_no_suits(&tile, &back.tile.unicode);
        for (row, text) in back.mosaic.unicode.iter().enumerate() {
            let label = format!("{key}.mosaic.unicode[{row}]");
            check_unicode(&label, text, 2);
            check_no_suits(&label, text);
        }
        for (row, text) in back.mosaic.ascii.iter().enumerate() {
            check_ascii(&format!("{key}.mosaic.ascii[{row}]"), text, 2);
        }
    }
}

/// On Valentine's Day a heart that looks like the sign of hearts could be read as a card.
#[test]
fn no_drawing_of_valentines_day_holds_the_sign_of_a_suit() {
    let plain = load_plain();
    let pictures: Vec<(&String, &PlainDrawing)> = plain
        .pictures
        .iter()
        .filter(|(key, _)| season_of(key) == "valentines-day")
        .collect();
    assert_eq!(pictures.len(), 4);
    for (key, drawing) in pictures {
        check_no_suits(key, &drawing.unicode);
        check_no_suits(key, &drawing.ascii);
    }
    let styles = embedded().styles;
    let back = styles
        .backs()
        .iter()
        .find(|back| back.id == "valentines-day")
        .expect("the back of the season is embedded");
    for mode in [GlyphMode::Font, GlyphMode::Unicode, GlyphMode::Ascii] {
        check_no_suits(&back.id, back.tile(mode));
        for row in back.mosaic_rows(mode) {
            check_no_suits(&back.id, &row);
        }
    }
}

#[test]
fn plain_season_pictures_differ_within_each_season() {
    let plain = load_plain();
    let mut unicode_seen: BTreeMap<(&str, &str), &str> = BTreeMap::new();
    let mut ascii_seen: BTreeMap<(&str, &str), &str> = BTreeMap::new();
    for (key, drawing) in &plain.pictures {
        let season = season_of(key);
        let prev_u = unicode_seen.insert((season, &drawing.unicode), key);
        assert_eq!(
            prev_u, None,
            "{key} shares unicode {:?} with {prev_u:?}",
            drawing.unicode
        );
        let prev_a = ascii_seen.insert((season, &drawing.ascii), key);
        assert_eq!(
            prev_a, None,
            "{key} shares ascii {:?} with {prev_a:?}",
            drawing.ascii
        );
    }
}
