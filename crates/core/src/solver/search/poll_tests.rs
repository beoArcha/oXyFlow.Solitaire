use super::Poll;
use crate::solver::STOP_POLL_NODES;
use std::cell::Cell;

#[test]
fn a_poll_asks_at_its_start_and_then_once_per_interval() {
    let asked = Cell::new(0u32);
    let stop = || {
        asked.set(asked.get() + 1);
        false
    };
    let start = 777;
    let mut poll = Poll::starting_at(&stop, start);
    for nodes in start..start + 2 * STOP_POLL_NODES {
        assert!(!poll.stopped(nodes));
    }
    assert_eq!(asked.get(), 2);
}

#[test]
fn a_poll_asks_at_once_after_a_jump_over_its_turn() {
    let asked = Cell::new(0u32);
    let stop = || {
        asked.set(asked.get() + 1);
        asked.get() == 2
    };
    let mut poll = Poll::starting_at(&stop, 1);
    assert!(!poll.stopped(1));
    assert!(!poll.stopped(2));
    assert!(poll.stopped(1 + 3 * STOP_POLL_NODES + 5));
    assert_eq!(asked.get(), 2);
}
