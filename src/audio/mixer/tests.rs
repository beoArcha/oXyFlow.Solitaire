use std::collections::HashMap;

use oxysol_tui::CelebrationId;
use oxysol_tui::audio::{MusicGenre, MusicGenres};

use super::*;
use crate::audio::test_support::{Item, LEAD_PROGRAM, RATE, kit_toml, smf_bytes};

fn manifest_text() -> String {
    format!(
        "[cues]\ncard_pick = \"pick.mid\"\ncard_place = \"place.mid\"\nmenu_move = \"menu.mid\"\n\n{}",
        kit_toml(&[], &[])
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
    "genre = \"jazz\"\n\n",
    "[[piece]]\n",
    "id = \"retro_piece\"\n",
    "file = \"retro.mid\"\n",
    "genre = \"retro\"\n",
);
const QUARTER_SAMPLES: usize = 22_050;
const SECOND: usize = RATE as usize;

fn test_note(pitch: u8, ticks: u32) -> Vec<u8> {
    smf_bytes(&[
        (0, Item::Program(LEAD_PROGRAM)),
        (0, Item::On(pitch)),
        (ticks, Item::Off(pitch)),
        (0, Item::End),
    ])
}

fn bank() -> Bank {
    let cue = test_note(72, 240);
    let files: HashMap<&str, Vec<u8>> = HashMap::from([
        ("style.toml", manifest_text().into_bytes()),
        ("pick.mid", cue.clone()),
        ("place.mid", cue.clone()),
        ("menu.mid", cue),
    ]);
    Bank::build("test", |name| files.get(name).map(Vec::as_slice), RATE)
        .expect("the test style is complete")
}

fn win_sounds() -> WinSounds {
    let cue = test_note(72, 240);
    WinSounds::build(|_| Some(cue.as_slice()), RATE).expect("the test win sounds build")
}

fn catalog() -> MusicCatalog {
    let files: HashMap<&str, Vec<u8>> = HashMap::from([
        ("calm.mid", test_note(48, 480)),
        ("jazz.mid", test_note(55, 480)),
        ("retro.mid", test_note(62, 480)),
    ]);
    MusicCatalog::build(
        CATALOG_TEXT,
        |name| files.get(name).map(Vec::as_slice),
        RATE,
    )
    .expect("the test catalog is valid")
}

fn options(master: u8, music: bool) -> AudioOptions {
    let mut options = AudioOptions {
        master,
        music_place: MusicPlace::Everywhere,
        ..AudioOptions::default()
    };
    options.music.enabled = music;
    options
}

fn mixer_with_seed(options: &AudioOptions, seed: u64) -> Mixer {
    let mut mixer = Mixer::with_assets(RATE, bank(), catalog(), win_sounds(), seed);
    mixer.configure(options).expect("the test style starts");
    mixer
}

fn mixer(options: &AudioOptions) -> Mixer {
    mixer_with_seed(options, 12_345)
}

fn render(mixer: &mut Mixer, samples: usize) -> Vec<f32> {
    let mut out = vec![0.0; samples];
    mixer.fill(&mut out);
    out
}

fn peak(samples: &[f32]) -> f32 {
    samples
        .iter()
        .fold(0.0, |peak, sample| peak.max(sample.abs()))
}

fn set_level(options: &mut AudioOptions, channel: AudioChannel, level: u8) {
    match channel {
        AudioChannel::Music => options.music.level = level,
        AudioChannel::Game => options.game.level = level,
        AudioChannel::Win => options.win.level = level,
        AudioChannel::Menu => options.menu.level = level,
    }
}

fn set_enabled(options: &mut AudioOptions, channel: AudioChannel, enabled: bool) {
    match channel {
        AudioChannel::Music => options.music.enabled = enabled,
        AudioChannel::Game => options.game.enabled = enabled,
        AudioChannel::Win => options.win.enabled = enabled,
        AudioChannel::Menu => options.menu.enabled = enabled,
    }
}

fn channel_peak(channel: AudioChannel, level: u8) -> f32 {
    let mut options = options(100, channel == AudioChannel::Music);
    set_level(&mut options, channel, level);
    let mut mixer = mixer(&options);
    match channel {
        AudioChannel::Music => {}
        AudioChannel::Game => mixer.play(SoundCue::CardPick).expect("the game cue starts"),
        AudioChannel::Win => mixer
            .play(SoundCue::Celebration(CelebrationId::Fireworks1))
            .expect("the win cue starts"),
        AudioChannel::Menu => mixer.play(SoundCue::MenuMove).expect("the menu cue starts"),
    }
    peak(&render(&mut mixer, SECOND / 4))
}

#[test]
fn every_channel_level_scales_its_sound() {
    for channel in AudioChannel::ALL {
        let full = channel_peak(channel, 100);
        let half = channel_peak(channel, 50);
        assert!(full > 0.05, "{channel:?} at full level");
        assert!(half > 0.0, "{channel:?} at half level");
        assert!(half < full, "{channel:?} level is applied");
    }
}

#[test]
fn master_scales_everything_and_zero_is_silence() {
    let full = channel_peak(AudioChannel::Game, 100);
    let mut half_options = options(50, false);
    half_options.game.level = 100;
    let mut half_mixer = mixer(&half_options);
    half_mixer.play(SoundCue::CardPick).expect("the cue starts");
    let half = peak(&render(&mut half_mixer, SECOND / 4));
    assert!(half > 0.0 && half < full);

    let mut silent = mixer(&options(0, true));
    silent.play(SoundCue::CardPick).expect("the cue starts");
    let out = render(&mut silent, SECOND);
    assert!(out.iter().all(|sample| *sample == 0.0));
}

#[test]
fn levels_and_master_are_clamped_to_100() {
    let mut clamped_options = options(u8::MAX, false);
    clamped_options.game.level = u8::MAX;
    let mut clamped = mixer(&clamped_options);
    clamped.play(SoundCue::CardPick).expect("the cue starts");
    let actual = render(&mut clamped, SECOND / 4);

    let mut full = mixer(&options(100, false));
    full.play(SoundCue::CardPick).expect("the cue starts");
    let expected = render(&mut full, SECOND / 4);
    assert_eq!(actual, expected);
}

#[test]
fn switching_a_channel_off_stops_only_that_channel() {
    for stopped in AudioChannel::ALL {
        let mut mixer = mixer(&options(100, true));
        mixer.play(SoundCue::CardPick).expect("the game cue starts");
        mixer
            .play(SoundCue::Celebration(CelebrationId::Fireworks1))
            .expect("the win cue starts");
        mixer.play(SoundCue::MenuMove).expect("the menu cue starts");
        let mut changed = options(100, true);
        set_enabled(&mut changed, stopped, false);
        mixer.configure(&changed).expect("the settings apply");

        for voice in mixer.cues.iter().take(3) {
            assert_eq!(voice.synth.is_finished(), voice.channel == stopped);
        }
        assert_eq!(mixer.music.is_finished(), stopped == AudioChannel::Music);
    }
}

#[test]
fn stop_now_silences_only_the_requested_channel() {
    let mut mixer = mixer(&options(100, true));
    mixer.play(SoundCue::CardPick).expect("the game cue starts");
    mixer
        .play(SoundCue::Celebration(CelebrationId::Fireworks1))
        .expect("the win cue starts");
    mixer.stop(AudioChannel::Win);
    assert!(!mixer.cues[0].synth.is_finished());
    assert!(mixer.cues[1].synth.is_finished());
    assert!(!mixer.music.is_finished());
}

#[test]
fn a_cue_is_audible_and_stops_after_its_note() {
    let mut mixer = mixer(&options(100, false));
    mixer.play(SoundCue::CardPick).expect("the cue starts");
    let sounding = render(&mut mixer, SECOND / 4);
    assert!(peak(&sounding) > 0.05);
    let after = render(&mut mixer, SECOND);
    assert!(peak(&after[SECOND / 2..]) == 0.0);
}

#[test]
fn cues_switched_off_stay_silent() {
    let mut options = options(100, false);
    options.game.enabled = false;
    let mut mixer = mixer(&options);
    mixer.play(SoundCue::CardPick).expect("nothing to start");
    let out = render(&mut mixer, SECOND / 2);
    assert!(out.iter().all(|sample| *sample == 0.0));
}

#[test]
fn music_advances_through_the_playlist() {
    let mut mixer = mixer(&options(100, true));
    let out = render(&mut mixer, 2 * QUARTER_SAMPLES + SECOND / 10);
    let first_piece = &out[..QUARTER_SAMPLES];
    let second_piece = &out[QUARTER_SAMPLES + 3_000..QUARTER_SAMPLES + 6_000];
    assert!(peak(first_piece) > 0.01);
    assert!(peak(second_piece) > 0.01);
}

#[test]
fn music_stops_when_switched_off() {
    let mut mixer = mixer(&options(100, true));
    render(&mut mixer, SECOND / 10);
    mixer
        .configure(&options(100, false))
        .expect("the music stops");
    let out = render(&mut mixer, 2 * SECOND);
    assert!(out[SECOND..].iter().all(|sample| *sample == 0.0));
}

#[test]
fn cues_and_music_together_stay_in_the_unit_range() {
    let mut mixer = mixer(&options(100, true));
    for _ in 0..(CUE_VOICES + 3) {
        mixer.play(SoundCue::CardPick).expect("the cue starts");
    }
    let out = render(&mut mixer, 2 * SECOND);
    assert!(out.iter().all(|sample| sample.is_finite()));
    assert!(out.iter().all(|sample| sample.abs() <= 1.0));
    assert!(peak(&out) > 0.05);
}

#[test]
fn a_style_without_the_cue_is_silent_for_it() {
    let mut mixer = mixer(&options(100, false));
    mixer.play(SoundCue::CardFlip).expect("nothing to start");
    let out = render(&mut mixer, SECOND / 4);
    assert!(out.iter().all(|sample| *sample == 0.0));
}

#[test]
fn fill_accepts_any_length() {
    let mut mixer = mixer(&options(100, true));
    mixer.play(SoundCue::CardPick).expect("the cue starts");
    let out = render(&mut mixer, BLOCK_FRAMES * 3 + 7);
    assert_eq!(out.len(), BLOCK_FRAMES * 3 + 7);
    assert!(out.iter().all(|sample| sample.is_finite()));
}

fn collect_order(seed: u64, genres: MusicGenres, transitions: usize) -> Vec<String> {
    let mut settings = options(100, true);
    settings.genres = genres;
    let mut mixer = mixer_with_seed(&settings, seed);
    let mut order = Vec::with_capacity(transitions);
    if let Some(id) = mixer.current_piece_id() {
        order.push(id.to_owned());
    }
    let mut block = vec![0.0; BLOCK_FRAMES];
    while order.len() < transitions {
        let mut remaining = SECOND;
        while remaining > 0 {
            mixer.fill(&mut block);
            remaining = remaining.saturating_sub(BLOCK_FRAMES);
            if mixer.music.is_finished() {
                mixer.fill(&mut block);
                break;
            }
        }
        if let Some(id) = mixer.current_piece_id() {
            order.push(id.to_owned());
        }
    }
    order
}

#[test]
fn fixed_seed_gives_exact_order_without_immediate_repeats() {
    let first = collect_order(99_001, MusicGenres::ALL, 12);
    let second = collect_order(99_001, MusicGenres::ALL, 12);
    assert_eq!(first, second);
    assert_eq!(first.len(), 12);
    for pair in first.windows(2) {
        assert_ne!(pair[0], pair[1], "immediate repeat in {first:?}");
    }

    let other = collect_order(99_002, MusicGenres::ALL, 12);
    assert_ne!(first, other);
}

#[test]
fn one_allowed_piece_repeats_and_none_allowed_is_silent() {
    let mut single = MusicGenres::NONE;
    single.set(MusicGenre::Jazz, true);
    let order = collect_order(7, single, 4);
    assert_eq!(
        order,
        vec!["jazz_piece", "jazz_piece", "jazz_piece", "jazz_piece"]
    );

    let mut none = options(100, true);
    none.genres = MusicGenres::NONE;
    let mut silent = mixer(&none);
    assert_eq!(silent.current_piece_id(), None);
    assert!(silent.music.is_finished());
    let out = render(&mut silent, SECOND);
    assert!(out.iter().all(|sample| *sample == 0.0));
}

#[test]
fn genre_and_place_changes_apply_at_once() {
    let mut settings = AudioOptions {
        master: 100,
        ..AudioOptions::default()
    };
    settings.music.enabled = true;
    assert_eq!(settings.music_place, MusicPlace::InGameOnly);

    let mut mixer = mixer(&settings);
    assert!(mixer.music.is_finished());
    let silent = render(&mut mixer, SECOND / 4);
    assert!(silent.iter().all(|sample| *sample == 0.0));

    mixer.set_in_game(true).expect("in-game music starts");
    assert!(!mixer.music.is_finished());
    let initial = mixer
        .current_piece_id()
        .expect("a piece is chosen")
        .to_owned();
    let playing = render(&mut mixer, SECOND / 4);
    assert!(peak(&playing) > 0.01);

    let disabled_genre = match initial.as_str() {
        "calm_piece" => MusicGenre::Calm,
        "jazz_piece" => MusicGenre::Jazz,
        _ => MusicGenre::Retro,
    };
    settings.genres.set(disabled_genre, false);
    mixer.configure(&settings).expect("genre update applies");
    let switched = mixer
        .current_piece_id()
        .expect("another genre piece takes over");
    assert_ne!(switched, initial);

    mixer.set_in_game(false).expect("leaving game stops music");
    let stopped = render(&mut mixer, SECOND);
    assert!(stopped[SECOND / 2..].iter().all(|sample| *sample == 0.0));

    settings.music_place = MusicPlace::Everywhere;
    mixer
        .configure(&settings)
        .expect("everywhere starts outside game");
    assert!(!mixer.music.is_finished());

    settings.genres = MusicGenres::NONE;
    mixer.configure(&settings).expect("empty genres stop music");
    let silenced = render(&mut mixer, SECOND);
    assert!(silenced[SECOND / 2..].iter().all(|sample| *sample == 0.0));
}

#[test]
fn playlist_capacity_stays_fixed_across_configure_and_fill() {
    let mut settings = options(100, true);
    let mut mixer = mixer(&settings);
    let capacity = mixer.playlist.capacity();
    assert_eq!(capacity, catalog().pieces().len());

    settings.genres.set(MusicGenre::Jazz, false);
    mixer.configure(&settings).expect("reconfigure succeeds");
    assert_eq!(mixer.playlist.capacity(), capacity);

    render(&mut mixer, 2 * SECOND);
    assert_eq!(mixer.playlist.capacity(), capacity);
}

fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f32 = samples.iter().map(|s| s * s).sum();
    (sum / samples.len() as f32).sqrt()
}

#[test]
fn celebration_plays_on_win_channel_with_selected_style_and_soft_shape() {
    use oxysol_tui::CelebrationId;

    let sounds = WinSounds::load(RATE).expect("embedded win sounds load");
    let opts = options(100, false);

    let mut default_mixer = Mixer::with_assets(
        RATE,
        Bank::load("default", RATE).expect("default style"),
        MusicCatalog::default(),
        sounds.clone(),
        1,
    );
    default_mixer.configure(&opts).expect("configure default");
    default_mixer
        .play(SoundCue::Celebration(CelebrationId::Fireworks1))
        .expect("celebration plays");
    let default_out = render(&mut default_mixer, 4 * SECOND);

    let mut retro_mixer = Mixer::with_assets(
        RATE,
        Bank::load("retro", RATE).expect("retro style"),
        MusicCatalog::default(),
        sounds.clone(),
        1,
    );
    retro_mixer.configure(&opts).expect("configure retro");
    retro_mixer
        .play(SoundCue::Celebration(CelebrationId::Trumpets2))
        .expect("fallback celebration plays");
    let retro_out = render(&mut retro_mixer, 4 * SECOND);

    assert!(peak(&default_out) > 0.01);
    assert!(peak(&retro_out) > 0.01);
    assert_ne!(default_out, retro_out);

    let half = SECOND / 2;
    let start_rms = rms(&default_out[..half]);
    let mid_rms = rms(&default_out[SECOND..2 * SECOND]);
    let end_rms = rms(&default_out[3 * SECOND..3 * SECOND + half]);
    assert!(start_rms < mid_rms, "start {start_rms} vs mid {mid_rms}");
    assert!(end_rms < mid_rms, "end {end_rms} vs mid {mid_rms}");

    let mut disabled = opts;
    disabled.win.enabled = false;
    let mut silent_mixer = Mixer::with_assets(
        RATE,
        Bank::load("default", RATE).expect("default style"),
        MusicCatalog::default(),
        sounds.clone(),
        1,
    );
    silent_mixer
        .configure(&disabled)
        .expect("configure muted win");
    silent_mixer
        .play(SoundCue::Celebration(CelebrationId::DrumRoll1))
        .expect("muted win is silent");
    let silent_out = render(&mut silent_mixer, SECOND);
    assert!(silent_out.iter().all(|sample| *sample == 0.0));

    let mut stop_mixer = Mixer::with_assets(
        RATE,
        Bank::load("default", RATE).expect("default style"),
        MusicCatalog::default(),
        sounds,
        1,
    );
    stop_mixer.configure(&opts).expect("configure stop");
    stop_mixer
        .play(SoundCue::Celebration(CelebrationId::Fireworks2))
        .expect("celebration plays");
    stop_mixer.play(SoundCue::CardPick).expect("game cue plays");
    stop_mixer.stop(AudioChannel::Win);
    assert!(stop_mixer.cues[0].synth.is_finished());
    assert!(!stop_mixer.cues[1].synth.is_finished());
}

#[test]
fn celebration_without_win_sounds_is_silent() {
    let mut mixer = Mixer::new(RATE, bank());
    mixer.configure(&options(100, false)).unwrap();
    mixer
        .play(SoundCue::Celebration(CelebrationId::Fireworks1))
        .unwrap();
    let out = render(&mut mixer, SECOND / 4);
    assert!(out.iter().all(|sample| *sample == 0.0));
}
