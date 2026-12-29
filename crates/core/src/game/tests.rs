use super::*;
use std::collections::HashSet;

fn card_ids(game: &dyn Game) -> Vec<u16> {
    let mut ids: Vec<u16> = game
        .piles()
        .iter()
        .flat_map(|pile| pile.cards.iter().map(|c| c.card.id.0))
        .collect();
    ids.sort_unstable();
    ids
}

#[test]
fn only_pyramid_and_tripeaks_report_covered_cards_on_a_fresh_deal() {
    for variant in Variant::DEFINED {
        let game = deal(variant, 7);
        let any_covered = game.piles().iter().any(|pile| game.is_covered(pile.pile));
        assert_eq!(
            any_covered,
            matches!(variant.family(), GameFamily::Pyramid | GameFamily::TriPeaks),
            "{variant:?}"
        );
    }
}

#[test]
fn every_defined_variant_is_offered() {
    let unique: HashSet<_> = Variant::ALL.iter().collect();
    assert_eq!(unique.len(), 26);
    assert_eq!(Variant::ALL, Variant::DEFINED);
}

#[test]
fn variant_json_is_stable() {
    let cases = [
        (Variant::Klondike(DrawCount::One), r#"{"klondike":"one"}"#),
        (
            Variant::Klondike(DrawCount::Three),
            r#"{"klondike":"three"}"#,
        ),
        (Variant::Spider(SuitCount::One), r#"{"spider":"one"}"#),
        (Variant::Spider(SuitCount::Two), r#"{"spider":"two"}"#),
        (Variant::Spider(SuitCount::Four), r#"{"spider":"four"}"#),
        (
            Variant::FreeCell(FreeCellRules::Classic),
            r#"{"free_cell":"classic"}"#,
        ),
        (
            Variant::FreeCell(FreeCellRules::BakersGame),
            r#"{"free_cell":"bakers_game"}"#,
        ),
        (
            Variant::FreeCell(FreeCellRules::EightOff),
            r#"{"free_cell":"eight_off"}"#,
        ),
        (
            Variant::FreeCell(FreeCellRules::SeahavenTowers),
            r#"{"free_cell":"seahaven_towers"}"#,
        ),
        (
            Variant::Pyramid(PyramidRules::Relaxed),
            r#"{"pyramid":"relaxed"}"#,
        ),
        (
            Variant::Pyramid(PyramidRules::Classic),
            r#"{"pyramid":"classic"}"#,
        ),
        (
            Variant::Yukon(YukonRules::Classic),
            r#"{"yukon":"classic"}"#,
        ),
        (
            Variant::Yukon(YukonRules::Russian),
            r#"{"yukon":"russian"}"#,
        ),
        (Variant::Yukon(YukonRules::Alaska), r#"{"yukon":"alaska"}"#),
        (
            Variant::Yukon(YukonRules::Moosehide),
            r#"{"yukon":"moosehide"}"#,
        ),
        (
            Variant::Yukon(YukonRules::Australian),
            r#"{"yukon":"australian"}"#,
        ),
        (
            Variant::Scorpion(ScorpionRules::Classic),
            r#"{"scorpion":"classic"}"#,
        ),
        (
            Variant::Scorpion(ScorpionRules::Wasp),
            r#"{"scorpion":"wasp"}"#,
        ),
        (
            Variant::Scorpion(ScorpionRules::ThreeBlindMice),
            r#"{"scorpion":"three_blind_mice"}"#,
        ),
        (Variant::Golf, r#""golf""#),
        (Variant::TriPeaks, r#""tri_peaks""#),
        (Variant::Canfield, r#""canfield""#),
        (Variant::BelleLucie, r#""belle_lucie""#),
        (
            Variant::MonteCarlo(MonteCarloRules::Classic),
            r#"{"monte_carlo":"classic"}"#,
        ),
        (
            Variant::MonteCarlo(MonteCarloRules::Thirteens),
            r#"{"monte_carlo":"thirteens"}"#,
        ),
        (Variant::Nestor, r#""nestor""#),
    ];
    assert_eq!(cases.len(), Variant::DEFINED.len());
    for (variant, json) in cases {
        assert_eq!(serde_json::to_string(&variant).unwrap(), json);
        assert_eq!(serde_json::from_str::<Variant>(json).unwrap(), variant);
    }
    assert_eq!(
        serde_json::from_str::<Variant>(r#""free_cell""#).unwrap(),
        Variant::FreeCell(FreeCellRules::Classic)
    );
}

#[test]
fn deals_have_the_right_cards_with_unique_ids() {
    for variant in Variant::DEFINED {
        let expected = variant.spec().deck_size;
        let ids = card_ids(deal(variant, 7).as_ref());
        assert_eq!(ids, (0..expected).collect::<Vec<u16>>(), "{variant:?}");
    }
}

#[test]
fn has_stock_and_has_reserve_match_the_deal() {
    for variant in Variant::DEFINED {
        let stock = deal(variant, 3).stock_status().is_some();
        assert_eq!(variant.has_stock(), stock, "{variant:?}");
        let reserve = variant.family() != GameFamily::FreeCell
            && deal(variant, 3)
                .piles()
                .iter()
                .any(|pile| matches!(pile.pile, PileRef::Cell(_)) && !pile.cards.is_empty());
        assert_eq!(variant.has_reserve(), reserve, "{variant:?}");
    }
}

#[test]
fn deal_is_deterministic_and_depends_on_the_seed() {
    for variant in Variant::DEFINED {
        let first = deal(variant, 42).piles();
        assert_eq!(first, deal(variant, 42).piles(), "{variant:?}");
        assert_ne!(first, deal(variant, 43).piles(), "{variant:?}");
        assert_eq!(
            first,
            deal_with(variant, 42, GameOptions::DEFAULT).piles(),
            "{variant:?}"
        );
    }
}

/// Every option at its last value: the input that changes every field from its default.
fn all_options_at_last_value() -> GameOptions {
    let mut options = GameOptions::DEFAULT;
    let mut seen: Vec<OptionId> = Vec::new();
    for variant in Catalog::STANDARD.variants() {
        for def in variant.rules().options() {
            if seen.contains(&def.id) {
                continue;
            }
            seen.push(def.id);
            let last = def.values.as_strs().len() - 1;
            assert!(def.apply(&mut options, last), "{:?}", def.id);
        }
    }
    options
}

#[test]
fn game_options_for_variant_keeps_only_that_variants_fields() {
    let all = all_options_at_last_value();
    assert_eq!(
        all.for_variant(Variant::Klondike(DrawCount::One)),
        GameOptions {
            klondike_passes: StockPasses::One,
            klondike_any_empty: true,
            ..GameOptions::DEFAULT
        }
    );
    assert_eq!(
        all.for_variant(Variant::Spider(SuitCount::Two)),
        GameOptions {
            spider_deal_empty: true,
            ..GameOptions::DEFAULT
        }
    );
    assert_eq!(
        all.for_variant(Variant::Golf),
        GameOptions {
            golf_wrap: true,
            golf_king_stops: true,
            ..GameOptions::DEFAULT
        }
    );
    assert_eq!(
        all.for_variant(Variant::TriPeaks),
        GameOptions {
            tripeaks_no_wrap: true,
            ..GameOptions::DEFAULT
        }
    );
    assert_eq!(
        all.for_variant(Variant::FreeCell(FreeCellRules::Classic)),
        GameOptions {
            freecell_cells: FreeCellCells::One,
            ..GameOptions::DEFAULT
        }
    );
    assert_eq!(
        all.for_variant(Variant::FreeCell(FreeCellRules::BakersGame)),
        GameOptions {
            freecell_cells: FreeCellCells::One,
            ..GameOptions::DEFAULT
        }
    );
    assert_eq!(
        all.for_variant(Variant::Canfield),
        GameOptions {
            canfield_draw_one: true,
            canfield_partial_move: true,
            ..GameOptions::DEFAULT
        }
    );
    assert_eq!(
        all.for_variant(Variant::BelleLucie),
        GameOptions {
            belle_lucie_merci: true,
            ..GameOptions::DEFAULT
        }
    );
    assert_eq!(
        all.for_variant(Variant::MonteCarlo(MonteCarloRules::Classic)),
        GameOptions {
            monte_carlo_auto_close: true,
            ..GameOptions::DEFAULT
        }
    );
    assert_eq!(
        all.for_variant(Variant::MonteCarlo(MonteCarloRules::Thirteens)),
        GameOptions {
            monte_carlo_auto_close: true,
            ..GameOptions::DEFAULT
        }
    );
    assert_eq!(
        all.for_variant(Variant::Nestor),
        GameOptions {
            nestor_reserve_row: true,
            ..GameOptions::DEFAULT
        }
    );
    for other in [
        Variant::FreeCell(FreeCellRules::EightOff),
        Variant::FreeCell(FreeCellRules::SeahavenTowers),
        Variant::Pyramid(PyramidRules::Relaxed),
        Variant::Yukon(YukonRules::Classic),
        Variant::Scorpion(ScorpionRules::Classic),
    ] {
        assert!(all.is_default_for(other), "{other:?}");
        assert_eq!(all.for_variant(other), GameOptions::DEFAULT, "{other:?}");
    }
    assert!(!all.is_default_for(Variant::Klondike(DrawCount::Three)));
    assert!(!all.is_default_for(Variant::Spider(SuitCount::One)));
    assert!(!all.is_default_for(Variant::FreeCell(FreeCellRules::Classic)));
    assert!(!all.is_default_for(Variant::FreeCell(FreeCellRules::BakersGame)));
    assert!(!all.is_default_for(Variant::Golf));
    assert!(!all.is_default_for(Variant::TriPeaks));
    assert!(!all.is_default_for(Variant::Canfield));
    assert!(!all.is_default_for(Variant::BelleLucie));
    assert!(!all.is_default_for(Variant::MonteCarlo(MonteCarloRules::Classic)));
    assert!(!all.is_default_for(Variant::MonteCarlo(MonteCarloRules::Thirteens)));
    assert!(!all.is_default_for(Variant::Nestor));
}

#[test]
fn freecell_cells_defaults_to_four_and_round_trips() {
    let legacy = serde_json::from_str::<GameOptions>("{}").unwrap();
    assert_eq!(legacy.freecell_cells, FreeCellCells::Four);
    assert!(legacy.is_default_for(Variant::FreeCell(FreeCellRules::Classic)));
    for cells in FreeCellCells::ALL {
        let options = GameOptions {
            freecell_cells: cells,
            ..GameOptions::DEFAULT
        };
        let json = serde_json::to_string(&options).unwrap();
        assert_eq!(serde_json::from_str::<GameOptions>(&json).unwrap(), options);
        assert!(options.is_default_for(Variant::Klondike(DrawCount::One)));
    }
}

#[test]
fn tripeaks_option_and_golf_options_do_not_leak_into_each_other() {
    let golf_only = GameOptions {
        golf_wrap: true,
        golf_king_stops: true,
        ..GameOptions::DEFAULT
    };
    assert!(golf_only.is_default_for(Variant::TriPeaks));
    let tripeaks_only = GameOptions {
        tripeaks_no_wrap: true,
        ..GameOptions::DEFAULT
    };
    assert!(tripeaks_only.is_default_for(Variant::Golf));
    assert!(!tripeaks_only.is_default_for(Variant::TriPeaks));
}

#[test]
fn game_options_serde_defaults_missing_fields() {
    let loaded = serde_json::from_str::<GameOptions>("{}").expect("empty object parses");
    assert_eq!(loaded, GameOptions::DEFAULT);
    let partial = serde_json::from_str::<GameOptions>(r#"{"golf_wrap":true}"#)
        .expect("partial object parses");
    assert_eq!(
        partial,
        GameOptions {
            golf_wrap: true,
            ..GameOptions::DEFAULT
        }
    );
    let stored_before_option = serde_json::from_str::<GameOptions>(
        r#"{"klondike_passes":"one","golf_wrap":true,"golf_king_stops":false}"#,
    )
    .expect("options stored before the TriPeaks option parse");
    assert!(!stored_before_option.tripeaks_no_wrap);
    assert!(stored_before_option.is_default_for(Variant::TriPeaks));
}

#[test]
fn tripeaks_no_wrap_round_trips_through_json() {
    let options = GameOptions {
        tripeaks_no_wrap: true,
        ..GameOptions::DEFAULT
    };
    let json = serde_json::to_string(&options).expect("options serialize");
    assert_eq!(
        serde_json::from_str::<GameOptions>(&json).expect("options parse"),
        options
    );
}

#[test]
fn game_options_json_with_every_option_changed_is_stable() {
    let all_changed = GameOptions {
        klondike_passes: StockPasses::Three,
        klondike_any_empty: true,
        spider_deal_empty: true,
        golf_wrap: true,
        golf_king_stops: true,
        tripeaks_no_wrap: true,
        freecell_cells: FreeCellCells::Two,
        canfield_draw_one: true,
        canfield_partial_move: true,
        belle_lucie_merci: true,
        monte_carlo_auto_close: true,
        nestor_reserve_row: true,
    };
    let pinned = r#"{"klondike_passes":"three","klondike_any_empty":true,"spider_deal_empty":true,"golf_wrap":true,"golf_king_stops":true,"tripeaks_no_wrap":true,"freecell_cells":"two","canfield_draw_one":true,"canfield_partial_move":true,"belle_lucie_merci":true,"monte_carlo_auto_close":true,"nestor_reserve_row":true}"#;
    assert_eq!(
        serde_json::to_string(&all_changed).expect("options serialize"),
        pinned
    );
    assert_eq!(
        serde_json::from_str::<GameOptions>(pinned).expect("options parse"),
        all_changed
    );

    for (passes, json) in [
        (StockPasses::Unlimited, r#""unlimited""#),
        (StockPasses::Three, r#""three""#),
        (StockPasses::One, r#""one""#),
    ] {
        assert_eq!(serde_json::to_string(&passes).expect("passes"), json);
        assert_eq!(
            serde_json::from_str::<StockPasses>(json).expect("passes"),
            passes
        );
    }

    for (cells, json) in [
        (FreeCellCells::One, r#""one""#),
        (FreeCellCells::Two, r#""two""#),
        (FreeCellCells::Three, r#""three""#),
        (FreeCellCells::Four, r#""four""#),
    ] {
        assert_eq!(serde_json::to_string(&cells).expect("cells"), json);
        assert_eq!(
            serde_json::from_str::<FreeCellCells>(json).expect("cells"),
            cells
        );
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

#[test]
fn options_of_every_variant_project_serde_and_stay_in_bounds() {
    let all_changed = GameOptions {
        klondike_passes: StockPasses::One,
        klondike_any_empty: true,
        spider_deal_empty: true,
        golf_wrap: true,
        golf_king_stops: true,
        tripeaks_no_wrap: true,
        freecell_cells: FreeCellCells::Two,
        canfield_draw_one: true,
        canfield_partial_move: true,
        belle_lucie_merci: true,
        monte_carlo_auto_close: true,
        nestor_reserve_row: true,
    };
    for variant in Variant::ALL {
        let rules = variant.rules();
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
fn facts_draw_count_and_pyramid_kind_are_pinned() {
    fn expected_pyramid_kind(family: GameFamily) -> PyramidKind {
        match family {
            GameFamily::Pyramid => PyramidKind::Pyramid,
            GameFamily::TriPeaks => PyramidKind::Peak,
            GameFamily::Klondike
            | GameFamily::Spider
            | GameFamily::FreeCell
            | GameFamily::Yukon
            | GameFamily::Scorpion
            | GameFamily::Golf
            | GameFamily::Canfield
            | GameFamily::BelleLucie
            | GameFamily::MonteCarlo => PyramidKind::None,
        }
    }

    fn expected_draw_count(variant: Variant) -> u8 {
        match variant {
            Variant::Klondike(DrawCount::Three) | Variant::Canfield => 3,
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
                YukonRules::Classic
                | YukonRules::Russian
                | YukonRules::Alaska
                | YukonRules::Moosehide,
            )
            | Variant::Scorpion(ScorpionRules::ThreeBlindMice)
            | Variant::BelleLucie
            | Variant::MonteCarlo(MonteCarloRules::Classic | MonteCarloRules::Thirteens)
            | Variant::Nestor => 0,
        }
    }

    for variant in Variant::DEFINED {
        let facts = variant.rules().facts();
        assert_eq!(
            facts.draw_count,
            expected_draw_count(variant),
            "{variant:?}"
        );
        assert_eq!(
            facts.pyramid,
            expected_pyramid_kind(variant.family()),
            "{variant:?}"
        );
    }
}
