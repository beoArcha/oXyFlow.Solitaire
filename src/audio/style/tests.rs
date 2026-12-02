use std::error::Error;

use oxysol_music::role::{Hit, Role};

use super::*;
use crate::audio::test_support::kit_toml;

fn full_schema_text() -> String {
    let mut text = String::from("name = \"Default\"\n\n[cues]\ncard_pick = \"card_pick.mid\"\n\n");
    text.push_str(&kit_toml(
        &[
            (
                "lead",
                "waveform = \"square\"\nattack = 0.01\ndecay = 0.1\nsustain = 0.5\nrelease = 0.2\ngain = 0.8\n",
            ),
            ("bell", "waveform = \"triangle\"\n"),
        ],
        &[],
    ));
    text
}

fn with_lead(body: &str) -> String {
    kit_toml(&[("lead", body)], &[])
}

fn with_snare(body: &str) -> String {
    kit_toml(&[], &[("snare", body)])
}

#[test]
fn parses_the_full_schema() {
    let style = Style::parse(&full_schema_text()).unwrap();
    assert_eq!(
        style.cues.get(&SoundCue::CardPick).map(String::as_str),
        Some("card_pick.mid")
    );
    assert_eq!(style.cues.len(), 1);
    let lead = style.kit.role(Role::Lead).unwrap();
    assert_eq!(lead.waveform, Waveform::Square);
    assert_eq!(lead.sustain, 0.5);
    assert_eq!(
        style.kit.role(Role::Bell).unwrap().waveform,
        Waveform::Triangle
    );
    assert_eq!(
        style.kit.role(Role::Bell).unwrap().attack,
        Timbre::default().attack
    );
}

#[test]
fn an_empty_file_fails_naming_the_missing_role() {
    let error = Style::parse("").unwrap_err();
    assert!(matches!(
        error,
        StyleError::Kit(KitError::MissingRole { role: "lead" })
    ));
    assert!(error.to_string().contains("lead"));
}

#[test]
fn missing_role_or_hit_is_an_error_naming_it() {
    for role in Role::PITCHED {
        let header = format!("[role.{}]\n", role.name());
        let text = kit_toml(&[], &[]).replace(&header, "");
        let error = Style::parse(&text).unwrap_err();
        assert!(
            matches!(
                error,
                StyleError::Kit(KitError::MissingRole { role: missing }) if missing == role.name()
            ),
            "expected missing role {}: {error}",
            role.name()
        );
        assert!(error.to_string().contains(role.name()));
    }
    for hit in Hit::ALL {
        let header = format!("[hit.{}]\n", hit.name());
        let text = kit_toml(&[], &[]).replace(&header, "");
        let error = Style::parse(&text).unwrap_err();
        assert!(
            matches!(
                error,
                StyleError::Kit(KitError::MissingHit { hit: missing }) if missing == hit.name()
            ),
            "expected missing hit {}: {error}",
            hit.name()
        );
        assert!(error.to_string().contains(hit.name()));
    }
}

#[test]
fn integers_are_accepted_for_numeric_fields() {
    let style = Style::parse(&with_lead("sustain = 1\nrelease = 0\n")).unwrap();
    assert_eq!(style.kit.role(Role::Lead).unwrap().sustain, 1.0);
}

#[test]
fn every_cue_key_round_trips() {
    let base = kit_toml(&[], &[]);
    for (key, cue) in CUE_KEYS {
        assert_eq!(cue_key(cue), Some(key));
        let text = format!("[cues]\n{key} = \"a.mid\"\n\n{base}");
        assert_eq!(Style::parse(&text).unwrap().cues.len(), 1);
    }
    assert_eq!(
        cue_key(SoundCue::Celebration(oxysol_tui::CelebrationId::Fireworks1)),
        None
    );
}

#[test]
fn unknown_cue_is_an_error() {
    let text = format!("[cues]\nexplosion = \"a.mid\"\n\n{}", kit_toml(&[], &[]));
    let result = Style::parse(&text);
    assert!(matches!(result, Err(StyleError::UnknownCue(key)) if key == "explosion"));
}

#[test]
fn unknown_or_unpitched_role_and_unknown_hit_are_errors() {
    for key in ["drums", "fireworks", "piano"] {
        let text = format!("[role.{key}]\n\n{}", kit_toml(&[], &[]));
        let result = Style::parse(&text);
        assert!(
            matches!(result, Err(StyleError::UnknownRole(ref found)) if found == key),
            "{key}: {result:?}"
        );
    }
    let text = format!("[hit.cowbell]\n\n{}", kit_toml(&[], &[]));
    let result = Style::parse(&text);
    assert!(matches!(result, Err(StyleError::UnknownHit(ref found)) if found == "cowbell"));
}

#[test]
fn out_of_range_timbre_values_are_errors() {
    for (line, expected_field) in [
        ("sustain = 1.5", "sustain"),
        ("gain = -0.1", "gain"),
        ("attack = -1.0", "attack"),
        ("release = 99.0", "release"),
    ] {
        let result = Style::parse(&with_lead(line));
        assert!(
            matches!(
                result,
                Err(StyleError::Kit(KitError::InvalidRoleTimbre {
                    role: "lead",
                    source: oxysol_music::TimbreError::OutOfRange { field },
                })) if field == expected_field
            ),
            "{line}: {result:?}"
        );
    }
}

#[test]
fn empty_file_names_are_errors() {
    let text = format!("[cues]\nundo = \"\"\n\n{}", kit_toml(&[], &[]));
    assert!(matches!(
        Style::parse(&text),
        Err(StyleError::EmptyFileName { .. })
    ));
}

#[test]
fn malformed_toml_keeps_its_source() {
    let error = Style::parse("[cues\n").unwrap_err();
    assert!(matches!(error, StyleError::Parse(_)));
    assert!(error.source().is_some());
}

#[test]
fn unknown_timbre_fields_and_waveforms_are_errors() {
    assert!(Style::parse(&with_lead("volume = 1\n")).is_err());
    assert!(Style::parse(&with_lead("waveform = \"silence\"\n")).is_err());
}

#[test]
fn a_noise_waveform_with_a_cutoff_parses() {
    let style = Style::parse(&with_snare("waveform = \"noise\"\ncutoff = 6000\n")).unwrap();
    let timbre = style.kit.hit(Hit::Snare);
    assert_eq!(timbre.waveform, Waveform::Noise);
    assert_eq!(timbre.cutoff, Some(6000.0));
    assert_eq!(Timbre::default().cutoff, None);
}

#[test]
fn an_out_of_range_cutoff_is_an_error() {
    for line in ["cutoff = 0", "cutoff = -1.0", "cutoff = 20000.5"] {
        let result = Style::parse(&with_snare(line));
        assert!(
            matches!(
                result,
                Err(StyleError::Kit(KitError::InvalidHitTimbre {
                    hit: "snare",
                    source: oxysol_music::TimbreError::OutOfRange { field: "cutoff" },
                }))
            ),
            "{line}: {result:?}"
        );
    }
}

#[test]
fn sweep_and_sweep_time_parse_and_validate() {
    let style = Style::parse(&with_snare("sweep = -24\nsweep_time = 0.04\n")).unwrap();
    let timbre = style.kit.hit(Hit::Snare);
    assert_eq!(timbre.sweep, -24.0);
    assert_eq!(timbre.sweep_time, 0.04);
    assert_eq!(Timbre::default().sweep, 0.0);
    assert_eq!(Timbre::default().sweep_time, 0.0);

    for (line, expected_field) in [
        ("sweep = 97", "sweep"),
        ("sweep = -97", "sweep"),
        ("sweep = nan", "sweep"),
        ("sweep = inf", "sweep"),
        ("sweep_time = -0.01", "sweep_time"),
        ("sweep_time = 10.5", "sweep_time"),
        ("sweep_time = nan", "sweep_time"),
    ] {
        let result = Style::parse(&with_lead(line));
        assert!(
            matches!(
                result,
                Err(StyleError::Kit(KitError::InvalidRoleTimbre {
                    role: "lead",
                    source: oxysol_music::TimbreError::OutOfRange { field },
                })) if field == expected_field
            ),
            "{line}: {result:?}"
        );
    }
}

#[test]
fn music_catalog_parses_all_genres_and_rejects_broken_entries() {
    let text = r#"
[[piece]]
id = "j1"
file = "j1.mid"
genre = "jazz"

[[piece]]
id = "c1"
file = "c1.mid"
genre = "calm"
"#;
    let parsed = parse_music_catalog(text).unwrap();
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[0].genre, MusicGenre::Jazz);
    assert_eq!(parsed[1].genre, MusicGenre::Calm);

    let duplicate = "[[piece]]\nid = \"a\"\nfile = \"a.mid\"\ngenre = \"pop\"\n[[piece]]\nid = \"a\"\nfile = \"b.mid\"\ngenre = \"retro\"\n";
    assert!(matches!(
        parse_music_catalog(duplicate),
        Err(CatalogManifestError::DuplicateId { ref id }) if id == "a"
    ));

    let bad_genre = "[[piece]]\nid = \"bad\"\nfile = \"a.mid\"\ngenre = \"metal\"\n";
    assert!(matches!(
        parse_music_catalog(bad_genre),
        Err(CatalogManifestError::UnknownGenre { ref id, ref genre }) if id == "bad" && genre == "metal"
    ));

    let empty_id = "[[piece]]\nid = \" \"\nfile = \"a.mid\"\ngenre = \"electro\"\n";
    assert!(matches!(
        parse_music_catalog(empty_id),
        Err(CatalogManifestError::EmptyId { index: 0 })
    ));

    let bad_file = "[[piece]]\nid = \"escape\"\nfile = \"../a.mid\"\ngenre = \"pop\"\n";
    assert!(matches!(
        parse_music_catalog(bad_file),
        Err(CatalogManifestError::InvalidFile { ref id, .. }) if id == "escape"
    ));

    let bad_ext = "[[piece]]\nid = \"not_mid\"\nfile = \"a.txt\"\ngenre = \"pop\"\n";
    assert!(matches!(
        parse_music_catalog(bad_ext),
        Err(CatalogManifestError::InvalidFile { ref id, .. }) if id == "not_mid"
    ));
}
