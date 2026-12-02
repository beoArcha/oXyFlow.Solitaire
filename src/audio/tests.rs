use oxysol_music::role::Role;
use oxysol_tui::CelebrationId;
use oxysol_tui::audio::AudioOptions;
use oxysol_tui::caps::{ColorDepth, TerminalCaps};
use oxysol_tui::{AudioSettings, SoundCue};

use super::*;

mod pinned;

const REMOTE: TerminalCaps = TerminalCaps {
    color: ColorDepth::Ansi16,
    unicode: false,
    remote: true,
};

fn settings() -> AudioSettings {
    let mut options = AudioOptions::default();
    options.music.enabled = true;
    AudioSettings {
        style: "default".to_owned(),
        audio: options,
    }
}

#[test]
fn a_remote_session_is_silent_and_says_so() {
    let mut audio = create(&REMOTE);
    audio.configure(&settings());
    audio.play(SoundCue::Celebration(CelebrationId::Fireworks1));
    assert_eq!(audio.status(), AudioStatus::RemoteSession);
    assert!(!audio.available());
}

#[cfg(feature = "audio")]
#[test]
fn a_failing_device_is_silent_and_reports_no_device() {
    let mut audio = device_or_silence_with_seed(Err(output::OutputError::NoDevice), 42);
    audio.set_in_game(true);
    audio.configure(&settings());
    audio.play(SoundCue::Celebration(CelebrationId::Fireworks1));
    assert_eq!(audio.status(), AudioStatus::NoDevice);
    assert!(!audio.available());
}

#[cfg(feature = "audio")]
#[test]
fn the_device_reasons_are_checked_in_order() {
    assert_eq!(device_status(false, false), AudioStatus::NoDevice);
    assert_eq!(device_status(false, true), AudioStatus::NoDevice);
    assert_eq!(device_status(true, false), AudioStatus::StyleFailed);
    assert_eq!(device_status(true, true), AudioStatus::Ready);
}

#[cfg(feature = "audio")]
fn music_on_options() -> AudioOptions {
    let mut options = AudioOptions {
        master: 100,
        music_place: oxysol_tui::audio::MusicPlace::Everywhere,
        ..AudioOptions::default()
    };
    options.music.enabled = true;
    options
}

#[cfg(feature = "audio")]
fn three_piece_catalog() -> MusicCatalog {
    use test_support::{Item, RATE, smf_bytes};

    let note = |pitch| {
        smf_bytes(&[
            (0, Item::Program(test_support::LEAD_PROGRAM)),
            (0, Item::On(pitch)),
            (480, Item::Off(pitch)),
            (0, Item::End),
        ])
    };
    let manifest = concat!(
        "[[piece]]\nid = \"p_calm\"\nfile = \"c.mid\"\ngenre = \"calm\"\n",
        "[[piece]]\nid = \"p_jazz\"\nfile = \"j.mid\"\ngenre = \"jazz\"\n",
        "[[piece]]\nid = \"p_retro\"\nfile = \"r.mid\"\ngenre = \"retro\"\n",
    );
    let files = std::collections::HashMap::from([
        ("c.mid", note(48)),
        ("j.mid", note(55)),
        ("r.mid", note(62)),
    ]);
    MusicCatalog::build(manifest, |name| files.get(name).map(Vec::as_slice), RATE)
        .expect("test catalog builds")
}

#[cfg(feature = "audio")]
fn advance_one_piece(mixer: &mut Mixer) -> String {
    let mut block = [0.0f32; mixer::BLOCK_FRAMES];
    let initial = mixer
        .current_piece_id()
        .expect("piece is playing")
        .to_owned();
    while mixer.current_piece_id() == Some(initial.as_str()) {
        mixer.fill(&mut block);
    }
    mixer
        .current_piece_id()
        .expect("next piece started")
        .to_owned()
}

#[cfg(feature = "audio")]
#[test]
fn failed_style_silences_all_channels_including_music() {
    use test_support::RATE;

    let catalog = MusicCatalog::load(RATE).expect("embedded catalog loads");
    let mut switcher = StyleSwitcher::new(catalog, WinSounds::default(), 12_345);
    switcher.in_game = true;
    let initial = Mixer::new(RATE, Bank::default());
    let loaded = load_bank("no-such-style", RATE);
    assert!(loaded.is_none());
    let mut mixer = switcher.prepare_mixer(loaded, RATE);
    switcher
        .finish_swap("no-such-style", false, &initial, &mut mixer)
        .expect("failed swap succeeds");
    assert_eq!(
        device_status(true, switcher.style_ready),
        AudioStatus::StyleFailed
    );

    let opts = music_on_options();
    mixer.configure(&opts).expect("configure succeeds");
    mixer.play(SoundCue::CardPick).expect("play cue");
    mixer
        .play(SoundCue::Celebration(CelebrationId::Fireworks1))
        .expect("play win");
    assert_eq!(mixer.current_piece_id(), None);

    let mut out = vec![0.0f32; RATE as usize];
    mixer.fill(&mut out);
    assert!(out.iter().all(|sample| *sample == 0.0));
}

#[cfg(feature = "audio")]
#[test]
fn style_swap_carries_rng_state_and_avoids_repeating_the_outgoing_piece() {
    use test_support::RATE;

    let catalog = three_piece_catalog();
    let opts = music_on_options();
    let seed = 99_001;

    let mut reference = Mixer::with_catalog(
        RATE,
        Bank::load("default", RATE).unwrap(),
        catalog.clone(),
        seed,
    );
    reference.configure(&opts).unwrap();
    let mut expected = vec![reference.current_piece_id().unwrap().to_owned()];
    for _ in 0..4 {
        expected.push(advance_one_piece(&mut reference));
    }

    let mut switcher = StyleSwitcher::new(catalog, WinSounds::default(), seed);
    let placeholder = Mixer::new(RATE, Bank::default());
    let default_bank = load_bank("default", RATE);
    let mut first = switcher.prepare_mixer(default_bank, RATE);
    switcher
        .finish_swap("default", true, &placeholder, &mut first)
        .unwrap();
    first.configure(&opts).unwrap();
    let p0 = first.current_piece_id().unwrap().to_owned();
    let p1 = advance_one_piece(&mut first);

    let retro_bank = load_bank("retro", RATE);
    let mut second = switcher.prepare_mixer(retro_bank, RATE);
    switcher
        .finish_swap("retro", true, &first, &mut second)
        .unwrap();
    second.configure(&opts).unwrap();
    let p2 = second.current_piece_id().unwrap().to_owned();
    let p3 = advance_one_piece(&mut second);

    let mut failed = switcher.prepare_mixer(None, RATE);
    switcher
        .finish_swap("broken", false, &second, &mut failed)
        .unwrap();
    failed.configure(&opts).unwrap();
    assert_eq!(failed.current_piece_id(), None);

    let default_again = load_bank("default", RATE);
    let mut third = switcher.prepare_mixer(default_again, RATE);
    switcher
        .finish_swap("default", true, &failed, &mut third)
        .unwrap();
    third.configure(&opts).unwrap();
    let p4 = third.current_piece_id().unwrap().to_owned();

    assert_ne!(p2, p1);
    assert_ne!(p4, p3);
    assert_eq!(vec![p0, p1, p2, p3, p4], expected);
}

#[cfg(not(feature = "audio"))]
#[test]
fn without_the_feature_sound_is_not_built() {
    let local = TerminalCaps {
        remote: false,
        ..REMOTE
    };
    let mut audio = create(&local);
    audio.configure(&settings());
    audio.play(SoundCue::Celebration(CelebrationId::Fireworks1));
    assert_eq!(audio.status(), AudioStatus::NotBuilt);
    assert!(!audio.available());
}

#[cfg(not(feature = "audio"))]
#[test]
fn remote_is_reported_before_not_built() {
    assert_eq!(create(&REMOTE).status(), AudioStatus::RemoteSession);
}

const ALL_CUES: [SoundCue; 9] = [
    SoundCue::CardPick,
    SoundCue::CardPlace,
    SoundCue::CardFlip,
    SoundCue::StockDeal,
    SoundCue::Illegal,
    SoundCue::Undo,
    SoundCue::Hint,
    SoundCue::MenuMove,
    SoundCue::MenuSelect,
];

/// The proof that the shipped cues are unchanged by the noise and filter work, in three steps
/// that hold on every platform: no cue role sets a `cutoff` or `sweep`, a role without a `cutoff`
/// renders the waveform through exactly the pre-change arithmetic, and every cue and the music of
/// both styles render deterministically through that path.
#[test]
fn both_shipped_styles_render_the_unchanged_path_only() {
    use bank::{Bank, MusicCatalog};
    use synth::render;
    use test_support::RATE;

    let catalog = MusicCatalog::load(RATE).unwrap();
    for style in ["default", "retro"] {
        let bank = Bank::load(style, RATE).unwrap();
        for role in [Role::Tick, Role::Blip, Role::Buzz, Role::Ping] {
            let timbre = bank.kit().role(role).unwrap();
            assert_eq!(timbre.cutoff, None, "style {style}, role {role:?}");
            assert_eq!(timbre.sweep, 0.0, "style {style}, role {role:?}");
        }
        let kit = bank.kit().clone();
        for cue in ALL_CUES {
            let sequence = bank.cue(cue).unwrap();
            let first = render(sequence.clone(), kit.clone());
            let second = render(sequence, kit.clone());
            assert_eq!(first, second, "style {style}, cue {cue:?}");
        }
        for piece in catalog.pieces() {
            let first = render(piece.sequence.clone(), kit.clone());
            let second = render(piece.sequence.clone(), kit.clone());
            assert_eq!(first, second, "style {style}, music {}", piece.id);
        }
    }
}
