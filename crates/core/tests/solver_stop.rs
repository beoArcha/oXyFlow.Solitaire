//! The cooperative stop of the solver (P8-59): every driver asks the stop signal every
//! `STOP_POLL_NODES` positions, ends with `Unknown` and `stopped: true` at the first `true`, and
//! keeps asking on time across the jumps of the node count between the phases of a search.

use oxysol_core::solver::{STOP_POLL_NODES, solve_report};
use oxysol_core::{
    DrawCount, FreeCellRules, PyramidRules, Report, SolveBudget, SuitCount, Variant, Verdict,
    solve_stoppable,
};
use std::cell::Cell;

fn stopped_at_poll(variant: Variant, seed: u64, poll: u32) -> Report {
    let asked = Cell::new(0u32);
    let stop = || {
        asked.set(asked.get() + 1);
        asked.get() >= poll
    };
    let report = solve_stoppable(variant, seed, &[], SolveBudget::default_for(variant), &stop);
    assert_eq!(
        asked.get(),
        poll,
        "{variant:?} seed {seed} was asked after it stopped"
    );
    report
}

/// The node counts at which the search stops when the signal turns true at poll 1, 2, ..., `polls`.
/// Each must be a stopped `Unknown`, and each must come at most one interval after the one
/// before: the signal turned true right after the earlier poll.
fn assert_stops_within_one_interval(variant: Variant, seed: u64, polls: u32) -> Vec<u64> {
    let mut points = Vec::new();
    for poll in 1..=polls {
        let report = stopped_at_poll(variant, seed, poll);
        assert!(report.stopped, "{variant:?} seed {seed} poll {poll}");
        assert_eq!(report.verdict, Verdict::Unknown);
        points.push(report.nodes);
    }
    assert!(points[0] <= STOP_POLL_NODES, "{variant:?}: {points:?}");
    for pair in points.windows(2) {
        assert!(
            pair[0] < pair[1] && pair[1] - pair[0] <= STOP_POLL_NODES,
            "{variant:?} seed {seed}: stop points {points:?}"
        );
    }
    points
}

#[test]
fn the_depth_first_search_stops_within_one_interval() {
    assert_stops_within_one_interval(Variant::Pyramid(PyramidRules::Relaxed), 0, 4);
}

#[test]
fn the_best_first_search_stops_within_one_interval() {
    assert_stops_within_one_interval(Variant::FreeCell(FreeCellRules::Classic), 10, 4);
}

#[test]
fn klondike_stops_across_the_jump_from_its_depth_first_probe_to_best_first() {
    let points = assert_stops_within_one_interval(Variant::Klondike(DrawCount::One), 1, 8);
    assert!(
        points.last().is_some_and(|&last| last > 5_000),
        "the stops never left the depth-first probe: {points:?}"
    );
}

#[test]
fn spider_stops_in_its_weighted_phase_and_across_the_jump_into_its_beam() {
    let points = assert_stops_within_one_interval(Variant::Spider(SuitCount::Two), 3, 18);
    assert!(
        points.last().is_some_and(|&last| last > 15_000),
        "the stops never left the weighted phase: {points:?}"
    );
}

#[test]
fn a_signal_that_never_stops_changes_neither_verdict_nor_node_count() {
    let cases = [
        (Variant::Klondike(DrawCount::One), 1),
        (Variant::Spider(SuitCount::Two), 3),
        (Variant::FreeCell(FreeCellRules::Classic), 12),
        (Variant::Golf, 8),
    ];
    for (variant, seed) in cases {
        let budget = SolveBudget::default_for(variant);
        let asked = Cell::new(0u32);
        let never = || {
            asked.set(asked.get() + 1);
            false
        };
        let report = solve_stoppable(variant, seed, &[], budget, &never);
        assert_eq!(report, solve_report(variant, seed, budget));
        assert!(asked.get() > 0, "{variant:?} never asked the signal");
        assert!(
            u64::from(asked.get()) >= report.nodes / STOP_POLL_NODES,
            "{variant:?}: {} polls for {} nodes",
            asked.get(),
            report.nodes
        );
    }
}
