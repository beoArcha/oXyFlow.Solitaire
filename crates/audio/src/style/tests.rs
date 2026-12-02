use std::error::Error;

use oxysol_music::{Hit, Role, Waveform};

use super::*;
use crate::test_support::kit_toml;

fn with_lead(body: &str) -> String {
    kit_toml(None, body, false)
}

fn with_snare(body: &str) -> String {
    let mut text = kit_toml(None, "", false);
    text = text.replace(
        "[hit.snare]\nwaveform = \"noise\"\nattack = 0.001\ndecay = 0.05\nsustain = 0.0\nrelease = 0.02\ngain = 0.3\n",
        &format!("[hit.snare]\n{body}"),
    );
    text
}

#[test]
fn parses_the_full_schema_and_name() {
    let mut text = kit_toml(
        Some("Default"),
        "waveform = \"square\"\nattack = 0.01\ndecay = 0.1\nsustain = 0.5\nrelease = 0.2\ngain = 0.8\n",
        true,
    );
    text = text.replace(
        "[role.bell]\nwaveform = \"sine\"\nattack = 0.005\ndecay = 0.0\nsustain = 1.0\nrelease = 0.05\ngain = 0.4\n",
        "[role.bell]\nwaveform = \"triangle\"\n",
    );
    let style = Style::parse(&text).unwrap();
    assert_eq!(style.name.as_deref(), Some("Default"));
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
    assert_eq!(parse_name(&text).as_deref(), Some("Default"));
    assert_eq!(parse_name("name = \"  \""), None);
    assert_eq!(parse_name("name = ["), None);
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

fn minimal_kit() -> String {
    let mut out = String::new();
    for role in Role::PITCHED {
        out.push_str(&format!("[role.{}]\n", role.name()));
    }
    for hit in Hit::ALL {
        out.push_str(&format!("[hit.{}]\n", hit.name()));
    }
    out
}

#[test]
fn missing_role_or_hit_is_an_error_naming_it() {
    for role in Role::PITCHED {
        let header = format!("[role.{}]\n", role.name());
        let text = minimal_kit().replace(&header, "");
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
        let text = minimal_kit().replace(&header, "");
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
fn unknown_or_unpitched_role_and_unknown_hit_are_errors() {
    for key in ["drums", "fireworks", "piano"] {
        let text = format!("[role.{key}]\n\n{}", kit_toml(None, "", false));
        let result = Style::parse(&text);
        assert!(
            matches!(result, Err(StyleError::UnknownRole(ref found)) if found == key),
            "{key}: {result:?}"
        );
    }
    let text = format!("[hit.cowbell]\n\n{}", kit_toml(None, "", false));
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
fn malformed_toml_keeps_its_source() {
    let error = Style::parse("[role\n").unwrap_err();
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
