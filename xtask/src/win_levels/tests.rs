use oxysol_core::curated::rating::Measures;
use oxysol_core::solver::has_model;
use oxysol_core::{DrawCount, FreeCellRules, GameOptions, Variant};

use super::WinLevelsError;
use super::file::LimitsFile;
use super::measure::{Measured, RuleSet, default_limits_report, rule_sets};

const TOML: &str = include_str!("../../../crates/core/src/curated/limits.toml");
const TABLE: &str = include_str!("../../../crates/core/src/curated/limits.rs");

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);

fn committed() -> LimitsFile {
    toml::from_str(TOML).unwrap()
}

fn unix(text: &str) -> String {
    text.replace("\r\n", "\n")
}

fn deals(count: u64, step: u64) -> Vec<Measures> {
    (0..count)
        .map(|index| Measures {
            effort: 50 + index * step,
            length: 100 + index,
            hints_win: false,
        })
        .collect()
}

fn measured(options: GameOptions, deals: Vec<Measures>) -> Measured {
    let rules = RuleSet {
        variant: KLONDIKE,
        options,
    };
    Measured::from_deals(rules, 99, deals)
}

fn any_empty() -> GameOptions {
    GameOptions {
        klondike_any_empty: true,
        ..GameOptions::DEFAULT
    }
}

#[test]
fn the_committed_table_is_the_one_the_committed_toml_gives() {
    let file = committed();
    let again = "run `cargo run --release -p xtask --features art -- win-levels`";
    assert_eq!(unix(TABLE), file.table(), "{again}");
    assert_eq!(unix(TOML), file.toml().unwrap(), "{again}");
}

#[test]
fn the_committed_toml_names_every_set_of_rules_once() {
    let file = committed();
    let mut named: Vec<_> = file
        .rated
        .iter()
        .map(|rated| (rated.variant.clone(), rated.options.clone()))
        .chain(
            file.unrated
                .iter()
                .map(|unrated| (unrated.variant.clone(), unrated.options.clone())),
        )
        .collect();
    let mut expected: Vec<_> = Variant::ALL
        .into_iter()
        .flat_map(rule_sets)
        .map(|rules| {
            let (variant, changed) = rules.key();
            let options = changed
                .into_iter()
                .map(|(name, value)| (name.to_owned(), value.to_owned()))
                .collect();
            (variant.to_owned(), options)
        })
        .collect();
    named.sort();
    expected.sort();
    assert_eq!(named, expected);
}

#[test]
fn a_variant_without_a_solver_has_no_rules_to_measure() {
    for variant in Variant::ALL {
        assert_eq!(!rule_sets(variant).is_empty(), has_model(variant));
    }
    let freecell = rule_sets(Variant::FreeCell(FreeCellRules::Classic));
    assert_eq!(freecell.len(), 4);
    assert!(freecell[0].options.is_default());
}

#[test]
fn the_limits_cut_the_deals_into_five_equal_parts() {
    let entry = measured(GameOptions::DEFAULT, deals(60, 10));
    let limits = entry.limits.unwrap();
    let mut counts = [0; 5];
    for deal in &entry.deals {
        counts[limits.level(deal) as usize] += 1;
    }
    assert_eq!(counts, [12; 5]);
    assert_eq!(limits.scale.effort[0], 50);
    assert_eq!(limits.scale.effort[20], 640);
    assert_eq!(limits.scale.length[10], 129);
}

#[test]
fn too_few_deals_leave_changed_rules_unrated_and_refuse_the_default_rules() {
    let changed = LimitsFile::new(&[measured(any_empty(), deals(14, 10))]).unwrap();
    assert!(changed.rated.is_empty());
    assert_eq!(changed.unrated[0].options["klondike_any_empty"], "true");
    let default = LimitsFile::new(&[measured(GameOptions::DEFAULT, deals(14, 10))]);
    assert!(matches!(
        default,
        Err(WinLevelsError::DefaultRulesUnrated { found: 14, .. })
    ));
}

#[test]
fn limits_that_do_not_rise_leave_changed_rules_unrated_and_refuse_the_default_rules() {
    let same = vec![
        Measures {
            effort: 5,
            length: 5,
            hints_win: false,
        };
        20
    ];
    let refused = LimitsFile::new(&[measured(GameOptions::DEFAULT, same.clone())]);
    assert!(matches!(
        refused,
        Err(WinLevelsError::LevelsDoNotRise { .. })
    ));
    let changed = LimitsFile::new(&[measured(any_empty(), same)]).unwrap();
    assert!(changed.rated.is_empty());
    assert_eq!(changed.unrated[0].deals, 20);
}

#[test]
fn the_report_counts_the_deals_that_the_default_limits_would_move() {
    let entries = [
        measured(GameOptions::DEFAULT, deals(60, 10)),
        measured(any_empty(), deals(60, 10)),
        measured(any_empty(), deals(60, 10_000)),
    ];
    let lines = default_limits_report(&entries);
    assert_eq!(lines.len(), 2);
    assert!(lines[0].contains("move 0 of 60 deals"), "{}", lines[0]);
    assert!(!lines[1].contains("move 0 of 60 deals"), "{}", lines[1]);
}
