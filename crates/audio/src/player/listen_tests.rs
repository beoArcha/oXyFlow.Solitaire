use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::fake_device_tests::FakeScript;
use super::tests::running_player;
use crate::engine::ListenPlan;
use crate::test_support::{RATE, settings_with};

const SECOND: usize = RATE as usize;
const SHORT: Duration = Duration::from_millis(200);

fn script() -> FakeScript {
    let script = FakeScript::default();
    script.push_ok(RATE);
    script
}

fn plan() -> ListenPlan<'static> {
    ListenPlan {
        music: "calm_001",
        win: "trumpets_1",
        lead: SHORT,
        win_for: SHORT,
        tail: SHORT,
    }
}

fn is_heard(samples: &[f32]) -> bool {
    samples.iter().any(|s| s.abs() > 1e-4)
}

#[test]
fn a_listen_runs_from_the_request_until_it_ends_by_itself_or_is_ended() {
    let script = script();
    let mut player = running_player(&script, Arc::new(Mutex::new(Vec::new())), 5);
    player.configure(&settings_with("default", 100, true, &[]));
    assert!(!player.is_auditioning());

    player.listen(&plan());
    assert!(player.is_auditioning());
    let handle = script.handle(0);
    assert!(is_heard(&handle.pull(2048)));
    assert!(player.is_auditioning());
    handle.pull(SECOND);
    assert!(!player.is_auditioning());

    player.listen(&plan());
    handle.pull(2048);
    assert!(player.is_auditioning());
    player.end_audition();
    assert!(!player.is_auditioning());
}

#[test]
fn a_listen_of_an_unknown_piece_starts_nothing() {
    let script = script();
    let mut player = running_player(&script, Arc::new(Mutex::new(Vec::new())), 5);
    player.configure(&settings_with("default", 100, true, &[]));

    player.listen(&ListenPlan {
        music: "no_such_piece",
        ..plan()
    });
    assert!(!player.is_auditioning());
}
