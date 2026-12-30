//! The public contract: pinned winnable and unwinnable deals, verified move lists, the budget and
//! determinism. Seeds were found with the solver itself; the node counts are the cost of the pin.

use crate::game::{
    DrawCount, FreeCellCells, FreeCellRules, GameOptions, MonteCarloRules, PyramidRules,
    ScorpionRules, StockPasses, SuitCount, Variant, YukonRules, deal,
};
use crate::solver::{
    SolveBudget, Verdict, default_budget, default_budget_with, has_model, is_heavy_search,
    replays_to_win, replays_to_win_with, solve, solve_from_with, solve_report, solve_report_with,
    solve_stoppable, solve_stoppable_with, solve_with,
};

const KLONDIKE_1: Variant = Variant::Klondike(DrawCount::One);
const KLONDIKE_3: Variant = Variant::Klondike(DrawCount::Three);
const SPIDER_1: Variant = Variant::Spider(SuitCount::One);
const SPIDER_2: Variant = Variant::Spider(SuitCount::Two);
const SPIDER_4: Variant = Variant::Spider(SuitCount::Four);
const FREECELL: Variant = Variant::FreeCell(FreeCellRules::Classic);
const BAKERS_GAME: Variant = Variant::FreeCell(FreeCellRules::BakersGame);
const EIGHT_OFF: Variant = Variant::FreeCell(FreeCellRules::EightOff);
const SEAHAVEN_TOWERS: Variant = Variant::FreeCell(FreeCellRules::SeahavenTowers);
const RELAXED: Variant = Variant::Pyramid(PyramidRules::Relaxed);
const CLASSIC: Variant = Variant::Pyramid(PyramidRules::Classic);
const YUKON: Variant = Variant::Yukon(YukonRules::Classic);
const RUSSIAN: Variant = Variant::Yukon(YukonRules::Russian);
const ALASKA: Variant = Variant::Yukon(YukonRules::Alaska);
const MOOSEHIDE: Variant = Variant::Yukon(YukonRules::Moosehide);
const AUSTRALIAN: Variant = Variant::Yukon(YukonRules::Australian);
const SCORPION: Variant = Variant::Scorpion(ScorpionRules::Classic);
const WASP: Variant = Variant::Scorpion(ScorpionRules::Wasp);
const THREE_BLIND_MICE: Variant = Variant::Scorpion(ScorpionRules::ThreeBlindMice);
const GOLF: Variant = Variant::Golf;
const TRIPEAKS: Variant = Variant::TriPeaks;
const CANFIELD: Variant = Variant::Canfield;
const MONTE_CARLO: Variant = Variant::MonteCarlo(MonteCarloRules::Classic);
const THIRTEENS: Variant = Variant::MonteCarlo(MonteCarloRules::Thirteens);
const NESTOR: Variant = Variant::Nestor;

/// Deals the solver wins, with the positions that win them.
pub(crate) const WINNABLE: [(Variant, u64, u64); 36] = [
    (KLONDIKE_1, 71, 42),
    (KLONDIKE_1, 111, 63),
    (KLONDIKE_3, 156, 45),
    (SPIDER_1, 160, 160),
    (SPIDER_2, 286, 3579),
    (SPIDER_4, 45, 12756),
    (FREECELL, 128, 266),
    (FREECELL, 253, 294),
    (BAKERS_GAME, 0, 323),
    (EIGHT_OFF, 0, 462),
    (SEAHAVEN_TOWERS, 0, 910),
    (RELAXED, 113, 56),
    (CLASSIC, 113, 180),
    (CLASSIC, 160, 333),
    (YUKON, 1, 44),
    (YUKON, 7, 4254),
    (RUSSIAN, 18, 47),
    (ALASKA, 13, 94),
    (MOOSEHIDE, 4, 49),
    (AUSTRALIAN, 22, 1224),
    (AUSTRALIAN, 15, 247),
    (SCORPION, 3, 176),
    (WASP, 0, 542),
    (THREE_BLIND_MICE, 3, 230),
    (GOLF, 7, 247),
    (GOLF, 9, 618),
    (TRIPEAKS, 0, 46),
    (TRIPEAKS, 8, 915),
    (CANFIELD, 2, 210),
    (CANFIELD, 1, 3679),
    (MONTE_CARLO, 1, 100),
    (MONTE_CARLO, 21, 1232),
    (THIRTEENS, 18, 87),
    (THIRTEENS, 16, 8529),
    (NESTOR, 1, 53),
    (NESTOR, 22, 222),
];

/// Deals whose search space the solver exhausts without a win. No Moosehide deal among seeds 0 to
/// 999 is proven unwinnable; its dead position is pinned in the Yukon model tests.
const UNWINNABLE: [(Variant, u64); 24] = [
    (KLONDIKE_1, 20),
    (KLONDIKE_3, 163),
    (KLONDIKE_3, 274),
    (CLASSIC, 49),
    (CLASSIC, 291),
    (YUKON, 24),
    (RUSSIAN, 12),
    (ALASKA, 10),
    (AUSTRALIAN, 42),
    (SCORPION, 0),
    (WASP, 1),
    (THREE_BLIND_MICE, 0),
    (GOLF, 29),
    (GOLF, 8),
    (TRIPEAKS, 3),
    (TRIPEAKS, 14),
    (CANFIELD, 14),
    (CANFIELD, 17),
    (MONTE_CARLO, 2),
    (MONTE_CARLO, 9),
    (THIRTEENS, 291),
    (THIRTEENS, 444),
    (NESTOR, 0),
    (NESTOR, 5),
];

fn budget(variant: Variant) -> SolveBudget {
    SolveBudget::default_for(variant)
}

#[test]
fn known_winnable_deals_are_won_with_verified_moves() {
    for (variant, seed, _) in WINNABLE {
        let Verdict::Winnable { moves } = solve(variant, seed, budget(variant)) else {
            panic!("{variant:?} seed {seed} should be winnable");
        };
        assert!(
            replays_to_win(variant, seed, &moves),
            "{variant:?} seed {seed}"
        );
        let mut game = deal(variant, seed);
        for mv in &moves {
            assert!(
                !game.is_won(),
                "{variant:?} seed {seed}: moves continue after the win"
            );
            game.apply(*mv).unwrap();
        }
        assert!(game.is_won());
    }
}

#[test]
fn known_unwinnable_deals_are_exhausted() {
    for (variant, seed) in UNWINNABLE {
        let report = solve_report(variant, seed, budget(variant));
        assert_eq!(
            report.verdict,
            Verdict::Unwinnable,
            "{variant:?} seed {seed}"
        );
        assert!(
            report.nodes < budget(variant).nodes,
            "{variant:?} seed {seed}: the space must be exhausted within the budget"
        );
    }
}

#[test]
#[ignore = "heavy: exhausts a Relaxed Pyramid deal in about 60,000 positions"]
fn a_relaxed_pyramid_deal_can_be_proven_unwinnable() {
    assert_eq!(solve(RELAXED, 170, budget(RELAXED)), Verdict::Unwinnable);
}

#[test]
fn the_budget_is_exact_and_a_tiny_one_gives_unknown() {
    for (variant, seed, nodes) in WINNABLE {
        let enough = solve_report(variant, seed, SolveBudget::nodes(nodes));
        assert!(
            matches!(enough.verdict, Verdict::Winnable { .. }),
            "{variant:?} seed {seed}"
        );
        assert_eq!(enough.nodes, nodes, "{variant:?} seed {seed}");
        let short = solve_report(variant, seed, SolveBudget::nodes(nodes - 1));
        assert_eq!(short.verdict, Verdict::Unknown, "{variant:?} seed {seed}");
        assert_eq!(short.nodes, nodes - 1, "{variant:?} seed {seed}");
    }
}

#[test]
fn a_budget_of_zero_or_one_never_proves_anything_about_a_hard_deal() {
    for (variant, seed, _) in WINNABLE {
        for nodes in [0, 1] {
            let report = solve_report(variant, seed, SolveBudget::nodes(nodes));
            assert_eq!(report.verdict, Verdict::Unknown, "{variant:?} seed {seed}");
            assert!(report.nodes <= nodes.max(1));
        }
    }
}

#[test]
fn the_same_input_gives_the_same_verdict_and_moves() {
    for variant in Variant::ALL {
        for seed in [3, 4, 5] {
            let small = SolveBudget::nodes(1_500);
            assert_eq!(
                solve_report(variant, seed, small),
                solve_report(variant, seed, small),
                "{variant:?} seed {seed}"
            );
        }
    }
}

#[test]
fn a_bigger_budget_keeps_the_same_winning_moves() {
    for (variant, seed, nodes) in WINNABLE {
        let at_cost = solve(variant, seed, SolveBudget::nodes(nodes));
        let roomy = solve(variant, seed, SolveBudget::nodes(nodes * 3));
        assert_eq!(at_cost, roomy, "{variant:?} seed {seed}");
    }
}

#[test]
fn replay_rejects_lists_that_do_not_win() {
    let Verdict::Winnable { moves } = solve(KLONDIKE_1, 71, budget(KLONDIKE_1)) else {
        panic!("seed 71 should be winnable");
    };
    assert!(!replays_to_win(KLONDIKE_1, 71, &[]));
    assert!(!replays_to_win(KLONDIKE_1, 71, &moves[..moves.len() - 1]));
    assert!(!replays_to_win(KLONDIKE_1, 72, &moves));
}

#[test]
fn default_budgets_are_set_for_every_variant_with_a_model() {
    for variant in Variant::ALL {
        match default_budget(variant) {
            Some(nodes) => {
                assert!(has_model(variant), "{variant:?}");
                assert_eq!(
                    SolveBudget::default_for(variant).nodes,
                    nodes,
                    "{variant:?}"
                );
                assert!(nodes >= 50_000, "{variant:?}");
            }
            None => {
                assert!(!has_model(variant), "{variant:?}");
                assert_eq!(SolveBudget::default_for(variant).nodes, 0, "{variant:?}");
            }
        }
    }
}

#[test]
fn variants_without_a_model_answer_unknown_at_zero_nodes_and_modeled_spend_nodes() {
    let unmodeled = [Variant::BelleLucie];
    for variant in unmodeled {
        assert!(!has_model(variant), "{variant:?}");
        assert_eq!(SolveBudget::default_for(variant).nodes, 0, "{variant:?}");
        let report = solve_report(variant, 1, SolveBudget::nodes(1_000));
        assert_eq!(report.verdict, Verdict::Unknown, "{variant:?}");
        assert_eq!(report.nodes, 0, "{variant:?}");
    }

    for variant in Variant::ALL.into_iter().filter(|v| !unmodeled.contains(v)) {
        assert!(has_model(variant), "{variant:?}");
    }
    for rules in [
        ScorpionRules::Classic,
        ScorpionRules::Wasp,
        ScorpionRules::ThreeBlindMice,
    ] {
        let report = solve_report(Variant::Scorpion(rules), 3, SolveBudget::nodes(1_000));
        assert!(report.nodes > 0, "{rules:?}");
    }
    for rules in [
        YukonRules::Classic,
        YukonRules::Russian,
        YukonRules::Alaska,
        YukonRules::Moosehide,
        YukonRules::Australian,
    ] {
        let report = solve_report(Variant::Yukon(rules), 1, SolveBudget::nodes(1_000));
        assert!(report.nodes > 0, "{rules:?}");
    }
}

#[test]
fn every_golf_winnable_verdict_of_seeds_0_to_49_replays_on_the_engine() {
    let budget = SolveBudget::nodes(100_000);
    let mut winnable = 0;
    for seed in 0..50 {
        if let Verdict::Winnable { moves } = solve(GOLF, seed, budget) {
            assert!(replays_to_win(GOLF, seed, &moves), "seed {seed}");
            winnable += 1;
        }
    }
    assert!(winnable >= 10, "only {winnable} of 50 proven winnable");
}

#[test]
fn every_tripeaks_winnable_verdict_of_seeds_0_to_49_replays_on_the_engine() {
    let budget = SolveBudget::nodes(100_000);
    let mut winnable = 0;
    for seed in 0..50 {
        if let Verdict::Winnable { moves } = solve(TRIPEAKS, seed, budget) {
            assert!(replays_to_win(TRIPEAKS, seed, &moves), "seed {seed}");
            winnable += 1;
        }
    }
    assert!(winnable >= 30, "only {winnable} of 50 proven winnable");
}

#[test]
fn verdicts_and_node_counts_are_pinned_after_moves_and_under_a_cap() {
    let after_moves = [
        (YUKON, 7u64, 2usize, 4252u64),
        (RUSSIAN, 18, 2, 47),
        (ALASKA, 13, 2, 92),
        (MOOSEHIDE, 4, 2, 48),
        (AUSTRALIAN, 15, 2, 247),
        (GOLF, 7, 2, 245),
        (TRIPEAKS, 8, 2, 913),
        (RELAXED, 113, 2, 53),
        (CLASSIC, 113, 2, 179),
        (CLASSIC, 160, 3, 332),
        (KLONDIKE_1, 71, 2, 42),
        (KLONDIKE_1, 111, 2, 63),
        (KLONDIKE_3, 156, 2, 45),
        (SPIDER_1, 160, 2, 158),
        (SPIDER_2, 286, 2, 3547),
        (SPIDER_4, 45, 2, 12738),
        (FREECELL, 128, 2, 257),
        (BAKERS_GAME, 0, 3, 313),
        (EIGHT_OFF, 0, 2, 443),
        (SEAHAVEN_TOWERS, 0, 2, 661),
        (CANFIELD, 1, 2, 3689),
        (MONTE_CARLO, 21, 2, 1230),
        (THIRTEENS, 18, 2, 85),
        (NESTOR, 22, 2, 220),
    ];
    for (variant, seed, prefix_len, expected_nodes) in after_moves {
        let Verdict::Winnable { moves } = solve(variant, seed, budget(variant)) else {
            panic!("{variant:?} seed {seed} should be winnable");
        };
        let played = &moves[..prefix_len];
        let report = solve_stoppable(variant, seed, played, budget(variant), &|| false);
        let Verdict::Winnable { moves: tail } = report.verdict else {
            panic!(
                "{variant:?} seed {seed} after {prefix_len} moves: {:?}",
                report.verdict
            );
        };
        assert!(
            replays_to_win(variant, seed, played.iter().chain(&tail)),
            "{variant:?} seed {seed}"
        );
        assert!(!report.stopped, "{variant:?} seed {seed}");
        assert_eq!(report.nodes, expected_nodes, "{variant:?} seed {seed}");
    }

    let bounded = [
        (YUKON, 7u64, 500u64),
        (RUSSIAN, 18, 10),
        (ALASKA, 13, 50),
        (MOOSEHIDE, 4, 20),
        (AUSTRALIAN, 22, 500),
        (GOLF, 7, 200),
        (TRIPEAKS, 8, 500),
        (RELAXED, 113, 10),
        (CLASSIC, 113, 100),
        (CLASSIC, 160, 332),
        (KLONDIKE_1, 111, 40),
        (KLONDIKE_3, 156, 30),
        (KLONDIKE_1, 47, 5_500),
        (KLONDIKE_3, 159, 5_500),
        (SPIDER_1, 160, 100),
        (SPIDER_2, 286, 500),
        (SPIDER_4, 45, 500),
        (SPIDER_4, 44, 16_000),
        (FREECELL, 128, 100),
        (BAKERS_GAME, 0, 100),
        (EIGHT_OFF, 0, 100),
        (SEAHAVEN_TOWERS, 0, 500),
        (SCORPION, 19, 500),
        (WASP, 88, 500),
        (THREE_BLIND_MICE, 13, 500),
        (CANFIELD, 1, 500),
        (MONTE_CARLO, 192, 500),
        (THIRTEENS, 16, 500),
        (NESTOR, 144, 200),
    ];
    for (variant, seed, cap) in bounded {
        let report = solve_report(variant, seed, SolveBudget::nodes(cap));
        assert_eq!(report.verdict, Verdict::Unknown, "{variant:?} seed {seed}");
        assert_eq!(report.nodes, cap, "{variant:?} seed {seed}");
        assert!(!report.stopped, "{variant:?} seed {seed}");
    }
}

#[test]
fn solve_with_options_narrows_to_variant_options() {
    let other_family = GameOptions {
        golf_wrap: true,
        freecell_cells: FreeCellCells::One,
        ..GameOptions::DEFAULT
    };
    let expected = solve_report(KLONDIKE_1, 71, budget(KLONDIKE_1));
    assert_eq!(
        solve_report_with(KLONDIKE_1, 71, other_family, budget(KLONDIKE_1)),
        expected
    );
    assert_eq!(
        solve_with(KLONDIKE_1, 71, other_family, budget(KLONDIKE_1)),
        expected.verdict
    );
    assert_eq!(
        solve_from_with(KLONDIKE_1, 71, other_family, &[], budget(KLONDIKE_1)),
        expected.verdict
    );
    assert_eq!(
        solve_stoppable_with(
            KLONDIKE_1,
            71,
            other_family,
            &[],
            budget(KLONDIKE_1),
            &|| false
        ),
        expected
    );
}

#[test]
fn freecell_cells_solutions_replay_on_deal_with_for_every_cell_count() {
    let cases: &[(FreeCellRules, FreeCellCells, &[u64])] = &[
        (FreeCellRules::Classic, FreeCellCells::One, &[13, 29]),
        (FreeCellRules::Classic, FreeCellCells::Two, &[24, 46, 1]),
        (FreeCellRules::Classic, FreeCellCells::Three, &[27, 4, 11]),
        (FreeCellRules::BakersGame, FreeCellCells::One, &[509, 947]),
        (FreeCellRules::BakersGame, FreeCellCells::Two, &[1, 27]),
        (FreeCellRules::BakersGame, FreeCellCells::Three, &[1, 11]),
    ];
    for &(rules, cells, seeds) in cases {
        let variant = Variant::FreeCell(rules);
        let options = GameOptions {
            freecell_cells: cells,
            ..GameOptions::DEFAULT
        };
        for &seed in seeds {
            let Verdict::Winnable { moves } = solve_with(variant, seed, options, budget(variant))
            else {
                panic!("{rules:?} {cells:?} seed {seed} should be winnable");
            };
            assert!(
                replays_to_win_with(variant, seed, options, &moves),
                "{rules:?} {cells:?} seed {seed}"
            );
        }
    }
}

#[test]
fn spider_deal_empty_solutions_replay_on_deal_with_across_all_suit_counts() {
    let deal_empty = GameOptions {
        spider_deal_empty: true,
        ..GameOptions::DEFAULT
    };
    let cases: &[(Variant, &[u64])] = &[
        (SPIDER_1, &[0, 1, 2]),
        (SPIDER_2, &[0, 1, 2]),
        (SPIDER_4, &[0, 2, 45]),
    ];
    for &(variant, seeds) in cases {
        for &seed in seeds {
            let Verdict::Winnable { moves } =
                solve_with(variant, seed, deal_empty, budget(variant))
            else {
                panic!("{variant:?} deal_empty seed {seed} should be winnable");
            };
            assert!(
                replays_to_win_with(variant, seed, deal_empty, &moves),
                "{variant:?} deal_empty seed {seed}"
            );
        }
    }
}

#[test]
fn klondike_options_solutions_replay_on_deal_with_across_both_draw_counts() {
    let passes_three = GameOptions {
        klondike_passes: StockPasses::Three,
        ..GameOptions::DEFAULT
    };
    let passes_one = GameOptions {
        klondike_passes: StockPasses::One,
        ..GameOptions::DEFAULT
    };
    let any_empty = GameOptions {
        klondike_any_empty: true,
        ..GameOptions::DEFAULT
    };
    let three_any = GameOptions {
        klondike_passes: StockPasses::Three,
        klondike_any_empty: true,
        ..GameOptions::DEFAULT
    };
    let one_any = GameOptions {
        klondike_passes: StockPasses::One,
        klondike_any_empty: true,
        ..GameOptions::DEFAULT
    };
    let cases: &[(Variant, GameOptions, &[u64])] = &[
        (KLONDIKE_1, passes_three, &[0, 5, 9]),
        (KLONDIKE_1, passes_one, &[11, 22, 40]),
        (KLONDIKE_1, any_empty, &[0, 1, 2]),
        (KLONDIKE_1, three_any, &[0, 1, 2]),
        (KLONDIKE_1, one_any, &[2, 3, 6]),
        (KLONDIKE_3, passes_three, &[0, 4, 5]),
        (KLONDIKE_3, passes_one, &[110]),
        (KLONDIKE_3, any_empty, &[0, 1, 2]),
        (KLONDIKE_3, three_any, &[0, 1, 2]),
        (KLONDIKE_3, one_any, &[1, 3, 6]),
    ];
    for &(variant, options, seeds) in cases {
        for &seed in seeds {
            let Verdict::Winnable { moves } = solve_with(variant, seed, options, budget(variant))
            else {
                panic!("{variant:?} {options:?} seed {seed} should be winnable");
            };
            assert!(
                replays_to_win_with(variant, seed, options, &moves),
                "{variant:?} {options:?} seed {seed}"
            );
        }
    }
}

#[test]
fn canfield_options_solutions_replay_on_deal_with() {
    for (canfield_draw_one, canfield_partial_move) in [(false, true), (true, false), (true, true)] {
        let options = GameOptions {
            canfield_draw_one,
            canfield_partial_move,
            ..GameOptions::DEFAULT
        };
        for seed in [2, 5, 11] {
            let Verdict::Winnable { moves } = solve_with(CANFIELD, seed, options, budget(CANFIELD))
            else {
                panic!("{options:?} seed {seed} should be winnable");
            };
            assert!(
                replays_to_win_with(CANFIELD, seed, options, &moves),
                "{options:?} seed {seed}"
            );
        }
    }
}

#[test]
fn option_aware_default_budgets_keep_defaults_and_raise_limited_klondike() {
    for variant in Variant::ALL {
        assert_eq!(
            default_budget_with(variant, GameOptions::DEFAULT),
            default_budget(variant),
            "{variant:?}"
        );
        assert_eq!(
            SolveBudget::default_for_with(variant, GameOptions::DEFAULT),
            SolveBudget::default_for(variant),
            "{variant:?}"
        );
    }
    for draw in [DrawCount::One, DrawCount::Three] {
        let variant = Variant::Klondike(draw);
        let default = default_budget(variant).unwrap();
        let irrelevant = GameOptions {
            golf_wrap: true,
            ..GameOptions::DEFAULT
        };
        let any_empty = GameOptions {
            klondike_any_empty: true,
            ..GameOptions::DEFAULT
        };
        assert_eq!(default_budget_with(variant, irrelevant), Some(default));
        assert_eq!(default_budget_with(variant, any_empty), Some(default));
        for passes in [StockPasses::Three, StockPasses::One] {
            for any in [false, true] {
                let options = GameOptions {
                    klondike_passes: passes,
                    klondike_any_empty: any,
                    ..GameOptions::DEFAULT
                };
                let raised = default_budget_with(variant, options).unwrap();
                assert_eq!(raised, 350_000, "{draw:?} {passes:?} any={any}");
                assert_eq!(
                    SolveBudget::default_for_with(variant, options).nodes,
                    raised
                );
            }
        }
    }
    let scorpion = Variant::Scorpion(ScorpionRules::Classic);
    assert_eq!(
        default_budget_with(scorpion, GameOptions::DEFAULT),
        Some(400_000)
    );
    assert_eq!(
        SolveBudget::default_for_with(scorpion, GameOptions::DEFAULT).nodes,
        400_000
    );
    assert_eq!(
        default_budget_with(WASP, GameOptions::DEFAULT),
        Some(100_000)
    );
    assert_eq!(
        default_budget_with(THREE_BLIND_MICE, GameOptions::DEFAULT),
        Some(400_000)
    );
}

#[test]
fn heavy_searches_match_the_memory_budget_list_across_variants_and_options() {
    let heavy_defaults: Vec<Variant> = Variant::ALL
        .into_iter()
        .filter(|variant| is_heavy_search(*variant, GameOptions::DEFAULT))
        .collect();
    assert_eq!(
        heavy_defaults,
        vec![
            SPIDER_2,
            SPIDER_4,
            RELAXED,
            AUSTRALIAN,
            SCORPION,
            THREE_BLIND_MICE,
            CANFIELD,
        ]
    );
    assert!(!is_heavy_search(WASP, GameOptions::DEFAULT));
    for draw in [KLONDIKE_1, KLONDIKE_3] {
        for passes in [StockPasses::Unlimited, StockPasses::Three, StockPasses::One] {
            for any_empty in [false, true] {
                let options = GameOptions {
                    klondike_passes: passes,
                    klondike_any_empty: any_empty,
                    ..GameOptions::DEFAULT
                };
                assert_eq!(
                    is_heavy_search(draw, options),
                    passes != StockPasses::Unlimited,
                    "{draw:?} {passes:?} any_empty={any_empty}"
                );
            }
        }
    }
    for variant in Variant::ALL {
        let base = is_heavy_search(variant, GameOptions::DEFAULT);
        for opt in variant.rules().options() {
            let mut changed = GameOptions::DEFAULT;
            assert!(opt.apply(&mut changed, 1), "{variant:?} {}", opt.name);
            let expected = if matches!(variant, Variant::Klondike(_))
                && opt.id == crate::game::OptionId::KlondikePasses
            {
                changed.klondike_passes != StockPasses::Unlimited
            } else {
                base
            };
            assert_eq!(
                is_heavy_search(variant, changed),
                expected,
                "{variant:?} {}",
                opt.name
            );
        }
        let other_family = GameOptions {
            klondike_passes: StockPasses::One,
            golf_wrap: true,
            freecell_cells: FreeCellCells::One,
            ..GameOptions::DEFAULT
        };
        if !matches!(variant, Variant::Klondike(_)) {
            assert_eq!(
                is_heavy_search(variant, other_family),
                base,
                "{variant:?} unrelated options"
            );
        }
    }
}

/// Deals that the option alone decides, asked in both orders: an answer for one value of the
/// option is never given for the other.
#[test]
fn the_options_of_the_monte_carlo_family_have_answers_of_their_own() {
    let on = GameOptions {
        monte_carlo_auto_close: true,
        nestor_reserve_row: true,
        ..GameOptions::DEFAULT
    };
    for (variant, seed) in [(MONTE_CARLO, 126), (MONTE_CARLO, 140), (NESTOR, 1)] {
        for order in [[GameOptions::DEFAULT, on], [on, GameOptions::DEFAULT]] {
            for options in order {
                let budget = SolveBudget::default_for_with(variant, options);
                match solve_with(variant, seed, options, budget) {
                    Verdict::Winnable { moves } => {
                        assert!(options.is_default(), "{variant:?} seed {seed}");
                        assert!(replays_to_win_with(variant, seed, options, &moves));
                    }
                    verdict => {
                        assert_eq!(verdict, Verdict::Unwinnable, "{variant:?} seed {seed}");
                        assert!(!options.is_default(), "{variant:?} seed {seed}");
                    }
                }
            }
        }
    }
}
