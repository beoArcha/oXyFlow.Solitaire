//! Comparison between [`GameRules`] and the legacy tables (`Variant::spec`, `for_variant`,
//! `deal_with`, `default_budget`, `has_model`) during the migration of P8-79 and P8-80.
//! Each step of P8-80 adds its family to [`MOVED_FAMILIES`] and moves its arm in [`moved_rules`]
//! from `None` to `Some(...)`. Removed in P8-81 step e once the legacy tables are deleted.

use std::collections::HashSet;

use crate::solver::{default_budget, has_model};

use super::*;

const MOVED_FAMILIES: &[GameFamily] = &[
    GameFamily::Yukon,
    GameFamily::Golf,
    GameFamily::TriPeaks,
    GameFamily::Pyramid,
    GameFamily::Klondike,
    GameFamily::Spider,
    GameFamily::Scorpion,
    GameFamily::FreeCell,
];

fn moved_rules(variant: &Variant) -> Option<&dyn GameRules> {
    match variant {
        Variant::Yukon(rules) => Some(rules),
        Variant::Golf => Some(&GolfRules),
        Variant::TriPeaks => Some(&TriPeaksRules),
        Variant::Pyramid(rules) => Some(rules),
        Variant::Klondike(draw) => Some(draw),
        Variant::Spider(suits) => Some(suits),
        Variant::Scorpion(rules) => Some(rules),
        Variant::FreeCell(rules) => Some(rules),
    }
}

fn all_non_default_options() -> GameOptions {
    GameOptions {
        klondike_passes: StockPasses::One,
        klondike_any_empty: true,
        spider_deal_empty: true,
        golf_wrap: true,
        golf_king_stops: true,
        tripeaks_no_wrap: true,
        freecell_cells: FreeCellCells::Two,
    }
}

fn expected_pyramid_kind(family: GameFamily) -> PyramidKind {
    match family {
        GameFamily::Pyramid => PyramidKind::Pyramid,
        GameFamily::TriPeaks => PyramidKind::Peak,
        GameFamily::Klondike
        | GameFamily::Spider
        | GameFamily::FreeCell
        | GameFamily::Yukon
        | GameFamily::Scorpion
        | GameFamily::Golf => PyramidKind::None,
    }
}

fn expected_draw_count(variant: Variant) -> u8 {
    match variant {
        Variant::Klondike(DrawCount::Three) => 3,
        Variant::Klondike(DrawCount::One)
        | Variant::Pyramid(PyramidRules::Relaxed | PyramidRules::Classic)
        | Variant::Yukon(YukonRules::Australian)
        | Variant::Golf
        | Variant::TriPeaks => 1,
        Variant::Spider(SuitCount::One | SuitCount::Two | SuitCount::Four) => 10,
        Variant::Scorpion(ScorpionRules::Classic | ScorpionRules::Wasp) => 3,
        Variant::FreeCell(
            FreeCellRules::Classic
            | FreeCellRules::BakersGame
            | FreeCellRules::EightOff
            | FreeCellRules::SeahavenTowers,
        )
        | Variant::Yukon(
            YukonRules::Classic | YukonRules::Russian | YukonRules::Alaska | YukonRules::Moosehide,
        )
        | Variant::Scorpion(ScorpionRules::ThreeBlindMice) => 0,
    }
}

#[test]
fn moved_families_agree_with_moved_rules() {
    let unique: HashSet<_> = MOVED_FAMILIES.iter().copied().collect();
    assert_eq!(unique.len(), MOVED_FAMILIES.len());
    for variant in Variant::ALL {
        assert_eq!(
            moved_rules(&variant).is_some(),
            MOVED_FAMILIES.contains(&variant.family()),
            "{variant:?}"
        );
    }
}

#[test]
fn moved_rules_facts_match_variant_spec() {
    for variant in Variant::ALL {
        let Some(rules) = moved_rules(&variant) else {
            continue;
        };
        let spec = variant.spec();
        let facts = rules.facts();
        assert_eq!(rules.family(), spec.family, "{variant:?}");
        assert_eq!(rules.key(), spec.name, "{variant:?}");
        assert_eq!(facts.aliases, spec.aliases, "{variant:?}");
        assert_eq!(facts.deck_size, spec.deck_size, "{variant:?}");
        assert_eq!(facts.stock, spec.stock, "{variant:?}");
        assert_eq!(
            facts.draw_count,
            expected_draw_count(variant),
            "{variant:?}"
        );
        assert_eq!(facts.has_reserve, spec.has_reserve, "{variant:?}");
        assert_eq!(facts.waste_moves, spec.waste_moves, "{variant:?}");
        assert_eq!(facts.runs, spec.runs, "{variant:?}");
        assert_eq!(facts.pair_removal, spec.pair_removal, "{variant:?}");
        assert_eq!(facts.foundation, spec.foundation, "{variant:?}");
        assert_eq!(
            facts.pyramid,
            expected_pyramid_kind(variant.family()),
            "{variant:?}"
        );
    }
}

#[test]
fn moved_rules_options_match_for_variant_serde_and_bounds() {
    let all_changed = all_non_default_options();
    for variant in Variant::ALL {
        let Some(rules) = moved_rules(&variant) else {
            continue;
        };
        let mut projected = GameOptions::DEFAULT;
        for opt in rules.options() {
            assert!(opt.is_default(&GameOptions::DEFAULT), "{}", opt.name);
            assert_eq!(opt.index(&GameOptions::DEFAULT), 0, "{}", opt.name);
            let target = opt.index(&all_changed);
            assert!(opt.apply(&mut projected, target), "{}", opt.name);
        }
        assert_eq!(projected, all_changed.for_variant(variant), "{variant:?}");

        for opt in rules.options() {
            let strs = opt.values.as_strs();
            assert!(!strs.is_empty(), "{}", opt.name);
            for (index, &expected_str) in strs.iter().enumerate() {
                let mut opts = GameOptions::DEFAULT;
                assert!(opt.apply(&mut opts, index), "{}[{index}]", opt.name);
                assert_eq!(opt.index(&opts), index, "{}[{index}]", opt.name);
                assert_eq!(
                    opt.value_str(&opts),
                    Some(expected_str),
                    "{}[{index}]",
                    opt.name
                );
                assert_eq!(
                    opts.is_default_for(variant),
                    index == 0,
                    "{}[{index}]",
                    opt.name
                );
                let json = serde_json::to_value(opts).expect("options serialize");
                let field = &json[opt.name];
                match opt.values {
                    OptionValues::Bool => {
                        assert_eq!(field.as_bool(), Some(index == 1), "{}[{index}]", opt.name);
                    }
                    OptionValues::Choices(_) => {
                        assert_eq!(field.as_str(), Some(expected_str), "{}[{index}]", opt.name);
                    }
                }
            }
            let mut unchanged = GameOptions::DEFAULT;
            assert!(!opt.apply(&mut unchanged, strs.len()), "{}", opt.name);
            assert_eq!(unchanged, GameOptions::DEFAULT, "{}", opt.name);
        }
    }
}

#[test]
fn moved_rules_deal_matches_deal_with() {
    for variant in Variant::ALL {
        let Some(rules) = moved_rules(&variant) else {
            continue;
        };
        let mut option_sets = vec![GameOptions::DEFAULT];
        for opt in rules.options() {
            for index in 1..opt.values.as_strs().len() {
                let mut opts = GameOptions::DEFAULT;
                assert!(opt.apply(&mut opts, index));
                option_sets.push(opts);
            }
        }
        for opts in option_sets {
            let from_trait = rules.deal(42, opts);
            let from_table = deal_with(variant, 42, opts);
            assert_eq!(from_trait.piles(), from_table.piles(), "{variant:?}");
            assert_eq!(
                from_trait.stock_status(),
                from_table.stock_status(),
                "{variant:?}"
            );
        }
    }
}

#[test]
fn moved_rules_solver_matches_budget_has_model_and_covers() {
    for variant in Variant::ALL {
        let Some(rules) = moved_rules(&variant) else {
            continue;
        };
        let recipe = rules.solver();
        assert_eq!(recipe.is_some(), has_model(variant), "{variant:?}");
        assert_eq!(
            recipe.map(|r| r.budget()),
            default_budget(variant),
            "{variant:?}"
        );
        if let Some(recipe) = recipe {
            assert!(
                recipe.covers(GameOptions::DEFAULT.for_variant(variant)),
                "{variant:?}"
            );
            for opt in rules.options() {
                let mut changed = GameOptions::DEFAULT;
                assert!(opt.apply(&mut changed, 1));
                assert!(
                    !recipe.covers(changed.for_variant(variant)),
                    "{variant:?} {}",
                    opt.name
                );
            }
        }
    }
}

#[test]
fn choice_option_def_applies_valid_indices_and_refuses_out_of_range() {
    const PASSES: OptionDef = OptionDef::choice(
        OptionId::KlondikePasses,
        "klondike_passes",
        &["unlimited", "three", "one"],
        |o| match o.klondike_passes {
            StockPasses::Unlimited => 0,
            StockPasses::Three => 1,
            StockPasses::One => 2,
        },
        |o, index| {
            o.klondike_passes = match index {
                0 => StockPasses::Unlimited,
                1 => StockPasses::Three,
                2 => StockPasses::One,
                _ => return false,
            };
            true
        },
    );

    let mut opts = GameOptions::DEFAULT;
    assert_eq!(PASSES.value_str(&opts), Some("unlimited"));
    assert!(PASSES.apply(&mut opts, 1));
    assert_eq!(opts.klondike_passes, StockPasses::Three);
    assert_eq!(PASSES.value_str(&opts), Some("three"));
    assert!(!PASSES.apply(&mut opts, 3));
    assert_eq!(opts.klondike_passes, StockPasses::Three);
}

#[test]
fn value_str_returns_none_when_getter_exceeds_values() {
    const BROKEN: OptionDef = OptionDef::choice(
        OptionId::KlondikePasses,
        "klondike_passes",
        &["unlimited"],
        |_| 5,
        |_, _| false,
    );
    assert_eq!(BROKEN.value_str(&GameOptions::DEFAULT), None);
}
