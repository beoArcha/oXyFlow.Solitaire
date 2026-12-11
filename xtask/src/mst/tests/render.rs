use std::f64::consts::TAU;
use std::fs;
use std::path::Path;

use oxysol_music::Role;

use super::super::render::{SAMPLE_RATE, render_at};
use super::write_file;
use crate::test_support::TempDir;

fn minimal_style_toml(lead_waveform: &str, lead_gain: f32, release: f32) -> String {
    let mut out = format!(
        "name = \"Test\"\n\n[role.lead]\nwaveform = \"{lead_waveform}\"\nattack = 0.0\ndecay = 0.0\nsustain = 1.0\nrelease = {release}\ngain = {lead_gain}\n"
    );
    for role in Role::PITCHED {
        if role == Role::Lead {
            continue;
        }
        out.push_str(&format!(
            "\n[role.{}]\nwaveform = \"sine\"\nattack = 0.0\ndecay = 0.0\nsustain = 1.0\nrelease = 0.0\ngain = 0.25\n",
            role.name()
        ));
    }
    for hit in ["kick", "snare", "tom", "hat", "cymbal", "rocket", "burst"] {
        out.push_str(&format!(
            "\n[hit.{hit}]\nwaveform = \"noise\"\nattack = 0.0\ndecay = 0.05\nsustain = 0.0\nrelease = 0.01\ngain = 0.2\n"
        ));
    }
    out
}

pub(super) fn setup_render_fixture(label: &str) -> TempDir {
    let dir = TempDir::new(label);
    write_file(
        dir.path(),
        "assets/audio/default/style.toml",
        minimal_style_toml("sine", 1.0, 0.0).as_bytes(),
    );
    write_file(
        dir.path(),
        "assets/audio/retro/style.toml",
        minimal_style_toml("square", 0.5, 0.0).as_bytes(),
    );
    dir
}

fn u16_le(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

fn u32_le(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

#[test]
fn wav_header_and_length_match_16bit_mono_44100_pcm() {
    let dir = setup_render_fixture("mst-render-wav");
    let sheet = "\
mst 1
title \"Two Beats\"
kind effect
tags board move
tempo 120
time 4/4
parts lead
order only

section only
lead | A4:2 R:2 |
";
    write_file(
        dir.path(),
        "assets/audio/default/beep.mst",
        sheet.as_bytes(),
    );

    let report = render_at(
        dir.path(),
        Path::new("assets/audio/default/beep.mst"),
        Some("default"),
        true,
    )
    .unwrap();
    assert_eq!(report.styles.len(), 1);
    let item = &report.styles[0];
    assert_eq!(item.total_samples, 88_200);

    let wav = &item.wav_bytes;
    let expected_data = (item.total_samples * 2) as u32;
    assert_eq!(&wav[0..4], b"RIFF");
    assert_eq!(u32_le(wav, 4), 36 + expected_data);
    assert_eq!(&wav[8..12], b"WAVE");
    assert_eq!(&wav[12..16], b"fmt ");
    assert_eq!(u32_le(wav, 16), 16);
    assert_eq!(u16_le(wav, 20), 1);
    assert_eq!(u16_le(wav, 22), 1);
    assert_eq!(u32_le(wav, 24), SAMPLE_RATE);
    assert_eq!(u32_le(wav, 28), SAMPLE_RATE * 2);
    assert_eq!(u16_le(wav, 32), 2);
    assert_eq!(u16_le(wav, 34), 16);
    assert_eq!(&wav[36..40], b"data");
    assert_eq!(u32_le(wav, 40), expected_data);
    assert_eq!(wav.len(), 44 + item.total_samples * 2);

    let disk_path = dir.path().join("target/audio/default-beep-default.wav");
    assert_eq!(item.wav_path, disk_path);
    assert_eq!(fs::read(&disk_path).unwrap(), *wav);
}

#[test]
fn section_boundaries_track_order_and_per_section_metrics() {
    let dir = setup_render_fixture("mst-render-sections");
    let sheet = "\
mst 1
title \"Sections\"
description \"Three sections with distinct voice counts and dynamics.\"
kind music
tags in-game calm
tempo 120
time 4/4
parts lead keys bass
order intro chorus intro

section intro
lead | p A4:1 |

section chorus
lead | ff A4+C5+E5:1 | % |
keys | ff C4+E4:1 | % |
bass | ff C3:1 | % |
";
    write_file(
        dir.path(),
        "assets/audio/music/sections.mst",
        sheet.as_bytes(),
    );

    let report = render_at(
        dir.path(),
        Path::new("assets/audio/music/sections.mst"),
        Some("default"),
        false,
    )
    .unwrap();
    let item = &report.styles[0];
    assert_eq!(item.sections.len(), 3);

    assert_eq!(item.sections[0].name, "intro");
    assert_eq!(item.sections[0].start_sample, 0);
    assert_eq!(item.sections[0].length_samples, 88_200);
    assert_eq!(item.sections[0].max_voices, 1);

    assert_eq!(item.sections[1].name, "chorus");
    assert_eq!(item.sections[1].start_sample, 88_200);
    assert_eq!(item.sections[1].length_samples, 176_400);
    assert_eq!(item.sections[1].max_voices, 6);

    assert_eq!(item.sections[2].name, "intro");
    assert_eq!(item.sections[2].start_sample, 264_600);
    assert_eq!(item.sections[2].length_samples, 88_200);
    assert_eq!(item.sections[2].max_voices, 1);

    assert!(item.sections[1].peak_before_limiter > item.sections[0].peak_before_limiter);
    assert!(item.sections[1].loudness_db > item.sections[0].loudness_db);
}

const EFFECT_SINE: &str = "\
mst 1
title \"Sine Effect\"
kind effect
tags board move
tempo 60
time 1/4
parts lead
order main

section main
lead | A4:4@127 |
";

const MUSIC_SINE: &str = "\
mst 1
title \"Sine Music\"
description \"Pure sine test piece at 60 BPM for gain calibration.\"
kind music
tags in-game calm
tempo 60
time 1/4
parts lead
order main

section main
lead | A4:4@127 |
";

fn sine_dir(label: &str, rel: &str, sheet: &str) -> TempDir {
    let dir = setup_render_fixture(label);
    write_file(dir.path(), rel, sheet.as_bytes());
    dir
}

#[test]
fn a_known_effect_sine_matches_the_expected_peak_and_loudness() {
    let dir = sine_dir(
        "mst-render-effect-sine",
        "assets/audio/default/sine.mst",
        EFFECT_SINE,
    );

    let effect_report = render_at(
        dir.path(),
        Path::new("assets/audio/default/sine.mst"),
        Some("default"),
        false,
    )
    .unwrap();

    let eff = &effect_report.styles[0];
    assert_eq!(eff.total_samples, 44_101);
    assert!(
        (eff.peak_before_limiter - 0.5).abs() < 1e-3,
        "expected peak ~0.5, got {}",
        eff.peak_before_limiter
    );

    let mut sum_sq = 0.0_f64;
    for idx in 0..44_100 {
        let phase = (440.0 * idx as f64 / f64::from(SAMPLE_RATE)) * TAU;
        let sample = ((0.5 * phase.sin() as f32).tanh()).tanh();
        sum_sq += f64::from(sample) * f64::from(sample);
    }
    let expected_eff_db = 20.0 * (sum_sq / 44_100.0).sqrt().log10();
    assert!(
        (eff.loudness_db - expected_eff_db).abs() < 0.05,
        "expected loudness {expected_eff_db:.3}, got {:.3}",
        eff.loudness_db
    );
}

#[test]
fn a_known_music_sine_matches_the_expected_peak() {
    let dir = sine_dir(
        "mst-render-music-sine",
        "assets/audio/music/sine_music.mst",
        MUSIC_SINE,
    );

    let music_report = render_at(
        dir.path(),
        Path::new("assets/audio/music/sine_music.mst"),
        Some("default"),
        false,
    )
    .unwrap();

    let mus = &music_report.styles[0];
    assert!((mus.peak_before_limiter - 0.5).abs() < 1e-3);
}

#[test]
fn music_sine_loudness_is_attenuated_against_the_effect_sine() {
    let dir = sine_dir(
        "mst-render-music-attenuation",
        "assets/audio/default/sine.mst",
        EFFECT_SINE,
    );
    write_file(
        dir.path(),
        "assets/audio/music/sine_music.mst",
        MUSIC_SINE.as_bytes(),
    );

    let effect_report = render_at(
        dir.path(),
        Path::new("assets/audio/default/sine.mst"),
        Some("default"),
        false,
    )
    .unwrap();
    let music_report = render_at(
        dir.path(),
        Path::new("assets/audio/music/sine_music.mst"),
        Some("default"),
        false,
    )
    .unwrap();

    let eff = &effect_report.styles[0];
    let mus = &music_report.styles[0];
    assert!(
        mus.loudness_db < eff.loudness_db - 5.5,
        "music gain should attenuate loudness by ~6 dB (effect {:.2}, music {:.2})",
        eff.loudness_db,
        mus.loudness_db
    );
}
