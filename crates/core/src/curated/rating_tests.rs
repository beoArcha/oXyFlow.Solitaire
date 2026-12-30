use super::super::seeds;
use super::*;
use crate::solver::{SolveBudget, has_model, solve_report_with, solve_stoppable_with};

const KLONDIKE: Variant = Variant::Klondike(crate::game::DrawCount::One);
const REPORT: &str = include_str!("../../../../docs/tech/curated-seeds.md");
const REPORT_LEVELS: [&str; 5] = ["very easy", "easy", "medium", "hard", "very hard"];

fn even_scale() -> Scale {
    let points = std::array::from_fn(|index| 10 * (index as u64 + 1));
    Scale {
        effort: points,
        length: points,
    }
}

fn measures(effort: u64, length: u64, hints_win: bool) -> Measures {
    Measures {
        effort,
        length,
        hints_win,
    }
}

fn modeled() -> impl Iterator<Item = Variant> {
    Variant::ALL.into_iter().filter(|v| has_model(*v))
}

fn combinations(variant: Variant) -> Vec<GameOptions> {
    let mut all = vec![GameOptions::DEFAULT];
    for option in variant.rules().options() {
        let mut next = Vec::new();
        for options in all {
            for index in 0..option.values.as_strs().len() {
                let mut changed = options;
                assert!(option.apply(&mut changed, index));
                next.push(changed);
            }
        }
        all = next;
    }
    all
}

#[test]
fn every_variant_with_a_solver_has_limits_in_rising_order_for_its_default_rules() {
    for variant in Variant::ALL {
        let limits = Limits::of(variant, GameOptions::DEFAULT);
        assert_eq!(limits.is_some(), has_model(variant), "{variant:?}");
    }
}

#[test]
fn the_limits_and_scales_of_every_set_of_rules_rise() {
    let mut unrated = Vec::new();
    for variant in modeled() {
        for options in combinations(variant) {
            let Some(limits) = Limits::of(variant, options) else {
                unrated.push((variant.rules().key(), changed_options(variant, options)));
                continue;
            };
            let rules = format!("{variant:?} {options:?}");
            assert!(limits.levels.is_sorted_by(|a, b| a < b), "{rules}");
            for points in [limits.scale.effort, limits.scale.length] {
                assert!(points.is_sorted(), "{rules}: {points:?}");
                assert!(points[0] > 0, "{rules}: {points:?}");
            }
        }
    }
    assert_eq!(
        unrated,
        vec![
            ("bakers_game", vec![("freecell_cells", "one")]),
            (
                "monte_carlo_thirteens",
                vec![("monte_carlo_auto_close", "true")]
            ),
        ],
        "the sets of rules that say they are not rated"
    );
}

#[test]
fn each_limit_starts_the_next_level() {
    for variant in modeled() {
        let limits = Limits::of(variant, GameOptions::DEFAULT).unwrap();
        for (index, limit) in limits.levels.into_iter().enumerate() {
            assert_eq!(limits.level_of_score(limit - 1), Difficulty::ALL[index]);
            assert_eq!(limits.level_of_score(limit), Difficulty::ALL[index + 1]);
        }
        assert_eq!(limits.level_of_score(i64::MIN), Difficulty::VeryEasy);
        assert_eq!(limits.level_of_score(i64::MAX), Difficulty::VeryHard);
    }
}

#[test]
fn a_value_is_placed_between_the_points_around_it() {
    let points = even_scale().effort;
    for (value, expected) in [(0, 0), (10, 0), (110, 500), (115, 525), (210, 1000)] {
        assert_eq!(place(&points, value), expected, "{value}");
    }
    assert_eq!(place(&points, u64::MAX), FULL_SCALE);
}

#[test]
fn a_value_shared_by_many_deals_lies_in_the_middle_of_them() {
    assert_eq!(place(&[52; SCALE_POINTS], 52), 500);
    assert_eq!(place(&[52; SCALE_POINTS], 51), 0);
    assert_eq!(place(&[52; SCALE_POINTS], 53), FULL_SCALE);
}

#[test]
fn effort_and_length_raise_the_score_and_a_win_by_hints_lowers_it() {
    let scale = even_scale();
    let middle = scale.score(&measures(110, 110, false));
    assert_eq!(middle, 500);
    assert_eq!(scale.score(&measures(210, 110, false)), 800);
    assert_eq!(scale.score(&measures(110, 210, false)), 700);
    assert_eq!(scale.score(&measures(110, 110, true)), 200);
}

/// The measures of every curated deal as the generated report lists them, with its seed and level.
fn reported() -> Vec<(Variant, u64, Difficulty, Measures)> {
    let mut variant = None;
    let mut found = Vec::new();
    for line in REPORT.lines() {
        if let Some(name) = line.strip_prefix("## ") {
            variant = modeled().find(|v| format!("{v:?}") == name.trim());
            continue;
        }
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        let level = cells
            .get(1)
            .and_then(|label| REPORT_LEVELS.iter().position(|name| name == label));
        if let (Some(variant), Some(level)) = (variant, level) {
            let number = |index: usize| cells[index].parse::<u64>().unwrap();
            let measures = measures(number(3), number(4), number(5) == 1);
            found.push((variant, number(2), Difficulty::ALL[level], measures));
        }
    }
    found
}

#[test]
fn every_curated_deal_gets_the_level_it_is_listed_under() {
    let reported = reported();
    assert_eq!(reported.len(), modeled().count() * 15);
    let different: Vec<_> = reported
        .into_iter()
        .filter_map(|(variant, seed, listed, measures)| {
            assert!(seeds(variant, listed).contains(&seed), "{variant:?} {seed}");
            let level = Limits::of(variant, GameOptions::DEFAULT)
                .unwrap()
                .level(&measures);
            (level != listed).then_some((variant, seed, listed, level))
        })
        .collect();
    assert_eq!(different, vec![]);
}

#[test]
fn a_solved_deal_gets_its_level_from_the_report_of_the_search() {
    for (level, seed) in [(Difficulty::VeryEasy, 9), (Difficulty::Medium, 3)] {
        let options = GameOptions::DEFAULT;
        let budget = SolveBudget::default_for(KLONDIKE);
        let report = solve_report_with(KLONDIKE, seed, options, budget);
        assert_eq!(
            level_of_win(KLONDIKE, seed, options, &[], &report, &|| false),
            Some(level),
            "{seed}"
        );
    }
}

#[test]
fn near_its_end_a_hard_deal_is_very_easy_from_there() {
    let (seed, options) = (19, GameOptions::DEFAULT);
    let budget = SolveBudget::default_for(KLONDIKE);
    let whole = solve_report_with(KLONDIKE, seed, options, budget);
    assert_eq!(
        level_of_win(KLONDIKE, seed, options, &[], &whole, &|| false),
        Some(Difficulty::Hard)
    );
    let Verdict::Winnable { moves } = whole.verdict else {
        panic!("the deal is winnable");
    };
    let played = &moves[..moves.len() - 20];
    let rest = solve_stoppable_with(KLONDIKE, seed, options, played, budget, &|| false);
    assert_eq!(
        level_of_win(KLONDIKE, seed, options, played, &rest, &|| false),
        Some(Difficulty::VeryEasy)
    );
}

#[test]
fn only_a_win_under_measured_rules_has_a_level() {
    let report = |verdict| Report {
        verdict,
        nodes: 100,
        stopped: false,
    };
    let level = |variant, options, verdict| {
        level_of_win(variant, 1, options, &[], &report(verdict), &|| false)
    };
    let won = || Verdict::Winnable {
        moves: vec![Move::Stock],
    };
    let default = GameOptions::DEFAULT;
    assert_eq!(level(KLONDIKE, default, Verdict::Unwinnable), None);
    assert_eq!(level(KLONDIKE, default, Verdict::Unknown), None);
    assert!(level(KLONDIKE, default, won()).is_some());
    let unmodeled = Variant::ALL.into_iter().find(|v| !has_model(*v)).unwrap();
    assert_eq!(level(unmodeled, default, won()), None);
    let one_cell = GameOptions {
        freecell_cells: crate::game::FreeCellCells::One,
        ..default
    };
    let bakers = Variant::FreeCell(crate::game::FreeCellRules::BakersGame);
    assert_eq!(level(bakers, one_cell, won()), None);
}

#[test]
fn the_hints_win_from_a_position_as_from_the_deal() {
    let options = GameOptions::DEFAULT;
    assert!(hints_win(KLONDIKE, 9, options, &[], &|| false));
    assert!(!hints_win(KLONDIKE, 40, options, &[], &|| false));
    let mut game = deal_with(KLONDIKE, 9, options);
    let mut played = Vec::new();
    for _ in 0..30 {
        let mv = game.hint(HintKnowledge::DEFAULT).unwrap();
        game.apply(mv).unwrap();
        played.push(mv);
    }
    assert!(hints_win(KLONDIKE, 9, options, &played, &|| false));
    let refused = [Move::Redeal];
    assert!(!hints_win(KLONDIKE, 9, options, &refused, &|| false));
}

#[test]
fn a_stop_ends_the_game_played_by_the_hints() {
    let asked = std::cell::Cell::new(0);
    let stop = || {
        asked.set(asked.get() + 1);
        asked.get() > 3
    };
    assert!(!hints_win(KLONDIKE, 9, GameOptions::DEFAULT, &[], &stop));
    assert_eq!(asked.get(), 4);
}

#[test]
fn an_option_of_another_game_changes_no_limits() {
    let foreign = GameOptions {
        golf_wrap: true,
        ..GameOptions::DEFAULT
    };
    assert_eq!(
        Limits::of(KLONDIKE, foreign),
        Limits::of(KLONDIKE, GameOptions::DEFAULT)
    );
    assert_ne!(
        Limits::of(Variant::Golf, foreign),
        Limits::of(Variant::Golf, GameOptions::DEFAULT)
    );
}
