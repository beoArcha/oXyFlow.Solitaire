use std::error::Error;

use super::*;

const FULL: &str = r#"
name = "Default"

[cues]
card_pick = "card_pick.mid"
win = "win.mid"

[programs.0]
waveform = "square"
attack = 0.01
decay = 0.1
sustain = 0.5
release = 0.2
gain = 0.8

[programs.10]
waveform = "triangle"
"#;

#[test]
fn parses_the_full_schema() {
    let style = Style::parse(FULL).unwrap();
    assert_eq!(
        style.cues.get(&SoundCue::CardPick).map(String::as_str),
        Some("card_pick.mid")
    );
    assert_eq!(
        style.cues.get(&SoundCue::Win).map(String::as_str),
        Some("win.mid")
    );
    assert_eq!(style.cues.len(), 2);
    let piano = style.programs.get(0);
    assert_eq!(piano.waveform, Waveform::Square);
    assert_eq!(piano.sustain, 0.5);
    assert_eq!(style.programs.get(10).waveform, Waveform::Triangle);
    assert_eq!(style.programs.get(10).attack, Timbre::default().attack);
}

#[test]
fn an_empty_file_is_an_empty_style_with_default_timbres() {
    let style = Style::parse("").unwrap();
    assert!(style.cues.is_empty());
    assert_eq!(style.programs.get(42), Timbre::default());
}

#[test]
fn integers_are_accepted_for_numeric_fields() {
    let style = Style::parse("[programs.1]\nsustain = 1\nrelease = 0\n").unwrap();
    assert_eq!(style.programs.get(1).sustain, 1.0);
}

#[test]
fn every_cue_key_round_trips() {
    for (key, cue) in CUE_KEYS {
        assert_eq!(cue_key(cue), Some(key));
        let text = format!("[cues]\n{key} = \"a.mid\"\n");
        assert_eq!(Style::parse(&text).unwrap().cues.len(), 1);
    }
    assert_eq!(
        cue_key(SoundCue::Celebration(oxysol_tui::CelebrationId::Fireworks1)),
        None
    );
}

#[test]
fn unknown_cue_is_an_error() {
    let result = Style::parse("[cues]\nexplosion = \"a.mid\"\n");
    assert!(matches!(result, Err(StyleError::UnknownCue(key)) if key == "explosion"));
}

#[test]
fn invalid_program_keys_are_errors() {
    for key in ["128", "-1", "piano"] {
        let result = Style::parse(&format!("[programs.\"{key}\"]\n"));
        assert!(
            matches!(result, Err(StyleError::InvalidProgram(_))),
            "{key}"
        );
    }
}

#[test]
fn out_of_range_timbre_values_are_errors() {
    for line in [
        "sustain = 1.5",
        "gain = -0.1",
        "attack = -1.0",
        "release = 99.0",
    ] {
        let result = Style::parse(&format!("[programs.3]\n{line}\n"));
        assert!(
            matches!(result, Err(StyleError::InvalidTimbre { program: 3, .. })),
            "{line}"
        );
    }
}

#[test]
fn empty_file_names_are_errors() {
    assert!(matches!(
        Style::parse("[cues]\nundo = \"\"\n"),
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
    assert!(Style::parse("[programs.1]\nvolume = 1\n").is_err());
    assert!(Style::parse("[programs.1]\nwaveform = \"silence\"\n").is_err());
}

#[test]
fn a_noise_waveform_with_a_cutoff_parses() {
    let style = Style::parse("[programs.9]\nwaveform = \"noise\"\ncutoff = 6000\n").unwrap();
    let timbre = style.programs.get(9);
    assert_eq!(timbre.waveform, Waveform::Noise);
    assert_eq!(timbre.cutoff, Some(6000.0));
    assert_eq!(Timbre::default().cutoff, None);
}

#[test]
fn an_out_of_range_cutoff_is_an_error() {
    for line in ["cutoff = 0", "cutoff = -1.0", "cutoff = 20000.5"] {
        let result = Style::parse(&format!("[programs.3]\n{line}\n"));
        assert!(
            matches!(
                result,
                Err(StyleError::InvalidTimbre {
                    program: 3,
                    field: "cutoff"
                })
            ),
            "{line}"
        );
    }
}

#[test]
fn sweep_and_sweep_time_parse_and_validate() {
    let style = Style::parse("[programs.4]\nsweep = -24\nsweep_time = 0.04\n").unwrap();
    let timbre = style.programs.get(4);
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
        let result = Style::parse(&format!("[programs.3]\n{line}\n"));
        assert!(
            matches!(
                result,
                Err(StyleError::InvalidTimbre {
                    program: 3,
                    field,
                }) if field == expected_field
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
