use std::sync::Arc;
use std::time::Duration;

use super::*;
use crate::settings::Settings;
use crate::test_support::{RATE, TestBundle, load_bundle, settings_with};

const SECOND: usize = RATE as usize;
const LEAD: u32 = 8_192;
const WIN_FRAMES: u32 = 1_024;
const TAIL: u32 = 8_192;

fn render(engine: &mut Engine, samples: usize) -> Vec<f32> {
    let mut out = vec![0.0; samples];
    engine.fill(&mut out);
    out
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |acc, s| acc.max(s.abs()))
}

fn only_jazz() -> Settings {
    settings_with(
        "default",
        100,
        true,
        &[
            ("calm", false, 100),
            ("pop", false, 100),
            ("electro", false, 100),
        ],
    )
}

fn jazz_engine(lib: &Arc<Library>) -> Engine {
    let mut engine = Engine::new(Arc::clone(lib), 55);
    engine.apply(Command::Configure(lib.mix(&only_jazz())));
    engine.apply(Command::Scene(lib.tag("in-game")));
    assert_eq!(engine.current_music(), Some("jazz_001"));
    engine
}

fn held_jazz(lib: &Arc<Library>) -> (Engine, u64) {
    let mut engine = jazz_engine(lib);
    let _ = render(&mut engine, SECOND / 4);
    engine.apply(Command::HoldMusic(true));
    let _ = render(&mut engine, SECOND / 4);
    let position = engine.music.position().unwrap();
    assert_eq!(engine.current_music(), Some("jazz_001"));
    assert_eq!(engine.music_fade, 0.0);
    (engine, position)
}

#[test]
fn a_hold_keeps_the_same_piece_and_place_and_fades_it_back_in() {
    let lib = Arc::new(load_bundle(&TestBundle::new()));
    let mut reference = jazz_engine(&lib);
    let ref_all = render(&mut reference, 2 * SECOND);

    let mut engine = jazz_engine(&lib);
    let _ = render(&mut engine, SECOND / 4);
    let before_hold = engine.music.position().unwrap();
    engine.apply(Command::HoldMusic(true));
    assert!(!engine.is_silent(), "still fading out");
    let fading = render(&mut engine, SECOND);
    assert!(
        fading[4096..].iter().all(|s| *s == 0.0),
        "held music did not fade out"
    );
    let held_position = engine.music.position().unwrap();
    assert!(held_position > before_hold, "the fade-out itself advances");
    assert_eq!(engine.current_music(), Some("jazz_001"));

    let held = render(&mut engine, SECOND);
    assert!(held.iter().all(|s| *s == 0.0));
    assert_eq!(engine.music.position(), Some(held_position));
    assert!(engine.is_silent());

    engine.apply(Command::HoldMusic(false));
    assert!(!engine.is_silent());
    let fade_in = 6_400;
    let compare_len = 8_192;
    let _ = render(&mut engine, fade_in);
    let resumed = render(&mut engine, compare_len);
    assert_eq!(engine.current_music(), Some("jazz_001"));
    assert_eq!(
        engine.music.position(),
        Some(held_position + (fade_in + compare_len) as u64)
    );
    let expected_start = (held_position as usize + fade_in)..;
    assert!(
        expected_start
            .clone()
            .any(|start| ref_all[start..start + compare_len] == resumed[..]),
        "resumed music is not the uninterrupted piece at the held place"
    );
    assert_eq!(
        ref_all
            [(held_position as usize + fade_in)..(held_position as usize + fade_in + compare_len)],
        resumed[..]
    );
}

#[test]
fn a_piece_played_in_the_window_leaves_the_held_music_in_its_place() {
    let lib = Arc::new(load_bundle(&TestBundle::new()));
    let (mut engine, held_position) = held_jazz(&lib);

    let clip = lib.clip("card_pick", Duration::from_millis(400));
    engine.apply(Command::Audition(Audition {
        id: 1,
        clips: [clip, None],
    }));
    assert!(!engine.is_silent());
    let _ = render(&mut engine, SECOND / 2);
    engine.apply(Command::EndAudition);
    let after = render(&mut engine, SECOND / 4);
    assert!(
        after[4096..].iter().all(|s| *s == 0.0),
        "the held music came back before the release"
    );
    assert_eq!(engine.current_music(), Some("jazz_001"));
    assert_eq!(engine.music.position(), Some(held_position));
    assert!(engine.is_silent());

    engine.apply(Command::HoldMusic(false));
    let after_release = render(&mut engine, 6_400 + 512);
    assert_eq!(engine.current_music(), Some("jazz_001"));
    assert_eq!(engine.music.position(), Some(held_position + 6_400 + 512));
    assert!(peak(&after_release[6_400..]) > 0.001);
}

#[test]
fn a_listen_in_the_window_plays_and_restores_the_held_music_silently() {
    let lib = Arc::new(load_bundle(&TestBundle::new()));
    let (mut engine, held_position) = held_jazz(&lib);

    engine.apply(Command::Listen(Listen {
        id: 1,
        music: lib.sound("calm_001").unwrap(),
        win: lib.sound("trumpets_1").unwrap(),
        lead: LEAD,
        win_frames: WIN_FRAMES,
        tail: TAIL,
    }));
    assert!(engine.listen_active());
    assert_eq!(engine.current_music(), Some("calm_001"));
    let lead = render(&mut engine, 4_096);
    assert!(peak(&lead) > 0.01, "the listen was silenced by the hold");

    for _ in 0..2_000 {
        if !engine.listen_active() {
            break;
        }
        let _ = render(&mut engine, INTERNAL_BLOCK);
    }
    assert!(!engine.listen_active());
    assert_eq!(engine.finished_audition(), 1);
    assert_eq!(engine.current_music(), Some("jazz_001"));
    assert_eq!(engine.music.position(), Some(held_position));
    assert_eq!(engine.music_fade, 0.0);

    let held = render(&mut engine, SECOND / 4);
    assert!(held.iter().all(|s| *s == 0.0));
    assert_eq!(engine.music.position(), Some(held_position));
    assert!(engine.is_silent());

    engine.apply(Command::HoldMusic(false));
    let after_release = render(&mut engine, SECOND / 2);
    assert_eq!(engine.current_music(), Some("jazz_001"));
    assert_eq!(
        engine.music.position(),
        Some(held_position + (SECOND / 2) as u64)
    );
    assert!(peak(&after_release[after_release.len() - 2_048..]) > 0.001);
}

#[test]
fn a_genre_switched_off_during_the_hold_replaces_the_held_piece() {
    let lib = Arc::new(load_bundle(&TestBundle::new()));
    let (mut engine, _) = held_jazz(&lib);

    let only_calm = settings_with(
        "default",
        100,
        true,
        &[
            ("jazz", false, 100),
            ("pop", false, 100),
            ("electro", false, 100),
        ],
    );
    engine.apply(Command::Configure(lib.mix(&only_calm)));
    assert_eq!(engine.current_music(), Some("calm_001"));
    assert_eq!(engine.music_fade, 0.0);
    assert!(engine.is_silent());
    let started = engine.music.position();
    let held = render(&mut engine, SECOND / 4);
    assert!(held.iter().all(|s| *s == 0.0));
    assert_eq!(engine.music.position(), started);

    engine.apply(Command::HoldMusic(false));
    let after_release = render(&mut engine, SECOND / 4);
    assert_eq!(engine.current_music(), Some("calm_001"));
    assert!(peak(&after_release[after_release.len() - 2_048..]) > 0.001);

    engine.apply(Command::HoldMusic(true));
    let _ = render(&mut engine, SECOND / 4);
    let music_off = settings_with("default", 100, true, &[("music", false, 100)]);
    engine.apply(Command::Configure(lib.mix(&music_off)));
    assert_eq!(engine.current_music(), None);
    engine.apply(Command::HoldMusic(false));
    let stopped = render(&mut engine, SECOND / 4);
    assert!(stopped[512..].iter().all(|s| *s == 0.0));
    assert_eq!(engine.current_music(), None);
}

#[test]
fn a_scene_change_during_the_hold_applies_to_the_release() {
    let lib = Arc::new(load_bundle(&TestBundle::new()));
    let (mut engine, _) = held_jazz(&lib);

    engine.apply(Command::Scene(lib.tag("main-menu")));
    let menu_piece = engine.current_music().map(str::to_owned);
    assert!(matches!(
        menu_piece.as_deref(),
        Some("menu_001" | "menu_002")
    ));
    assert_eq!(engine.music_fade, 0.0);
    let started = engine.music.position();
    let held = render(&mut engine, SECOND / 4);
    assert!(held.iter().all(|s| *s == 0.0));
    assert_eq!(engine.music.position(), started);
    assert!(engine.is_silent());

    engine.apply(Command::HoldMusic(false));
    let after_release = render(&mut engine, 6_400 + 512);
    assert_eq!(engine.current_music(), menu_piece.as_deref());
    assert_eq!(
        engine.music.position(),
        started.map(|position| position + 6_400 + 512)
    );
    assert!(peak(&after_release[6_400..]) > 0.001);

    engine.apply(Command::HoldMusic(true));
    let _ = render(&mut engine, SECOND / 4);
    engine.apply(Command::Scene(None));
    assert_eq!(engine.current_music(), None);
    engine.apply(Command::HoldMusic(false));
    let stopped = render(&mut engine, SECOND / 4);
    assert!(stopped[512..].iter().all(|s| *s == 0.0));
    assert_eq!(engine.current_music(), None);
}

#[test]
fn music_that_starts_during_the_hold_starts_at_fade_zero() {
    let lib = Arc::new(load_bundle(&TestBundle::new()));
    let mut engine = Engine::new(Arc::clone(&lib), 55);
    let music_off = settings_with("default", 100, true, &[("music", false, 100)]);
    engine.apply(Command::Configure(lib.mix(&music_off)));
    engine.apply(Command::Scene(lib.tag("in-game")));
    assert_eq!(engine.current_music(), None);

    engine.apply(Command::HoldMusic(true));
    engine.apply(Command::Configure(lib.mix(&only_jazz())));
    assert_eq!(engine.current_music(), Some("jazz_001"));
    assert_eq!(engine.music_fade, 0.0);
    assert!(engine.is_silent());
    let started = engine.music.position();
    let held = render(&mut engine, SECOND / 4);
    assert!(held.iter().all(|s| *s == 0.0));
    assert_eq!(engine.music.position(), started);

    engine.apply(Command::HoldMusic(false));
    let after_release = render(&mut engine, 6_400 + 512);
    assert_eq!(engine.current_music(), Some("jazz_001"));
    assert_eq!(
        engine.music.position(),
        started.map(|position| position + 6_400 + 512)
    );
    assert!(peak(&after_release[6_400..]) > 0.001);
}

#[test]
fn a_cue_during_the_hold_is_not_silent_but_the_held_music_is() {
    let lib = Arc::new(load_bundle(&TestBundle::new()));
    let (mut engine, held_position) = held_jazz(&lib);
    assert!(engine.is_silent());

    engine.apply(Command::Play(lib.sound("card_pick").unwrap()));
    assert!(!engine.is_silent());
    let _ = render(&mut engine, SECOND);
    assert!(engine.is_silent());
    assert_eq!(engine.music.position(), Some(held_position));
}
