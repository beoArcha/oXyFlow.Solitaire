use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::active::IDLE_PAUSE_DELAY;
use super::fake_device_tests::FakeScript;
use super::queue::{QUEUE_CAPACITY, command_channel};
use super::shared::NoticeKind;
use super::tests::{finish_reopen, running_player};
use crate::engine::{Audition, Command, Engine, MAX_CLIPS, PlaylistState, SeekAudition};
use crate::player::queue::CallbackProcessor;
use crate::player::shared::CallbackShared;
use crate::test_support::{RATE, TestBundle, load_bundle, settings_with};

const CLIP: [(&str, Duration); 1] = [("jazz_001", Duration::from_millis(200))];
const SECOND: usize = RATE as usize;

fn script() -> FakeScript {
    let script = FakeScript::default();
    script.push_ok(RATE);
    script
}

fn is_heard(samples: &[f32]) -> bool {
    samples.iter().any(|s| s.abs() > 1e-4)
}

#[test]
fn an_audition_runs_from_the_request_until_it_ends_by_itself_or_is_ended() {
    let script = script();
    let mut player = running_player(&script, Arc::new(Mutex::new(Vec::new())), 5);
    player.configure(&settings_with(
        "default",
        100,
        true,
        &[("music", false, 100)],
    ));
    assert!(!player.is_auditioning());

    player.audition(&CLIP);
    assert!(player.is_auditioning());
    assert!(is_heard(&script.handle(0).pull(2048)));
    assert!(player.is_auditioning());
    script.handle(0).pull(SECOND);
    assert!(!player.is_auditioning());

    player.audition(&CLIP);
    script.handle(0).pull(2048);
    player.end_audition();
    assert!(!player.is_auditioning());
    script.handle(0).pull(2048);
    assert!(!is_heard(&script.handle(0).pull(2048)));
    assert!(!player.is_auditioning());
}

#[test]
fn an_audition_wakes_a_paused_output_and_survives_a_full_queue() {
    let script = script();
    let mut player = running_player(&script, Arc::new(Mutex::new(Vec::new())), 5);
    let quiet = settings_with("default", 100, true, &[("music", false, 100)]);
    player.configure(&quiet);
    let handle = script.handle(0);
    handle.pull(256);
    let now = Instant::now();
    player.tick(now);
    player.tick(now + IDLE_PAUSE_DELAY);
    assert!(player.is_paused());
    for _ in 0..=QUEUE_CAPACITY {
        player.configure(&quiet);
    }

    player.audition(&CLIP);
    assert!(!player.is_paused());
    handle.pull(256);
    assert!(player.is_auditioning());
    player.tick(now + IDLE_PAUSE_DELAY);
    assert!(is_heard(&handle.pull(2048)));
}

#[test]
fn a_lost_output_ends_the_audition_and_the_reopened_one_does_not_take_it_up() {
    let script = script();
    let mut player = running_player(&script, Arc::new(Mutex::new(Vec::new())), 5);
    player.configure(&settings_with(
        "default",
        100,
        true,
        &[("music", false, 100)],
    ));
    player.audition(&CLIP);
    script.handle(0).pull(256);
    script
        .handle(0)
        .emit_error(NoticeKind::DeviceNotAvailable, None);
    assert!(!player.is_running());
    assert!(!player.is_auditioning());
    script.push_ok(RATE);
    let now = Instant::now();
    player.tick(now);
    assert!(!player.is_auditioning());
    finish_reopen(&mut player, now);
    assert!(player.is_running());
    assert!(!player.is_auditioning());
    assert!(!is_heard(&script.handle(1).pull(2048)));

    player.audition(&CLIP);
    assert!(player.is_auditioning());
    assert!(is_heard(&script.handle(1).pull(2048)));
}

#[test]
fn a_full_queue_keeps_the_mix_an_audition_starts_with_ahead_of_it() {
    let lib = load_bundle(&TestBundle::new());
    let [first, second, third, fourth] = [10, 20, 30, 40].map(|level| {
        let settings = settings_with("default", level, true, &[]);
        Command::Configure(lib.mix(&settings))
    });
    let audition = |id| {
        Command::Audition(Audition {
            id,
            clips: [None; MAX_CLIPS],
        })
    };
    let scene = Command::Scene(None);
    let waiting = |commands: &[Command]| {
        let (mut sender, rx) = command_channel(1);
        for &command in [scene].iter().chain(commands) {
            sender.send(command).expect("an open channel");
        }
        rx.try_recv().expect("the command that filled the queue");
        let mut order = Vec::new();
        while sender.backlog_len() > 0 {
            sender.flush().expect("an open channel");
            order.extend(rx.try_recv());
        }
        order
    };

    let around = [first, second, audition(1), third, scene, fourth];
    assert_eq!(waiting(&around), [second, audition(1), scene, fourth]);
    let replaced = [first, audition(1), second, audition(2), third];
    assert_eq!(waiting(&replaced), [second, audition(2), third]);
    let ended = [first, audition(1), second, Command::EndAudition];
    assert_eq!(waiting(&ended), [second, Command::EndAudition]);
    let repeated = around.repeat(100);
    assert_eq!(waiting(&repeated), [second, audition(1), scene, fourth]);
}

#[test]
fn rapid_seeks_coalesce_in_backlog_and_in_callback_so_the_last_place_wins() {
    let lib = Arc::new(load_bundle(&TestBundle::new()));
    let mut clips = [None; MAX_CLIPS];
    clips[0] = lib.clip("jazz_001", Duration::from_secs(10));
    let audition = Command::Audition(Audition { id: 1, clips });
    let seek = |pos: u64| {
        Command::SeekAudition(SeekAudition {
            id: 1,
            position: pos,
        })
    };
    let (mut sender, rx) = command_channel(1);
    sender.send(audition).expect("open channel");
    for step in 1..=200u64 {
        sender.send(seek(step * 100)).expect("open channel");
    }
    assert_eq!(sender.backlog_len(), 1);
    assert!(matches!(rx.try_recv(), Ok(Command::Audition(_))));
    sender.flush().expect("open channel");
    assert_eq!(sender.backlog_len(), 0);
    assert_eq!(rx.try_recv(), Ok(seek(20_000)));
    assert!(rx.try_recv().is_err());

    sender.send(seek(5_000)).expect("open channel");
    sender.send(Command::EndAudition).expect("open channel");
    assert_eq!(sender.backlog_len(), 1);

    let (mut sender, rx) = command_channel(QUEUE_CAPACITY);
    let shared = Arc::new(CallbackShared::new(PlaylistState::new(1)));
    let mut engine = Engine::new(Arc::clone(&lib), 1);
    engine.apply(Command::Configure(lib.mix(&settings_with(
        "default",
        100,
        true,
        &[("music", false, 100)],
    ))));
    let mut processor = CallbackProcessor::new(engine, rx, shared);
    sender.send(audition).expect("open channel");
    for step in 1..=50u64 {
        sender.send(seek(step * 1_000)).expect("open channel");
    }
    processor.process_commands();
    assert_eq!(processor.engine().audition_position(), Some(50_000));
}
