use std::collections::HashMap;

use oxysol_tui::audio::MusicGenre;

use super::*;
use crate::audio::test_support::{Item, LEAD_PROGRAM, RATE, kit_toml, smf_bytes};

fn style_text() -> String {
    format!(
        "[cues]\ncard_pick = \"pick.mid\"\n\n{}",
        kit_toml(
            &[(
                "lead",
                "waveform = \"sine\"\nattack = 0.005\ndecay = 0.0\nsustain = 1.0\nrelease = 0.5\ngain = 0.3\n",
            )],
            &[],
        )
    )
}

const CATALOG_TEXT: &str = concat!(
    "[[piece]]\n",
    "id = \"calm_piece\"\n",
    "file = \"calm.mid\"\n",
    "genre = \"calm\"\n\n",
    "[[piece]]\n",
    "id = \"jazz_piece\"\n",
    "file = \"jazz.mid\"\n",
    "genre = \"jazz\"\n",
);

fn fade_bank() -> Bank {
    let cue = smf_bytes(&[
        (0, Item::Program(LEAD_PROGRAM)),
        (0, Item::On(60)),
        (1920, Item::Off(60)),
        (0, Item::End),
    ]);
    let files: HashMap<&str, Vec<u8>> =
        HashMap::from([("style.toml", style_text().into_bytes()), ("pick.mid", cue)]);
    Bank::build("fade_test", |name| files.get(name).map(Vec::as_slice), RATE).unwrap()
}

fn fade_catalog() -> MusicCatalog {
    let note = |pitch| {
        smf_bytes(&[
            (0, Item::Program(LEAD_PROGRAM)),
            (0, Item::On(pitch)),
            (1920, Item::Off(pitch)),
            (0, Item::End),
        ])
    };
    let files: HashMap<&str, Vec<u8>> =
        HashMap::from([("calm.mid", note(48)), ("jazz.mid", note(55))]);
    MusicCatalog::build(
        CATALOG_TEXT,
        |name| files.get(name).map(Vec::as_slice),
        RATE,
    )
    .unwrap()
}

fn max_step(samples: &[f32]) -> f32 {
    samples
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).abs())
        .fold(0.0, f32::max)
}

fn render(mixer: &mut Mixer, samples: usize) -> Vec<f32> {
    let mut out = vec![0.0; samples];
    mixer.fill(&mut out);
    out
}

#[test]
fn switching_piece_and_channel_off_fade_without_clicks() {
    let mut opts = AudioOptions {
        master: 100,
        music_place: MusicPlace::Everywhere,
        ..AudioOptions::default()
    };
    opts.music.enabled = true;
    let mut mixer = Mixer::with_catalog(RATE, fade_bank(), fade_catalog(), 1);
    mixer.configure(&opts).unwrap();

    let first = render(&mut mixer, 4096);
    assert!(
        max_step(&first) <= 0.03,
        "initial step {}",
        max_step(&first)
    );

    let active_genre = match mixer.current_piece_id() {
        Some("calm_piece") => MusicGenre::Calm,
        _ => MusicGenre::Jazz,
    };
    opts.genres.set(active_genre, false);
    mixer.configure(&opts).unwrap();
    let switched = render(&mut mixer, 4096);
    let switch_step = (switched[0] - first[first.len() - 1])
        .abs()
        .max(max_step(&switched));
    assert!(switch_step <= 0.03, "piece switch step was {switch_step}");

    opts.music.enabled = false;
    mixer.configure(&opts).unwrap();
    let stopped = render(&mut mixer, 4096);
    let stop_step = (stopped[0] - switched[switched.len() - 1])
        .abs()
        .max(max_step(&stopped));
    assert!(stop_step <= 0.03, "music off step was {stop_step}");
    assert!(stopped[512..].iter().all(|sample| *sample == 0.0));
}

#[test]
fn stealing_a_cue_voice_and_stopping_game_channel_fade_without_clicks() {
    let mut opts = AudioOptions {
        master: 100,
        ..AudioOptions::default()
    };
    let mut mixer = Mixer::with_catalog(RATE, fade_bank(), fade_catalog(), 1);
    mixer.configure(&opts).unwrap();

    let mut prev_last = 0.0f32;
    for _ in 0..(CUE_VOICES + 2) {
        mixer.play(SoundCue::CardPick).unwrap();
        let part = render(&mut mixer, 1024);
        let step = (part[0] - prev_last).abs().max(max_step(&part));
        assert!(step <= 0.03, "cue steal step {step}");
        prev_last = part[part.len() - 1];
    }

    let before_stop = render(&mut mixer, 512);
    opts.game.enabled = false;
    mixer.configure(&opts).unwrap();
    let after_stop = render(&mut mixer, 2048);
    let step = (after_stop[0] - before_stop[before_stop.len() - 1])
        .abs()
        .max(max_step(&after_stop));
    assert!(step <= 0.03, "game off step was {step}");
    assert!(after_stop[512..].iter().all(|sample| *sample == 0.0));
}
