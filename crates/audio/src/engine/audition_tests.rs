use std::sync::Arc;
use std::time::Duration;

use super::*;
use crate::settings::Settings;
use crate::test_support::{RATE, TestBundle, load_bundle, settings_with};

const SECOND: usize = RATE as usize;
const LONGEST: Duration = Duration::from_millis(400);
const LONGEST_FRAMES: usize = SECOND * 2 / 5;
/// Each note of `jazz_1` in the test bundle.
const JAZZ_NOTE_FRAMES: usize = SECOND / 2;
/// A cut voice and a gain ramp are over by then.
const SETTLED: usize = SECOND / 50;

fn library() -> Arc<Library> {
    Arc::new(load_bundle(&TestBundle::new()))
}

fn render(engine: &mut Engine, samples: usize) -> Vec<f32> {
    let mut out = vec![0.0; samples];
    engine.fill(&mut out);
    out
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |acc, s| acc.max(s.abs()))
}

fn engine_with(lib: &Arc<Library>, settings: &Settings) -> Engine {
    let mut engine = Engine::new(Arc::clone(lib), 1);
    engine.apply(Command::Configure(lib.mix(settings)));
    engine
}

fn quiet() -> Settings {
    settings_with("default", 100, true, &[("music", false, 100)])
}

fn audition(lib: &Library, id: u32, sounds: &[&str]) -> Command {
    let mut clips = [None; MAX_CLIPS];
    for (slot, sound) in clips.iter_mut().zip(sounds) {
        *slot = lib.clip(sound, LONGEST);
    }
    Command::Audition(Audition { id, clips })
}

/// The music of `engine` from now on, as if nothing had interrupted it.
fn music_alone(lib: &Arc<Library>, played: usize, samples: usize) -> Vec<f32> {
    let mut engine = engine_with(lib, &Settings::default());
    engine.apply(Command::Scene(lib.tag("in-game")));
    render(&mut engine, played);
    render(&mut engine, samples)
}

#[test]
fn a_clip_ends_at_its_limit_and_reports_its_id() {
    let lib = library();
    let mut engine = engine_with(&lib, &quiet());
    engine.apply(audition(&lib, 7, &["jazz_1"]));
    assert_eq!(engine.finished_audition(), 0);
    assert!(peak(&render(&mut engine, LONGEST_FRAMES / 2)) > 0.01);
    assert!(!engine.is_silent());
    let rest = render(&mut engine, LONGEST_FRAMES);
    let heard = rest.iter().rposition(|s| *s != 0.0).unwrap_or_default();
    assert!(heard < LONGEST_FRAMES - LONGEST_FRAMES / 2);
    assert_eq!(engine.finished_audition(), 7);
    assert!(engine.is_silent());
}

#[test]
fn a_short_sound_ends_by_itself_and_the_next_clip_follows() {
    let lib = library();
    let mut engine = engine_with(&lib, &quiet());
    let short = lib.clip("drum_roll_1", Duration::from_secs(10));
    let mut clips = [None; MAX_CLIPS];
    clips[0] = short;
    clips[1] = lib.clip("trumpets_1", Duration::from_secs(10));
    engine.apply(Command::Audition(Audition { id: 1, clips }));
    render(&mut engine, SECOND / 2);
    assert_eq!(engine.finished_audition(), 0);
    assert!(peak(&render(&mut engine, SECOND / 10)) > 0.01);
    render(&mut engine, SECOND);
    assert_eq!(engine.finished_audition(), 1);
}

#[test]
fn an_audition_ignores_the_switches_and_follows_the_levels() {
    let lib = library();
    for (sound, tag) in [
        ("card_pick", "board"),
        ("drum_roll_1", "win"),
        ("jazz_1", "jazz"),
    ] {
        let heard = |on: bool, level: u8| {
            let rules = [("music", false, 100), (tag, on, level)];
            let mut engine = engine_with(&lib, &settings_with("default", 100, true, &rules));
            engine.apply(audition(&lib, 1, &[sound]));
            peak(&render(&mut engine, SECOND / 10))
        };
        assert!(heard(false, 100) > 0.01, "{sound}");
        assert_eq!(heard(false, 100), heard(true, 100), "{sound}");
        assert!(heard(false, 50) < heard(false, 100), "{sound}");
    }
}

#[test]
fn a_new_level_is_heard_at_once_without_a_restart() {
    let lib = library();
    let level = |level| settings_with("default", 100, true, &[("music", false, level)]);
    let start = |engine: &mut Engine| engine.apply(audition(&lib, 1, &["jazz_1"]));
    let mut steady = engine_with(&lib, &level(100));
    let mut changed = engine_with(&lib, &level(100));
    start(&mut steady);
    start(&mut changed);
    render(&mut steady, SECOND / 10);
    render(&mut changed, SECOND / 10);
    changed.apply(Command::Configure(lib.mix(&level(50))));
    render(&mut steady, SETTLED);
    render(&mut changed, SETTLED);
    let full = render(&mut steady, 256);
    let half = render(&mut changed, 256);
    for (full, half) in full.iter().zip(&half) {
        assert!((full.atanh() / 2.0 - half.atanh()).abs() < 1e-4);
    }
}

#[test]
fn another_style_is_heard_at_once_without_a_restart() {
    let lib = library();
    let retro = settings_with("retro", 100, true, &[("music", false, 100)]);
    let start = |settings: &Settings| {
        let mut engine = engine_with(&lib, settings);
        let mut clips = [None; MAX_CLIPS];
        clips[0] = lib.clip("jazz_1", Duration::from_secs(2));
        engine.apply(Command::Audition(Audition { id: 1, clips }));
        render(&mut engine, SECOND / 10);
        engine
    };
    let mut kept = start(&quiet());
    let mut changed = start(&quiet());
    let mut retro_from_the_start = start(&retro);
    changed.apply(Command::Configure(lib.mix(&retro)));

    let first_note = JAZZ_NOTE_FRAMES - SECOND / 10;
    assert_eq!(
        render(&mut changed, first_note),
        render(&mut kept, first_note)
    );
    render(&mut retro_from_the_start, first_note);

    let second_note = render(&mut changed, JAZZ_NOTE_FRAMES);
    assert!(peak(&second_note) > 0.01);
    assert_ne!(second_note, render(&mut kept, JAZZ_NOTE_FRAMES));
    let retro_note = render(&mut retro_from_the_start, JAZZ_NOTE_FRAMES);
    assert_eq!(
        second_note[JAZZ_NOTE_FRAMES / 2..],
        retro_note[JAZZ_NOTE_FRAMES / 2..]
    );
    assert_eq!(changed.finished_audition(), 0);
}

#[test]
fn the_clip_after_a_cut_one_starts_without_its_voices() {
    let lib = library();
    let mut engine = engine_with(&lib, &quiet());
    engine.apply(audition(&lib, 1, &["jazz_1", "card_pick"]));
    let both = render(&mut engine, LONGEST_FRAMES + SECOND / 10);
    let mut alone = engine_with(&lib, &quiet());
    alone.apply(audition(&lib, 1, &["card_pick"]));
    let second = render(&mut alone, SETTLED);
    assert!(both.windows(SETTLED).any(|window| window == second));
}

#[test]
fn music_that_starts_during_an_audition_is_silent_until_its_end() {
    let lib = library();
    let on = Settings::default();
    let in_game = Command::Scene(lib.tag("in-game"));
    for (first, settings, starts_music) in [
        (in_game, quiet(), Command::Configure(lib.mix(&on))),
        (Command::Scene(None), on.clone(), in_game),
    ] {
        let mut engine = engine_with(&lib, &settings);
        engine.apply(first);
        engine.apply(audition(&lib, 1, &["card_pick"]));
        engine.apply(starts_music);
        assert!(engine.current_music().is_some());
        let mut alone = engine_with(&lib, &settings);
        alone.apply(audition(&lib, 1, &["card_pick"]));
        assert_eq!(
            render(&mut engine, LONGEST_FRAMES / 2),
            render(&mut alone, LONGEST_FRAMES / 2)
        );

        engine.apply(Command::EndAudition);
        let faded_in = SECOND / 4;
        render(&mut engine, faded_in);
        assert_eq!(
            render(&mut engine, 512),
            music_alone(&lib, faded_in, 512),
            "the music starts from its first frame"
        );
    }
}

#[test]
fn the_music_waits_and_goes_on_from_where_it_paused() {
    let lib = library();
    let before = SECOND / 10;
    for ends_itself in [true, false] {
        for fades_on_win in [true, false] {
            let settings = settings_with("default", 100, fades_on_win, &[]);
            let mut engine = engine_with(&lib, &settings);
            engine.apply(Command::Scene(lib.tag("in-game")));
            render(&mut engine, before);
            let piece = engine.current_music().map(str::to_owned);
            engine.apply(audition(&lib, 1, &["card_pick"]));
            render(&mut engine, LONGEST_FRAMES / 2);
            if ends_itself {
                render(&mut engine, LONGEST_FRAMES / 2 + INTERNAL_BLOCK);
            } else {
                engine.apply(Command::EndAudition);
            }
            render(&mut engine, SECOND / 4);
            assert_eq!(engine.finished_audition(), 1);
            assert_eq!(engine.current_music().map(str::to_owned), piece);
            let resumed = render(&mut engine, 512);
            let whole = music_alone(&lib, before, SECOND);
            assert!(
                whole.windows(512).any(|window| window == resumed),
                "ends itself {ends_itself}, fades on win {fades_on_win}"
            );
        }
    }
}

#[test]
fn no_music_starts_after_an_audition_when_none_played() {
    let lib = library();
    let mut engine = engine_with(&lib, &Settings::default());
    engine.apply(audition(&lib, 1, &["jazz_1"]));
    render(&mut engine, SECOND / 10);
    engine.apply(Command::EndAudition);
    render(&mut engine, SETTLED);
    assert_eq!(peak(&render(&mut engine, SECOND)), 0.0);
    assert_eq!(engine.current_music(), None);
}

#[test]
fn a_new_audition_replaces_the_running_one() {
    let lib = library();
    let mut engine = engine_with(&lib, &quiet());
    engine.apply(audition(&lib, 1, &["jazz_1", "calm_1"]));
    render(&mut engine, SECOND / 10);
    engine.apply(audition(&lib, 2, &["card_pick"]));
    assert_eq!(engine.finished_audition(), 1);
    render(&mut engine, SETTLED);
    let replaced = render(&mut engine, 512);
    let mut alone = engine_with(&lib, &quiet());
    alone.apply(audition(&lib, 2, &["card_pick"]));
    render(&mut alone, SETTLED);
    assert_eq!(replaced, render(&mut alone, 512));
    render(&mut engine, LONGEST_FRAMES);
    assert_eq!(engine.finished_audition(), 2);
    assert!(engine.is_silent());
}

#[test]
fn effects_and_stopped_tags_leave_an_audition_alone() {
    let lib = library();
    let mut engine = engine_with(&lib, &quiet());
    let mut alone = engine_with(&lib, &quiet());
    engine.apply(audition(&lib, 1, &["card_pick"]));
    alone.apply(audition(&lib, 1, &["card_pick"]));
    let select = lib.sound("menu_select").expect("a menu sound");
    for _ in 0..=EFFECT_VOICES {
        engine.apply(Command::Play(select));
    }
    for tag in ["board", "interface"] {
        engine.apply(Command::Stop(lib.tag(tag).expect("a tag")));
    }
    render(&mut engine, SETTLED);
    render(&mut alone, SETTLED);
    assert_eq!(render(&mut engine, 512), render(&mut alone, 512));
}

#[test]
fn an_audition_that_cannot_play_ends_at_once() {
    let lib = library();
    let mut engine = engine_with(&lib, &settings_with("missing", 100, true, &[]));
    engine.apply(audition(&lib, 3, &["jazz_1"]));
    assert_eq!(engine.finished_audition(), 3);
    engine.apply(audition(&lib, 4, &[]));
    assert_eq!(engine.finished_audition(), 4);

    let mut playing = engine_with(&lib, &quiet());
    playing.apply(audition(&lib, 5, &["jazz_1"]));
    playing.apply(Command::Configure(lib.mix(&settings_with(
        "missing",
        100,
        true,
        &[],
    ))));
    assert_eq!(playing.finished_audition(), 5);
}
