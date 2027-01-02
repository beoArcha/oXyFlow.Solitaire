//! A piece played in full by the runner, its time and the music held silent meanwhile.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use oxysol_audio::player::device::RenderCallback;

use super::scene::runner_scene_tests::{CaptureOpener, DummyStream, pull};
use super::*;

const PIECE: &str = "drum_roll_1";

type Output = Arc<Mutex<Option<RenderCallback>>>;

fn runner(options: AudioOptions) -> (RunnerAudio<DummyStream>, Output) {
    let slot = Arc::new(Mutex::new(None));
    let opener = CaptureOpener {
        render: Arc::clone(&slot),
    };
    let mut runner = RunnerAudio::new(Player::start_with(opener, loader(), 7), 0);
    runner.configure(&AudioSettings {
        style: "default".to_owned(),
        audio: options,
    });
    (runner, slot)
}

fn loud() -> AudioOptions {
    let mut options = settings().audio;
    options.master = 100;
    options.menu_music.enabled = true;
    options
}

fn length_of(runner: &RunnerAudio<DummyStream>, id: &str) -> Duration {
    let piece = runner.pieces().iter().find(|piece| piece.id == id);
    piece.map(|piece| piece.length).expect("a known piece")
}

#[test]
fn a_piece_plays_to_its_end_although_its_switch_is_off() {
    let mut options = loud();
    options.win_music.enabled = false;
    let (mut runner, output) = runner(options);
    runner.play_piece(PIECE);
    assert_eq!(runner.playing_piece(), Some(PIECE));
    let length = length_of(&runner, PIECE).as_secs();
    let mut seconds = 0;
    while runner.sample_playing() && seconds < 2 * length {
        assert!(seconds > 0 || peak(&pull(&output, SECOND)) > 1e-4);
        if seconds > 0 {
            pull(&output, SECOND);
        }
        seconds += 1;
    }
    assert!(
        (length..=length + 2).contains(&seconds),
        "{seconds} of {length}"
    );
    assert_eq!(runner.playing_piece(), None);
    assert_eq!(runner.piece_position(), None);
}

#[test]
fn the_position_counts_from_the_first_tick_and_stops_at_the_length() {
    let (mut runner, _output) = runner(loud());
    let start = Instant::now();
    assert_eq!(runner.piece_position(), None);
    runner.play_piece(PIECE);
    assert_eq!(runner.piece_position(), Some(Duration::ZERO));
    runner.tick(start);
    runner.tick(start + Duration::from_secs(3));
    assert_eq!(runner.piece_position(), Some(Duration::from_secs(3)));
    runner.play_piece(PIECE);
    assert_eq!(runner.piece_position(), Some(Duration::ZERO));
    let length = length_of(&runner, PIECE);
    runner.tick(start);
    runner.tick(start + 2 * length);
    assert_eq!(runner.piece_position(), Some(length));
    runner.start_sample(SoundSample::Overall);
    assert_eq!(runner.piece_position(), None);
    runner.stop_sample();
    runner.play_piece("no_such_piece");
    assert!(!runner.sample_playing());
}

#[test]
fn held_music_stays_silent_after_a_piece_stops_and_goes_on_afterwards() {
    let options = loud();
    let (mut runner, output) = runner(options);
    assert!(peak(&pull(&output, SECOND)) > 1e-4);
    runner.hold_music(true);
    pull(&output, 3 * SECOND);
    assert_eq!(peak(&pull(&output, SECOND)), 0.0);

    runner.play_piece(PIECE);
    assert!(peak(&pull(&output, SECOND)) > 1e-4);
    runner.set_in_game(true);
    runner.configure(&AudioSettings {
        style: "default".to_owned(),
        audio: options,
    });
    assert!(runner.sample_playing(), "new settings do not end the piece");
    runner.stop_sample();
    pull(&output, 3 * SECOND);
    assert_eq!(peak(&pull(&output, SECOND)), 0.0);

    runner.hold_music(false);
    assert!(peak(&pull(&output, 2 * SECOND)) > 1e-4);
}

#[test]
fn held_music_goes_on_from_the_same_place_through_the_audio_trait() {
    let options = loud();
    let (mut runner, output) = runner(options);
    assert!(peak(&pull(&output, SECOND / 2)) > 1e-4);

    runner.hold_music(true);
    pull(&output, 2 * SECOND);
    assert_eq!(peak(&pull(&output, SECOND)), 0.0);

    runner.hold_music(false);
    let resumed = pull(&output, 16_384);

    let lib = Arc::new(Library::load(assets::embedded(), RATE).expect("embedded assets load"));
    let mut reference = configured_engine(&lib, "default", options, 7);
    reference.apply(Command::Scene(lib.tag("main-menu")));
    let ref_all = render_engine(&mut reference, 6 * SECOND);
    let after_fade_in = &resumed[4_410..4_410 + 4_096];
    assert!(
        ref_all
            .windows(after_fade_in.len())
            .any(|window| window == after_fade_in),
        "the music after the hold is not the uninterrupted piece at the held place"
    );
}

#[test]
fn seek_piece_moves_the_clock_and_audio_and_ends_past_the_length() {
    let options = loud();
    let (mut runner, output) = runner(options);
    let start = Instant::now();
    runner.seek_piece(Duration::from_secs(5));
    assert_eq!(runner.piece_position(), None);

    runner.play_piece(PIECE);
    runner.tick(start);
    runner.tick(start + Duration::from_secs(1));
    assert_eq!(runner.piece_position(), Some(Duration::from_secs(1)));

    let target = Duration::from_secs(5);
    runner.seek_piece(target);
    assert_eq!(runner.piece_position(), Some(target));
    assert!(peak(&pull(&output, SECOND / 4)) > 1e-4);
    runner.tick(start + Duration::from_secs(2));
    assert_eq!(runner.piece_position(), Some(Duration::from_secs(6)));

    let length = length_of(&runner, PIECE);
    runner.seek_piece(length + Duration::from_secs(5));
    assert_eq!(runner.piece_position(), Some(length));
    pull(&output, SECOND / 10);
    assert!(!runner.sample_playing());
    assert_eq!(runner.playing_piece(), None);
    assert_eq!(runner.piece_position(), None);
}

#[test]
fn seek_piece_has_no_click_on_an_embedded_music_piece_in_both_styles() {
    let music_id = "calm_001";
    for style in ["default", "retro"] {
        let mut options = loud();
        let slot = Arc::new(Mutex::new(None));
        let opener = CaptureOpener {
            render: Arc::clone(&slot),
        };
        let mut runner = RunnerAudio::new(Player::start_with(opener, loader(), 7), 0);
        options.game_music.enabled = true;
        runner.configure(&AudioSettings {
            style: style.to_owned(),
            audio: options,
        });
        runner.play_piece(music_id);
        let normal = pull(&slot, 12 * SECOND);
        let normal_max = normal
            .windows(2)
            .map(|pair| (pair[1] - pair[0]).abs())
            .fold(0.0_f32, f32::max);

        runner.play_piece(music_id);
        let mut jumped = pull(&slot, 4 * SECOND);
        let at = jumped.len();
        runner.seek_piece(Duration::from_secs(20));
        jumped.extend(pull(&slot, SECOND / 4));
        let jump_max = jumped[at - 16..at + 1_024]
            .windows(2)
            .map(|pair| (pair[1] - pair[0]).abs())
            .fold(0.0_f32, f32::max);
        assert!(
            jump_max <= normal_max * 1.25 + 0.01,
            "{style}: jump_max={jump_max}, normal_step={normal_max}"
        );
    }
}

#[test]
fn speed_piece_scales_clock_keeps_position_and_resets_for_samples() {
    let (mut runner, output) = runner(loud());
    let start = Instant::now();
    runner.play_piece(PIECE);
    runner.tick(start);
    runner.tick(start + Duration::from_secs(2));
    assert_eq!(runner.piece_position(), Some(Duration::from_secs(2)));

    runner.set_piece_speed(50);
    assert_eq!(runner.piece_position(), Some(Duration::from_secs(2)));
    runner.tick(start + Duration::from_secs(6));
    assert_eq!(runner.piece_position(), Some(Duration::from_secs(4)));
    assert!(peak(&pull(&output, SECOND / 4)) > 1e-4);

    runner.set_piece_speed(150);
    assert_eq!(runner.piece_position(), Some(Duration::from_secs(4)));
    runner.tick(start + Duration::from_secs(8));
    assert_eq!(runner.piece_position(), Some(Duration::from_secs(7)));

    runner.start_sample(SoundSample::Overall);
    assert_eq!(runner.piece_position(), None);
}

#[test]
fn speed_100_percent_output_matches_default_sample_for_sample() {
    let options = loud();
    let (mut baseline, base_out) = runner(options);
    baseline.play_piece(PIECE);
    let expected = pull(&base_out, SECOND * 2);

    let (mut with_speed, speed_out) = runner(options);
    with_speed.set_piece_speed(100);
    with_speed.play_piece(PIECE);
    let actual = pull(&speed_out, SECOND * 2);
    assert_eq!(actual, expected);
}
