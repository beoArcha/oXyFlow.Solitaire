//! Temporary measuring harness for P6-14; removed before the pull request.

use crate::game::{DrawCount, Variant, deal};
use crate::solver::klondike::Position;
use crate::solver::search::{Model, Strategy, run};
use crate::solver::tests::no_finish;
use crate::solver::{SolveBudget, Verdict, solve_report};
use std::time::Instant;

fn tag(verdict: &Verdict) -> char {
    match verdict {
        Verdict::Winnable { .. } => 'W',
        Verdict::Unwinnable => 'U',
        Verdict::Unknown => '?',
    }
}

fn position(variant: Variant, seed: u64) -> Position {
    let game = deal(variant, seed);
    let draw = match variant {
        Variant::Klondike(draw) => draw,
        _ => DrawCount::One,
    };
    Position::from_piles(draw, &game.piles()).unwrap()
}

#[test]
#[ignore = "measurement: release build"]
fn klondike_seeds_0_to_199() {
    for draw in [DrawCount::One, DrawCount::Three] {
        let variant = Variant::Klondike(draw);
        let budget = SolveBudget::default_for(variant);
        let mut text = String::new();
        let mut winnable = 0;
        let mut unwinnable = 0;
        let mut unknown = 0;
        let mut total = 0.0_f64;
        let mut slowest = 0.0_f64;
        for seed in 0..200 {
            let started = Instant::now();
            let report = solve_report(variant, seed, budget);
            let ms = started.elapsed().as_secs_f64() * 1000.0;
            total += ms;
            slowest = slowest.max(ms);
            text.push(tag(&report.verdict));
            match report.verdict {
                Verdict::Winnable { .. } => winnable += 1,
                Verdict::Unwinnable => unwinnable += 1,
                Verdict::Unknown => unknown += 1,
            }
            println!(
                "{draw:?} {seed} {} {} {ms:.0}",
                tag(&report.verdict),
                report.nodes
            );
        }
        println!("{draw:?} 0-199 {text}");
        println!(
            "{draw:?} 0-199 winnable {winnable} unwinnable {unwinnable} unknown {unknown} avg {:.0} ms slowest {:.0} ms",
            total / 200.0,
            slowest
        );
        let first50 = &text[..50];
        let unknown50 = first50.chars().filter(|&c| c == '?').count();
        println!(
            "{draw:?} 0-49 unknown {:.0}% ({unknown50} of 50)",
            f64::from(u32::try_from(unknown50).unwrap_or(0)) * 2.0
        );
    }
}

#[test]
#[ignore = "measurement: release build"]
fn klondike_seeds_0_to_49() {
    for draw in [DrawCount::One, DrawCount::Three] {
        let variant = Variant::Klondike(draw);
        let budget = SolveBudget::default_for(variant);
        let mut unknown = Vec::new();
        let mut winnable = 0;
        let mut total = 0.0_f64;
        for seed in 0..50 {
            let started = Instant::now();
            let report = solve_report(variant, seed, budget);
            total += started.elapsed().as_secs_f64() * 1000.0;
            match report.verdict {
                Verdict::Winnable { .. } => winnable += 1,
                Verdict::Unwinnable => {}
                Verdict::Unknown => unknown.push(seed),
            }
        }
        println!(
            "{draw:?} 0-49 winnable {winnable} unknown {unknown:?} avg {:.0} ms",
            total / 50.0
        );
    }
}

#[test]
#[ignore = "diagnostic"]
fn draw3_unknowns_with_a_larger_budget() {
    let variant = Variant::Klondike(DrawCount::Three);
    for seed in [1, 3, 8, 15, 26, 28, 38, 47, 48] {
        let started = Instant::now();
        let report = solve_report(variant, seed, SolveBudget::nodes(400_000));
        println!(
            "seed {seed} {} {} nodes {:.0} ms",
            tag(&report.verdict),
            report.nodes,
            started.elapsed().as_secs_f64() * 1000.0
        );
    }
}

#[test]
#[ignore = "diagnostic"]
fn lost_deals() {
    for (draw, seeds) in [
        (DrawCount::One, [16, 21, 26, 33, 34, 35, 84, 103, 126, 138, 147, 155, 163, 170, 195, 197].to_vec()),
        (DrawCount::Three, [15, 18, 19, 29, 32, 33, 35, 44, 48, 71, 96, 109, 120, 126, 138, 139, 141, 143, 168, 170, 186].to_vec()),
    ] {
        let variant = Variant::Klondike(draw);
        for seed in seeds {
            let root = position(variant, seed);
            let mut steps = Vec::new();
            root.steps(&mut steps);
            let searched = run(Strategy::DepthFirst, &root, 100_000, &no_finish);
            let first = match &searched.outcome {
                crate::solver::search::Outcome::Won(moves) => format!("{:?}", moves.first()),
                _ => "none".to_string(),
            };
            let scored: Vec<String> = steps
                .iter()
                .map(|&step| {
                    let mut child = root.clone();
                    let mut sink = Vec::new();
                    child.apply(step, &mut sink);
                    format!("{step:?}={}", child.score())
                })
                .collect();
            println!("{draw:?} {seed} dfs first {first}; children {scored:?}");
        }
    }
}

