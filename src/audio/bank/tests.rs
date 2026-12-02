use std::collections::HashMap;

use oxysol_music::role::Role;
use oxysol_tui::SoundCue;

use super::*;
use crate::audio::test_support::{Item, LEAD_PROGRAM, RATE, kit_toml, smf_bytes};

fn manifest_text() -> String {
    format!(
        "[cues]\ncard_pick = \"pick.mid\"\n\n{}",
        kit_toml(&[("lead", "waveform = \"square\"\n")], &[])
    )
}

fn note_file() -> Vec<u8> {
    smf_bytes(&[
        (0, Item::Program(LEAD_PROGRAM)),
        (0, Item::On(60)),
        (480, Item::Off(60)),
        (0, Item::End),
    ])
}

fn complete_style() -> HashMap<&'static str, Vec<u8>> {
    HashMap::from([
        ("style.toml", manifest_text().into_bytes()),
        ("pick.mid", note_file()),
    ])
}

fn build(files: &HashMap<&'static str, Vec<u8>>) -> Result<Bank, BankError> {
    Bank::build("test", |name| files.get(name).map(Vec::as_slice), RATE)
}

#[test]
fn a_complete_style_builds_cues_at_the_output_rate() {
    let bank = build(&complete_style()).expect("the style is complete");
    let pick = bank.cue(SoundCue::CardPick).expect("card_pick is mapped");
    assert_eq!(pick.sample_rate(), RATE);
    assert!(bank.cue(SoundCue::CardPlace).is_none());
    assert!(bank.kit().role(Role::Lead).unwrap().waveform != Default::default());
}

#[test]
fn an_unknown_style_is_an_error() {
    let result = Bank::load("no-such-style", RATE);
    assert!(
        matches!(result, Err(BankError::UnknownStyle { ref style }) if style == "no-such-style")
    );
}

#[test]
fn a_style_without_manifest_names_style_toml() {
    let result = Bank::build("test", |_| None, RATE);
    assert!(matches!(result, Err(BankError::MissingFile { ref file, .. }) if file == MANIFEST));
}

#[test]
fn a_mapped_file_that_is_not_in_the_folder_is_named() {
    let mut files = complete_style();
    files.remove("pick.mid");
    let result = build(&files);
    assert!(matches!(result, Err(BankError::MissingFile { ref file, .. }) if file == "pick.mid"));
}

#[test]
fn a_malformed_midi_file_is_an_error_not_a_panic() {
    let mut files = complete_style();
    files.insert("pick.mid", b"definitely not midi".to_vec());
    let result = build(&files);
    assert!(matches!(result, Err(BankError::Midi { ref file, .. }) if file == "pick.mid"));
}

#[test]
fn an_invalid_manifest_is_an_error() {
    let mut files = complete_style();
    files.insert(
        "style.toml",
        b"[cues]\nunknown_cue = \"pick.mid\"\n".to_vec(),
    );
    let result = build(&files);
    assert!(matches!(result, Err(BankError::Manifest { .. })));
}

#[test]
fn a_manifest_that_is_not_utf8_is_an_error() {
    let mut files = complete_style();
    files.insert("style.toml", vec![0xff, 0xfe, 0x00]);
    let result = build(&files);
    assert!(matches!(result, Err(BankError::NotUtf8 { .. })));
}

#[test]
fn every_embedded_style_loads_at_the_output_rate() {
    for style in EMBEDDED_STYLES {
        let result = Bank::load(style.id, RATE);
        assert!(result.is_ok(), "sound style {} does not load", style.id);
    }
}

#[test]
fn the_style_list_offers_default_and_retro_with_their_names() {
    let styles = style_list();
    let named = |id: &str, name: &str| StyleInfo {
        id: id.to_owned(),
        name: name.to_owned(),
    };
    assert!(styles.contains(&named("default", "Default")));
    assert!(styles.contains(&named("retro", "Retro")));
}

#[test]
fn a_style_without_a_name_is_listed_by_its_id() {
    let without_name = style_info("custom", Some(manifest_text().as_bytes()));
    assert_eq!(without_name.name, "custom");
    let named = style_info(
        "custom",
        Some(
            b"name = \"Own\"
",
        ),
    );
    assert_eq!(named.name, "Own");
    assert_eq!(style_info("custom", None).name, "custom");
    assert_eq!(style_info("custom", Some(b"name = [")).name, "custom");
}

#[test]
fn the_style_list_excludes_shared_folders_and_lists_styles_only() {
    let ids: Vec<String> = style_list().into_iter().map(|style| style.id).collect();
    assert_eq!(ids, vec!["default".to_owned(), "retro".to_owned()]);
}

#[test]
fn the_embedded_music_catalog_loads_both_moved_loops() {
    let catalog = MusicCatalog::load(RATE).expect("embedded music catalog loads");
    let entries: Vec<(&str, MusicGenre)> = catalog
        .pieces()
        .iter()
        .map(|piece| (piece.id.as_str(), piece.genre))
        .collect();
    assert_eq!(
        entries,
        vec![("default", MusicGenre::Calm), ("retro", MusicGenre::Retro),]
    );
    assert!(
        catalog
            .pieces()
            .iter()
            .all(|piece| piece.sequence.length() > 0)
    );
}

#[test]
fn a_catalog_with_missing_or_malformed_midi_names_the_entry() {
    let manifest = "[[piece]]\nid = \"broken\"\nfile = \"missing.mid\"\ngenre = \"jazz\"\n";
    let missing = MusicCatalog::build(manifest, |_| None, RATE);
    assert!(matches!(
        missing,
        Err(CatalogError::MissingFile { ref id, ref file })
            if id == "broken" && file == "missing.mid"
    ));

    let bad_midi = MusicCatalog::build(manifest, |_| Some(b"not midi"), RATE);
    assert!(matches!(
        bad_midi,
        Err(CatalogError::Midi { ref id, ref file, .. })
            if id == "broken" && file == "missing.mid"
    ));
}

#[test]
fn embedded_win_sounds_load_all_seven_ids_with_placeholder_fallback() {
    use oxysol_tui::CelebrationId;

    let sounds = WinSounds::load(RATE).expect("embedded win sounds load");
    assert!(!sounds.is_empty());
    let placeholder = sounds
        .get(CelebrationId::Fireworks1)
        .expect("placeholder fireworks_1 loads");
    assert!(placeholder.length() > 0);
    for id in CelebrationId::ALL {
        let sequence = sounds.get(id).expect("every id resolves");
        assert_eq!(sequence.sample_rate(), RATE);
        assert!(sequence.length() > 0);
    }
}

#[test]
fn win_sounds_reject_missing_placeholder_or_invalid_midi_and_prefer_specific_files() {
    use oxysol_tui::CelebrationId;

    let missing = WinSounds::build(|_| None, RATE);
    assert!(matches!(
        missing,
        Err(WinSoundsError::MissingPlaceholder { ref file }) if file == "fireworks_1.mid"
    ));

    let bad = WinSounds::build(|_| Some(b"not midi"), RATE);
    assert!(matches!(
        bad,
        Err(WinSoundsError::Midi { ref file, .. }) if file == "fireworks_1.mid"
    ));

    let custom_drum = smf_bytes(&[(0, Item::On(48)), (480, Item::Off(48)), (0, Item::End)]);
    let placeholder = note_file();
    let sounds = WinSounds::build(
        |name| match name {
            "fireworks_1.mid" => Some(placeholder.as_slice()),
            "drum_roll_1.mid" => Some(custom_drum.as_slice()),
            _ => None,
        },
        RATE,
    )
    .expect("build with custom drum_roll_1 succeeds");

    assert_ne!(
        sounds.get(CelebrationId::DrumRoll1).unwrap().events(),
        sounds.get(CelebrationId::Fireworks1).unwrap().events()
    );
    assert_eq!(
        sounds.get(CelebrationId::Trumpets2).unwrap().events(),
        sounds.get(CelebrationId::Fireworks1).unwrap().events()
    );
}
