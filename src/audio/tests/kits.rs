use oxysol_music::timbre::{Timbre, Waveform};
use oxysol_music::{Hit, Kit, Role};

pub(super) const fn timbre(
    waveform: Waveform,
    cutoff: Option<f32>,
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32,
    gain: f32,
) -> Timbre {
    Timbre {
        waveform,
        cutoff,
        attack,
        decay,
        sustain,
        release,
        gain,
        sweep: 0.0,
        sweep_time: 0.0,
    }
}

pub(super) fn expected_roles(style: &str) -> &'static [(Role, Timbre)] {
    match style {
        "default" => &DEFAULT_ROLES,
        _ => &RETRO_ROLES,
    }
}

pub(super) fn expected_hits(style: &str) -> &'static [(Hit, Timbre)] {
    match style {
        "default" => &DEFAULT_HITS,
        _ => &RETRO_HITS,
    }
}

pub(super) fn assert_kit_matches_spec(
    style: &str,
    kit: &Kit,
    roles: &[(Role, Timbre)],
    hits: &[(Hit, Timbre)],
) {
    for &(role, expected) in roles {
        assert_eq!(
            kit.role(role),
            Some(expected),
            "style {style}, role {role:?}"
        );
    }
    for &(hit, expected) in hits {
        assert_eq!(kit.hit(hit), expected, "style {style}, hit {hit:?}");
    }
}

static DEFAULT_ROLES: [(Role, Timbre); 12] = [
    (
        Role::Lead,
        timbre(Waveform::Triangle, None, 0.012, 0.15, 0.7, 0.12, 0.34),
    ),
    (
        Role::Answer,
        timbre(Waveform::Sine, None, 0.02, 0.15, 0.7, 0.15, 0.28),
    ),
    (
        Role::Brass,
        timbre(Waveform::Saw, Some(2600.0), 0.02, 0.08, 0.75, 0.10, 0.30),
    ),
    (
        Role::Keys,
        timbre(Waveform::Triangle, None, 0.004, 0.35, 0.25, 0.12, 0.20),
    ),
    (
        Role::Pad,
        timbre(Waveform::Triangle, Some(1200.0), 0.15, 0.3, 0.7, 0.5, 0.16),
    ),
    (
        Role::Bass,
        timbre(Waveform::Triangle, None, 0.006, 0.12, 0.65, 0.06, 0.46),
    ),
    (
        Role::Pluck,
        timbre(Waveform::Triangle, None, 0.002, 0.20, 0.0, 0.10, 0.30),
    ),
    (
        Role::Bell,
        timbre(Waveform::Sine, None, 0.001, 0.60, 0.0, 0.30, 0.26),
    ),
    (
        Role::Tick,
        timbre(Waveform::Triangle, None, 0.008, 0.18, 0.15, 0.12, 0.28),
    ),
    (
        Role::Blip,
        timbre(Waveform::Sine, None, 0.005, 0.15, 0.1, 0.15, 0.30),
    ),
    (
        Role::Buzz,
        timbre(Waveform::Triangle, None, 0.010, 0.20, 0.1, 0.15, 0.25),
    ),
    (
        Role::Ping,
        timbre(Waveform::Sine, None, 0.005, 0.15, 0.1, 0.15, 0.30),
    ),
];

static DEFAULT_HITS: [(Hit, Timbre); 7] = [
    (
        Hit::Kick,
        timbre(Waveform::Sine, None, 0.001, 0.14, 0.0, 0.04, 0.70),
    ),
    (
        Hit::Snare,
        timbre(Waveform::Noise, Some(5000.0), 0.001, 0.11, 0.0, 0.04, 0.30),
    ),
    (
        Hit::Tom,
        timbre(Waveform::Sine, None, 0.001, 0.22, 0.0, 0.05, 0.50),
    ),
    (
        Hit::Hat,
        timbre(
            Waveform::Noise,
            Some(12000.0),
            0.001,
            0.035,
            0.0,
            0.02,
            0.10,
        ),
    ),
    (
        Hit::Cymbal,
        timbre(Waveform::Noise, Some(9000.0), 0.001, 0.80, 0.0, 0.30, 0.16),
    ),
    (
        Hit::Rocket,
        timbre(Waveform::Sine, None, 0.05, 0.4, 0.3, 0.15, 0.14),
    ),
    (
        Hit::Burst,
        timbre(Waveform::Noise, Some(1800.0), 0.002, 0.60, 0.0, 0.30, 0.34),
    ),
];

static RETRO_ROLES: [(Role, Timbre); 12] = [
    (
        Role::Lead,
        timbre(Waveform::Square, None, 0.004, 0.05, 0.6, 0.04, 0.17),
    ),
    (
        Role::Answer,
        timbre(Waveform::Square, None, 0.006, 0.05, 0.5, 0.05, 0.13),
    ),
    (
        Role::Brass,
        timbre(Waveform::Square, None, 0.004, 0.10, 0.7, 0.05, 0.17),
    ),
    (
        Role::Keys,
        timbre(Waveform::Square, None, 0.002, 0.10, 0.2, 0.04, 0.10),
    ),
    (
        Role::Pad,
        timbre(Waveform::Triangle, None, 0.03, 0.1, 0.7, 0.15, 0.15),
    ),
    (
        Role::Bass,
        timbre(Waveform::Triangle, None, 0.002, 0.05, 0.8, 0.03, 0.46),
    ),
    (
        Role::Pluck,
        timbre(Waveform::Square, None, 0.001, 0.08, 0.0, 0.04, 0.16),
    ),
    (
        Role::Bell,
        timbre(Waveform::Triangle, None, 0.001, 0.30, 0.0, 0.10, 0.28),
    ),
    (
        Role::Tick,
        timbre(Waveform::Square, None, 0.001, 0.02, 0.1, 0.01, 0.25),
    ),
    (
        Role::Blip,
        timbre(Waveform::Square, None, 0.002, 0.04, 0.5, 0.02, 0.30),
    ),
    (
        Role::Buzz,
        timbre(Waveform::Square, None, 0.003, 0.08, 0.6, 0.04, 0.32),
    ),
    (
        Role::Ping,
        timbre(Waveform::Triangle, None, 0.002, 0.06, 0.4, 0.05, 0.35),
    ),
];

static RETRO_HITS: [(Hit, Timbre); 7] = [
    (
        Hit::Kick,
        timbre(Waveform::Triangle, None, 0.001, 0.09, 0.0, 0.02, 0.70),
    ),
    (
        Hit::Snare,
        timbre(Waveform::Noise, None, 0.001, 0.08, 0.0, 0.02, 0.22),
    ),
    (
        Hit::Tom,
        timbre(Waveform::Triangle, None, 0.001, 0.14, 0.0, 0.03, 0.55),
    ),
    (
        Hit::Hat,
        timbre(Waveform::Noise, None, 0.001, 0.02, 0.0, 0.01, 0.09),
    ),
    (
        Hit::Cymbal,
        timbre(Waveform::Noise, None, 0.001, 0.45, 0.0, 0.10, 0.13),
    ),
    (
        Hit::Rocket,
        timbre(Waveform::Square, None, 0.02, 0.2, 0.4, 0.05, 0.07),
    ),
    (
        Hit::Burst,
        timbre(Waveform::Noise, Some(3000.0), 0.001, 0.35, 0.0, 0.10, 0.30),
    ),
];

const EFFECT_ROLES: [Role; 4] = [Role::Tick, Role::Blip, Role::Buzz, Role::Ping];

#[test]
fn both_shipped_styles_keep_the_effect_roles_without_cutoff_or_sweep() {
    use oxysol_audio::Style;

    for style_asset in crate::audio::assets::embedded().styles {
        let parsed = Style::parse(style_asset.toml).expect("embedded style parses");
        for role in EFFECT_ROLES {
            let timbre = parsed.kit.role(role).unwrap();
            assert_eq!(
                timbre.cutoff, None,
                "style {}, role {role:?}",
                style_asset.id
            );
            assert_eq!(timbre.sweep, 0.0, "style {}, role {role:?}", style_asset.id);
        }
    }
}

#[test]
fn the_minimal_and_the_full_library_load() {
    use oxysol_audio::{Assets, Library};

    let embedded = crate::audio::assets::embedded();
    let single_manifest = concat!(
        "version = 1\n",
        "[[sound]]\nid = \"calm_001\"\nkind = \"music\"\ntitle = \"Calm\"\n",
        "tags = [\"in-game\", \"calm\"]\nfile = \"music/calm_001.mid\"\n",
    );
    let minimal = Library::load(
        &Assets {
            manifest: single_manifest,
            styles: embedded.styles,
            files: embedded.files,
        },
        44_100,
    )
    .expect("minimal library loads");
    assert!(minimal.sound("calm_001").is_some());

    let full = Library::load(embedded, 44_100).expect("full library loads");
    assert!(full.has_style("default"));
}

#[test]
fn every_embedded_file_is_a_sequence() {
    for file in crate::audio::assets::embedded().files {
        let parsed = oxysol_music::Sequence::from_midi(file.bytes, 44_100);
        assert!(
            parsed.is_ok(),
            "{} is not a MIDI sequence: {parsed:?}",
            file.path
        );
    }
}

/// The determinism of rendering is `oxysol_music::synth::tests::output_is_deterministic`; this only
/// proves that the shipped styles and their short effects reach that renderer together.
#[test]
fn one_short_effect_per_style_renders_the_same_twice() {
    use std::sync::Arc;

    use oxysol_audio::Style;
    use oxysol_music::synth::render as render_seq;

    let embedded = crate::audio::assets::embedded();
    for style_asset in embedded.styles {
        let kit = Style::parse(style_asset.toml)
            .expect("embedded style parses")
            .kit;
        let folder = format!("{}/", style_asset.id);
        let shortest = embedded
            .files
            .iter()
            .filter(|file| file.path.starts_with(&folder))
            .min_by_key(|file| file.bytes.len())
            .unwrap_or_else(|| panic!("style {} embeds no effect", style_asset.id));
        let seq = Arc::new(
            oxysol_music::Sequence::from_midi(shortest.bytes, 44_100).expect("valid midi"),
        );
        let first = render_seq(Arc::clone(&seq), kit.clone());
        let second = render_seq(seq, kit);
        assert!(
            !first.is_empty(),
            "style {}, file {}",
            style_asset.id,
            shortest.path
        );
        assert_eq!(
            first, second,
            "style {}, file {}",
            style_asset.id, shortest.path
        );
    }
}
