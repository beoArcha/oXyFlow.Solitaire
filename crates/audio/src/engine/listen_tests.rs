use std::sync::Arc;

use super::listen::Phase;
use super::*;
use crate::settings::Settings;
use crate::test_support::{TestBundle, load_bundle, settings_with};

const LEAD: u32 = 8_192;
const WIN_FRAMES: u32 = 1_024;
const TAIL: u32 = 8_192;
const BLOCKS_LIMIT: usize = 2_000;
/// A stopped synthesizer sounds for 2 ms, which is less than four blocks.
const CUT_TAIL_BLOCKS: usize = 4;

fn library() -> Arc<Library> {
    Arc::new(load_bundle(&TestBundle::new()))
}

fn listen(lib: &Library, id: u32, fades: bool) -> Command {
    Command::Listen(Listen {
        id,
        music: lib.sound("calm_1").unwrap(),
        win: lib.sound("trumpets_1").unwrap(),
        fades,
        lead: LEAD,
        win_frames: WIN_FRAMES,
        tail: TAIL,
    })
}

fn in_game_engine(lib: &Arc<Library>, settings: &Settings) -> Engine {
    let mut engine = Engine::new(Arc::clone(lib), 9);
    engine.apply(Command::Configure(lib.mix(settings)));
    engine.apply(Command::Scene(lib.tag("in-game")));
    engine
}

fn block(engine: &mut Engine) {
    let mut out = [0.0; INTERNAL_BLOCK];
    engine.fill(&mut out);
}

/// The phases the listen goes through, one entry per change, ending with `None` once it is over.
fn phases_until_over(engine: &mut Engine) -> Vec<Option<Phase>> {
    let mut steps = vec![engine.listen_phase()];
    for _ in 0..BLOCKS_LIMIT {
        if !engine.listen_active() {
            break;
        }
        block(engine);
        let phase = engine.listen_phase();
        if steps.last() != Some(&phase) {
            steps.push(phase);
        }
    }
    steps
}

fn run_until(engine: &mut Engine, wanted: Phase) {
    for _ in 0..BLOCKS_LIMIT {
        if engine.listen_phase() == Some(wanted) {
            return;
        }
        block(engine);
    }
    panic!("the listen never reached {wanted:?}");
}

#[test]
fn a_listen_plays_lead_win_cut_and_tail_in_this_order_with_fades_on_and_off() {
    let lib = library();
    for fades in [true, false] {
        let mut engine = in_game_engine(&lib, &Settings::default());
        engine.apply(listen(&lib, 1, fades));

        assert_eq!(
            phases_until_over(&mut engine),
            [
                Some(Phase::Lead),
                Some(Phase::Win),
                Some(Phase::Cut),
                Some(Phase::Tail),
                None,
            ],
            "fades {fades}"
        );
        assert_eq!(engine.finished_audition(), 1);
    }
}

#[test]
fn with_fades_on_the_music_fades_under_the_win_and_comes_back_after_it() {
    let lib = library();
    let mut engine = in_game_engine(&lib, &Settings::default());
    engine.apply(listen(&lib, 1, true));

    run_until(&mut engine, Phase::Win);
    for _ in 0..8 {
        block(&mut engine);
    }
    assert!(!engine.music.is_finished());
    assert!(engine.music_fade < 1.0);

    run_until(&mut engine, Phase::Tail);
    for _ in 0..BLOCKS_LIMIT {
        if engine.music_fade >= 1.0 {
            break;
        }
        block(&mut engine);
    }
    assert!(engine.music_fade >= 1.0);
}

#[test]
fn with_fades_off_the_music_is_cut_under_the_win_and_back_at_once_after_it() {
    let lib = library();
    let mut engine = in_game_engine(&lib, &Settings::default());
    engine.apply(listen(&lib, 1, false));

    run_until(&mut engine, Phase::Win);
    for _ in 0..CUT_TAIL_BLOCKS {
        block(&mut engine);
    }
    assert!(engine.music.is_finished());

    run_until(&mut engine, Phase::Tail);
    assert!(!engine.music.is_finished());
    assert_eq!(engine.current_music(), Some("calm_1"));
}

#[test]
fn ending_the_listen_puts_the_game_music_back_as_it_was() {
    let lib = library();
    let mut engine = in_game_engine(&lib, &Settings::default());
    let game = engine.current_music().map(str::to_owned);
    assert!(game.is_some());

    engine.apply(listen(&lib, 1, true));
    assert_eq!(engine.current_music(), Some("calm_1"));

    block(&mut engine);
    engine.apply(Command::EndAudition);
    assert!(!engine.listen_active());
    assert_eq!(engine.current_music().map(str::to_owned), game);
    assert_eq!(engine.finished_audition(), 1);
}

#[test]
fn a_listen_ends_by_itself_and_restores_the_game_music() {
    let lib = library();
    let mut engine = in_game_engine(&lib, &Settings::default());
    let game = engine.current_music().map(str::to_owned);

    engine.apply(listen(&lib, 4, false));
    let steps = phases_until_over(&mut engine);
    assert_eq!(steps.last(), Some(&None));
    assert_eq!(engine.current_music().map(str::to_owned), game);
}

#[test]
fn an_audition_or_a_new_listen_replaces_a_running_listen() {
    let lib = library();
    let mut engine = in_game_engine(&lib, &Settings::default());

    engine.apply(listen(&lib, 1, true));
    block(&mut engine);
    engine.apply(listen(&lib, 2, true));
    assert!(engine.listen_active());
    assert_eq!(engine.listen_phase(), Some(Phase::Lead));

    let card = lib.clip("card_pick", std::time::Duration::from_millis(400));
    engine.apply(Command::Audition(Audition {
        id: 3,
        clips: [card, None],
    }));
    assert!(!engine.listen_active());
    assert_eq!(engine.finished_audition(), 2);
}

#[test]
fn changing_the_settings_during_a_listen_keeps_its_music() {
    let lib = library();
    let mut engine = in_game_engine(&lib, &Settings::default());
    engine.apply(listen(&lib, 1, true));
    block(&mut engine);

    let music_off = settings_with("default", 100, true, &[("music", false, 100)]);
    engine.apply(Command::Configure(lib.mix(&music_off)));
    assert!(engine.listen_active());
    assert_eq!(engine.current_music(), Some("calm_1"));
}
