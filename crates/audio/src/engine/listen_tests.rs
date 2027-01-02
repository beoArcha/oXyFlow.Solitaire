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
/// The block whose start ends the lead of a listen; the win starts there.
const WIN_BLOCK: usize = LEAD as usize / INTERNAL_BLOCK;
/// The blocks in which the win plays as a real win does, before the listen cuts it.
const WIN_BLOCKS: usize = WIN_FRAMES as usize / INTERNAL_BLOCK;

fn library() -> Arc<Library> {
    Arc::new(load_bundle(&TestBundle::new()))
}

fn listen(lib: &Library, id: u32) -> Command {
    Command::Listen(Listen {
        id,
        music: lib.sound("calm_001").unwrap(),
        win: lib.sound("trumpets_1").unwrap(),
        lead: LEAD,
        win_frames: WIN_FRAMES,
        tail: TAIL,
    })
}

fn engine_with(lib: &Arc<Library>, fades: bool) -> Engine {
    let mut engine = Engine::new(Arc::clone(lib), 9);
    engine.apply(Command::Configure(lib.mix(&settings_with(
        "default",
        100,
        fades,
        &[],
    ))));
    engine.apply(Command::Scene(lib.tag("in-game")));
    engine
}

fn block(engine: &mut Engine) -> Vec<f32> {
    let mut out = vec![0.0; INTERNAL_BLOCK];
    engine.fill(&mut out);
    out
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
        let mut engine = engine_with(&lib, fades);
        engine.apply(listen(&lib, 1));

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
    let mut engine = engine_with(&lib, true);
    engine.apply(listen(&lib, 1));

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
fn with_fades_off_the_music_plays_on_under_the_win() {
    let lib = library();
    let mut engine = engine_with(&lib, false);
    engine.apply(listen(&lib, 1));

    run_until(&mut engine, Phase::Win);
    for _ in 0..CUT_TAIL_BLOCKS {
        block(&mut engine);
    }
    assert!(!engine.music.is_finished());
    assert_eq!(engine.music_fade, 1.0);
}

#[test]
fn a_listen_renders_what_a_real_win_renders_with_the_setting_on_and_off() {
    let lib = library();
    let win = lib.sound("trumpets_1").unwrap();
    for fades in [true, false] {
        let mut real = engine_with(&lib, fades);
        let piece = real.current_music().unwrap().to_owned();

        let mut listened = Engine::new(Arc::clone(&lib), 9);
        listened.apply(Command::Configure(lib.mix(&settings_with(
            "default",
            100,
            fades,
            &[],
        ))));
        listened.apply(Command::Listen(Listen {
            id: 1,
            music: lib.sound(&piece).unwrap(),
            win,
            lead: LEAD,
            win_frames: WIN_FRAMES,
            tail: TAIL,
        }));

        for index in 0..WIN_BLOCK + WIN_BLOCKS {
            if index == WIN_BLOCK {
                real.apply(Command::Play(win));
            }
            let expected = block(&mut real);
            let heard = block(&mut listened);
            assert_eq!(heard, expected, "fades {fades}, block {index}");
            let phase = listened.listen_phase();
            match index {
                i if i + 1 == WIN_BLOCK => assert_eq!(phase, Some(Phase::Lead)),
                WIN_BLOCK => assert_eq!(phase, Some(Phase::Win)),
                _ => {}
            }
        }
    }
}

#[test]
fn ending_the_listen_puts_the_game_music_back_as_it_was() {
    let lib = library();
    let mut engine = engine_with(&lib, true);
    let game = engine.current_music().map(str::to_owned);
    assert!(game.is_some());

    engine.apply(listen(&lib, 1));
    assert_eq!(engine.current_music(), Some("calm_001"));

    block(&mut engine);
    engine.apply(Command::EndAudition);
    assert!(!engine.listen_active());
    assert_eq!(engine.current_music().map(str::to_owned), game);
    assert_eq!(engine.finished_audition(), 1);
}

#[test]
fn ending_the_listen_resumes_the_game_music_at_the_saved_position() {
    let lib = library();
    let mut engine = engine_with(&lib, true);
    render(&mut engine, 3);
    let game = engine.current_music().map(str::to_owned);
    let saved = engine.music.position();
    assert!(saved.is_some_and(|position| position > 0));

    engine.apply(listen(&lib, 1));
    assert!(engine.listen_active());
    render(&mut engine, 2);
    engine.apply(Command::EndAudition);

    assert_eq!(engine.current_music().map(str::to_owned), game);
    assert_eq!(engine.music.position(), saved);
    render(&mut engine, 2);
    assert_eq!(
        engine.music.position(),
        saved.map(|position| position + 2 * INTERNAL_BLOCK as u64)
    );
}

#[test]
fn stopping_the_listen_in_the_win_or_the_cut_resumes_the_saved_position() {
    let lib = library();
    for stop_in in [Phase::Win, Phase::Cut] {
        let mut engine = engine_with(&lib, true);
        render(&mut engine, 2);
        let game = engine.current_music().map(str::to_owned);
        let saved = engine.music.position();
        assert!(saved.is_some_and(|position| position > 0), "{stop_in:?}");

        engine.apply(listen(&lib, 1));
        run_until(&mut engine, stop_in);
        engine.apply(Command::EndAudition);

        assert!(!engine.listen_active(), "{stop_in:?}");
        assert_eq!(
            engine.current_music().map(str::to_owned),
            game,
            "{stop_in:?}"
        );
        assert_eq!(engine.music.position(), saved, "{stop_in:?}");
    }
}

#[test]
fn a_listen_that_ends_by_itself_resumes_the_game_music_at_the_saved_position() {
    let lib = library();
    for fades in [true, false] {
        let mut engine = engine_with(&lib, fades);
        render(&mut engine, 2);
        let game = engine.current_music().map(str::to_owned);
        let saved = engine.music.position();
        assert!(saved.is_some_and(|position| position > 0), "fades {fades}");

        engine.apply(listen(&lib, 4));
        let steps = phases_until_over(&mut engine);

        assert_eq!(steps.last(), Some(&None), "fades {fades}");
        assert_eq!(engine.current_music().map(str::to_owned), game);
        assert_eq!(
            engine.music.position(),
            saved.map(|position| position + INTERNAL_BLOCK as u64),
            "fades {fades}"
        );
    }
}

#[test]
fn a_listen_after_the_game_music_finished_keeps_the_playlist_fallback() {
    let lib = library();
    let mut engine = engine_with(&lib, true);
    let mut finished = None;
    for _ in 0..10_000 {
        block(&mut engine);
        if engine.music.position().is_none() && engine.current_music().is_some() {
            finished = engine.current_music().map(str::to_owned);
            break;
        }
    }
    let Some(finished) = finished else {
        panic!("the game music never finished");
    };

    engine.apply(listen(&lib, 2));
    engine.apply(Command::EndAudition);

    assert!(!engine.listen_active());
    assert!(engine.current_music().is_some());
    assert_ne!(engine.current_music().map(str::to_owned), Some(finished));
}

#[test]
fn a_listen_ends_by_itself_and_restores_the_game_music() {
    let lib = library();
    let mut engine = engine_with(&lib, false);
    let game = engine.current_music().map(str::to_owned);

    engine.apply(listen(&lib, 4));
    let steps = phases_until_over(&mut engine);
    assert_eq!(steps.last(), Some(&None));
    assert_eq!(engine.current_music().map(str::to_owned), game);
}

#[test]
fn an_audition_or_a_new_listen_replaces_a_running_listen() {
    let lib = library();
    let mut engine = engine_with(&lib, true);

    engine.apply(listen(&lib, 1));
    block(&mut engine);
    engine.apply(listen(&lib, 2));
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
    let mut engine = engine_with(&lib, true);
    engine.apply(listen(&lib, 1));
    block(&mut engine);

    let music_off = settings_with("default", 100, true, &[("music", false, 100)]);
    engine.apply(Command::Configure(lib.mix(&music_off)));
    assert!(engine.listen_active());
    assert_eq!(engine.current_music(), Some("calm_001"));
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |acc, s| acc.max(s.abs()))
}

fn render(engine: &mut Engine, blocks: usize) -> Vec<f32> {
    (0..blocks).flat_map(|_| block(engine)).collect()
}

fn fades(on: bool) -> Settings {
    settings_with("default", 100, on, &[])
}

#[test]
fn each_timed_phase_lasts_its_configured_blocks() {
    let lib = library();
    let mut engine = engine_with(&lib, true);
    engine.apply(listen(&lib, 1));

    let (mut lead, mut win, mut tail) = (0, 0, 0);
    for _ in 0..BLOCKS_LIMIT {
        if !engine.listen_active() {
            break;
        }
        block(&mut engine);
        match engine.listen_phase() {
            Some(Phase::Lead) => lead += 1,
            Some(Phase::Win) => win += 1,
            Some(Phase::Tail) => tail += 1,
            _ => {}
        }
    }
    assert_eq!(lead, LEAD as usize / INTERNAL_BLOCK);
    assert_eq!(win, WIN_BLOCKS);
    assert_eq!(tail, TAIL as usize / INTERNAL_BLOCK);
}

#[test]
fn stopping_in_the_win_or_the_cut_restores_the_game_music_at_full_level() {
    let lib = library();
    for stop_in in [Phase::Win, Phase::Cut] {
        let mut engine = engine_with(&lib, true);
        engine.apply(listen(&lib, 1));
        run_until(&mut engine, stop_in);
        engine.apply(Command::EndAudition);

        let after = render(&mut engine, 100);
        assert!(!engine.listen_active(), "{stop_in:?}");
        assert_eq!(engine.music_fade, 1.0, "{stop_in:?}");
        assert!(!engine.is_win_playing(), "{stop_in:?}");
        assert!(peak(&after[after.len() - 2048..]) > 1e-3, "{stop_in:?}");
    }
}

#[test]
fn a_natural_end_leaves_the_game_music_at_full_level_and_playing() {
    let lib = library();
    let mut engine = engine_with(&lib, true);
    engine.apply(listen(&lib, 1));
    phases_until_over(&mut engine);

    let after = render(&mut engine, 100);
    assert_eq!(engine.music_fade, 1.0);
    assert!(!engine.is_win_playing());
    assert!(peak(&after[after.len() - 2048..]) > 1e-3);
}

#[test]
fn a_configure_during_the_win_with_the_win_channel_off_does_not_cut_the_win() {
    let lib = library();
    let mut engine = engine_with(&lib, true);
    engine.apply(listen(&lib, 1));
    run_until(&mut engine, Phase::Win);

    let win_off = settings_with("default", 100, true, &[("win", false, 100)]);
    engine.apply(Command::Configure(lib.mix(&win_off)));
    block(&mut engine);
    assert!(engine.is_win_playing());
    assert_eq!(engine.listen_phase(), Some(Phase::Win));
    assert_eq!(
        phases_until_over(&mut engine),
        [Some(Phase::Win), Some(Phase::Cut), Some(Phase::Tail), None]
    );
}

#[test]
fn a_configure_during_the_cut_does_not_lift_the_fade_out_of_the_win() {
    let lib = library();
    let mut engine = engine_with(&lib, true);
    engine.apply(listen(&lib, 1));
    run_until(&mut engine, Phase::Cut);

    engine.apply(Command::Configure(lib.mix(&fades(true))));
    assert_eq!(engine.win_gain.target(), 0.0);
    for _ in 0..20 {
        block(&mut engine);
    }
    assert_eq!(engine.listen_phase(), Some(Phase::Tail));
}

#[test]
fn toggling_fades_during_the_win_follows_the_setting_without_cutting_the_music() {
    let lib = library();
    let mut engine = engine_with(&lib, true);
    engine.apply(listen(&lib, 1));
    run_until(&mut engine, Phase::Win);
    render(&mut engine, 8);

    engine.apply(Command::Configure(lib.mix(&fades(false))));
    let mut phases = vec![engine.listen_phase()];
    while engine.listen_active() {
        block(&mut engine);
        if matches!(engine.listen_phase(), Some(Phase::Win | Phase::Cut)) {
            assert!(!engine.music.is_finished());
        }
        if phases.last() != Some(&engine.listen_phase()) {
            phases.push(engine.listen_phase());
        }
    }
    assert_eq!(
        phases,
        [Some(Phase::Win), Some(Phase::Cut), Some(Phase::Tail), None]
    );
}

#[test]
fn a_listen_that_ends_restores_the_playlist_when_the_game_piece_left_it() {
    let lib = library();
    let only_jazz = settings_with(
        "default",
        100,
        true,
        &[
            ("calm", false, 100),
            ("pop", false, 100),
            ("electro", false, 100),
        ],
    );
    let mut engine = Engine::new(Arc::clone(&lib), 9);
    engine.apply(Command::Configure(lib.mix(&only_jazz)));
    engine.apply(Command::Scene(lib.tag("in-game")));
    assert_eq!(engine.current_music(), Some("jazz_001"));

    engine.apply(listen(&lib, 1));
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
    engine.apply(Command::EndAudition);

    assert_eq!(engine.current_music(), Some("calm_001"));
    let after = render(&mut engine, 100);
    assert!(peak(&after[after.len() - 2048..]) > 1e-3);
}

#[test]
fn a_win_played_by_the_game_ends_a_listen() {
    let lib = library();
    let mut engine = engine_with(&lib, true);
    engine.apply(listen(&lib, 1));
    block(&mut engine);

    engine.apply(Command::Play(lib.sound("trumpets_1").unwrap()));
    assert!(!engine.listen_active());
    assert!(engine.is_win_playing());
}

#[test]
fn stopping_the_music_or_the_win_by_tag_ends_a_listen_and_other_tags_do_not() {
    let lib = library();
    let mut engine = engine_with(&lib, true);
    engine.apply(listen(&lib, 1));
    block(&mut engine);
    engine.apply(Command::Stop(lib.tag("board").unwrap()));
    assert!(engine.listen_active());
    engine.apply(Command::Stop(lib.tag("music").unwrap()));
    assert!(!engine.listen_active());

    engine.apply(listen(&lib, 2));
    run_until(&mut engine, Phase::Win);
    engine.apply(Command::Stop(lib.tag("win").unwrap()));
    assert!(!engine.listen_active());
}

#[test]
fn a_real_win_still_sounding_when_a_listen_starts_is_stopped() {
    let lib = library();
    let mut engine = engine_with(&lib, true);
    engine.apply(Command::Play(lib.sound("trumpets_1").unwrap()));
    render(&mut engine, 2);
    assert!(engine.is_win_playing());

    engine.apply(listen(&lib, 1));
    render(&mut engine, 4);
    assert!(engine.listen_active());
    assert!(!engine.is_win_playing());
}
