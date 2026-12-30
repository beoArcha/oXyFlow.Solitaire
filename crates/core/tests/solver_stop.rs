//! The cooperative stop of the solver (P8-59): every driver asks the stop signal every
//! `STOP_POLL_NODES` candidate positions, ends with `Unknown` and `stopped: true` at the first `true`, and
//! keeps asking on time across the jumps of the node count between the phases of a search.

use oxysol_core::solver::{STOP_POLL_NODES, solve_report};
use oxysol_core::{
    DrawCount, FreeCellRules, MonteCarloRules, PyramidRules, Report, ScorpionRules, SolveBudget,
    SuitCount, Variant, Verdict, YukonRules, solve_stoppable,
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

/// Stops the search at poll 1, 2, 3, ... until it stops past `past` nodes. Each stop must be a
/// stopped `Unknown` and come at most one interval of nodes after the one before: the signal
/// turned true right after the earlier poll, and a node is counted only for a candidate, so the
/// interval of candidates bounds the nodes too.
fn assert_stops_within_one_interval(variant: Variant, seed: u64, past: u64) {
    let mut before = 0;
    let mut poll = 1;
    while before <= past {
        let report = stopped_at_poll(variant, seed, poll);
        assert!(
            report.stopped,
            "{variant:?} seed {seed} ended before poll {poll}"
        );
        assert_eq!(report.verdict, Verdict::Unknown);
        assert!(
            before <= report.nodes && report.nodes - before <= STOP_POLL_NODES,
            "{variant:?} seed {seed}: poll {poll} stopped at {} nodes, the one before at {before}",
            report.nodes
        );
        before = report.nodes;
        poll += 1;
    }
}

#[test]
fn the_depth_first_search_stops_within_one_interval() {
    assert_stops_within_one_interval(Variant::Pyramid(PyramidRules::Classic), 7, 3_000);
    let monte_carlo = Variant::MonteCarlo(MonteCarloRules::Classic);
    assert_stops_within_one_interval(monte_carlo, 192, 3_000);
    let thirteens = Variant::MonteCarlo(MonteCarloRules::Thirteens);
    assert_stops_within_one_interval(thirteens, 16, 3_000);
}

#[test]
fn the_best_first_search_stops_within_one_interval() {
    assert_stops_within_one_interval(Variant::FreeCell(FreeCellRules::Classic), 10, 3_000);
    assert_stops_within_one_interval(Variant::Pyramid(PyramidRules::Relaxed), 7, 3_000);
    assert_stops_within_one_interval(Variant::Yukon(YukonRules::Australian), 4, 3_000);
    assert_stops_within_one_interval(Variant::Scorpion(ScorpionRules::Classic), 19, 3_000);
    assert_stops_within_one_interval(Variant::Scorpion(ScorpionRules::Wasp), 88, 3_000);
    assert_stops_within_one_interval(Variant::Scorpion(ScorpionRules::ThreeBlindMice), 13, 3_000);
    assert_stops_within_one_interval(Variant::Canfield, 6, 3_000);
}

/// The depth-first probe of Klondike and Yukon ends at 5,000 nodes and best-first goes on from
/// there.
#[test]
fn klondike_stops_across_the_jump_from_its_depth_first_probe_to_best_first() {
    assert_stops_within_one_interval(Variant::Klondike(DrawCount::One), 1, 5_000);
    assert_stops_within_one_interval(Variant::Yukon(YukonRules::Classic), 5, 5_000);
}

/// The weighted first phase of Spider ends at 15,000 nodes and the beam goes on from there.
#[test]
fn spider_stops_in_its_weighted_phase_and_across_the_jump_into_its_beam() {
    assert_stops_within_one_interval(Variant::Spider(SuitCount::Two), 3, 15_000);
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
