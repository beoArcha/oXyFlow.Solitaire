use std::collections::{HashMap, HashSet};

use super::*;

#[test]
fn every_variant_has_a_unique_stable_name_and_round_trips_from_slug() {
    let mut names = HashSet::new();
    let mut slugs: HashMap<&'static str, Variant> = HashMap::new();

    for variant in Variant::ALL {
        let spec = variant.spec();
        assert!(!spec.name.is_empty(), "{variant:?}");
        assert!(
            spec.name
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte == b'_'),
            "stable name `{}` must be lowercase ASCII snake_case",
            spec.name
        );
        assert!(names.insert(spec.name), "duplicate name `{}`", spec.name);
        assert!(
            slugs.insert(spec.name, variant).is_none(),
            "slug collision `{}`",
            spec.name
        );
        assert_eq!(Variant::from_slug(spec.name), Some(variant), "{variant:?}");
        assert_eq!(
            Variant::from_slug(&format!("  {}  ", spec.name.to_ascii_uppercase())),
            Some(variant),
            "{variant:?}"
        );
        for &alias in spec.aliases {
            assert!(!alias.is_empty(), "{variant:?}");
            assert!(
                slugs.insert(alias, variant).is_none(),
                "alias collision `{alias}`"
            );
            assert_eq!(Variant::from_slug(alias), Some(variant), "{alias}");
            assert_eq!(
                Variant::from_slug(&alias.to_ascii_uppercase()),
                Some(variant),
                "{alias}"
            );
        }
    }

    assert_eq!(names.len(), Variant::ALL.len());
    assert_eq!(Variant::from_slug(""), None);
    assert_eq!(Variant::from_slug("   "), None);
    assert_eq!(Variant::from_slug("menu"), None);
    assert_eq!(Variant::from_slug("not_a_game"), None);
}

#[test]
fn game_family_all_covers_every_variant_in_menu_order() {
    let unique: HashSet<_> = GameFamily::ALL.into_iter().collect();
    assert_eq!(unique.len(), GameFamily::ALL.len());

    let mut seen_order = Vec::new();
    for variant in Variant::ALL {
        let family = variant.family();
        assert_eq!(family, variant.spec().family, "{variant:?}");
        if seen_order.last().copied() != Some(family) {
            seen_order.push(family);
        }
    }
    assert_eq!(seen_order, GameFamily::ALL);
}

#[test]
fn variant_spec_domain_facts_agree_with_fresh_deals() {
    for variant in Variant::DEFINED {
        let spec = variant.spec();
        let game = deal(variant, 7);
        let piles = game.piles();
        let stock_status = game.stock_status();

        let card_count: usize = piles.iter().map(|pile| pile.cards.len()).sum();
        assert_eq!(card_count, usize::from(spec.deck_size), "{variant:?}");

        let has_waste = piles.iter().any(|pile| pile.pile == PileRef::Waste);
        match spec.stock {
            StockKind::None => {
                assert!(stock_status.is_none(), "{variant:?}");
                assert!(!variant.has_stock(), "{variant:?}");
                assert!(!has_waste, "{variant:?}");
            }
            StockKind::DrawToWaste => {
                let status = stock_status.expect("DrawToWaste variant must report stock_status");
                assert!(status.deals_left.is_none(), "{variant:?}");
                assert!(variant.has_stock(), "{variant:?}");
                assert!(has_waste, "{variant:?}");
            }
            StockKind::DealRows => {
                let status = stock_status.expect("DealRows variant must report stock_status");
                assert!(status.deals_left.is_some(), "{variant:?}");
                assert!(variant.has_stock(), "{variant:?}");
                assert!(!has_waste, "{variant:?}");
            }
            StockKind::RefillGrid => {
                let status = stock_status.expect("RefillGrid variant must report stock_status");
                assert!(status.deals_left.is_none(), "{variant:?}");
                assert_eq!(status.recycles_left, Some(0), "{variant:?}");
                assert!(variant.has_stock(), "{variant:?}");
                assert!(!has_waste, "{variant:?}");
            }
        }

        let dealt_reserve = variant.family() != GameFamily::FreeCell
            && piles
                .iter()
                .any(|pile| matches!(pile.pile, PileRef::Cell(_)) && !pile.cards.is_empty());
        assert_eq!(spec.has_reserve, dealt_reserve, "{variant:?}");
        assert_eq!(variant.has_reserve(), spec.has_reserve, "{variant:?}");

        let has_foundations = piles
            .iter()
            .any(|pile| matches!(pile.pile, PileRef::Foundation(_)));
        assert_eq!(
            spec.foundation != FoundationOrder::None,
            has_foundations,
            "{variant:?}"
        );
        assert_eq!(
            spec.pair_removal,
            matches!(
                variant.family(),
                GameFamily::Pyramid | GameFamily::MonteCarlo
            ),
            "{variant:?}"
        );
        if spec.waste_moves {
            assert_eq!(spec.stock, StockKind::DrawToWaste, "{variant:?}");
        }
    }
}

#[test]
fn waste_moves_runs_and_foundation_order_match_variant_rules() {
    for variant in Variant::DEFINED {
        let spec = variant.spec();
        let expected_waste_moves = matches!(
            variant,
            Variant::Klondike(DrawCount::One | DrawCount::Three)
                | Variant::Pyramid(PyramidRules::Relaxed | PyramidRules::Classic)
                | Variant::Yukon(YukonRules::Australian)
                | Variant::Canfield
        );
        assert_eq!(spec.waste_moves, expected_waste_moves, "{variant:?}");

        let expected_runs = !matches!(
            variant.family(),
            GameFamily::Pyramid
                | GameFamily::Golf
                | GameFamily::TriPeaks
                | GameFamily::BelleLucie
                | GameFamily::MonteCarlo
        );
        assert_eq!(spec.runs, expected_runs, "{variant:?}");

        let expected_foundation = match variant {
            Variant::MonteCarlo(crate::MonteCarloRules::Thirteens) => {
                FoundationOrder::PairsToThirteen
            }
            _ => match variant.family() {
                GameFamily::Klondike
                | GameFamily::FreeCell
                | GameFamily::Yukon
                | GameFamily::BelleLucie => FoundationOrder::AceUp,
                GameFamily::Canfield => FoundationOrder::BaseUp,
                GameFamily::Spider | GameFamily::Scorpion => FoundationOrder::KingDown,
                GameFamily::Pyramid => FoundationOrder::PairsToThirteen,
                GameFamily::MonteCarlo => FoundationOrder::SameRankPairs,
                GameFamily::Golf | GameFamily::TriPeaks => FoundationOrder::None,
            },
        };
        assert_eq!(spec.foundation, expected_foundation, "{variant:?}");
    }
}

#[test]
fn all_twenty_one_variant_specs_are_pinned() {
    const fn row(
        variant: Variant,
        family: GameFamily,
        name: &'static str,
        aliases: &'static [&'static str],
        deck_stock: (u16, StockKind),
        flags: [bool; 4],
        foundation: FoundationOrder,
    ) -> (Variant, VariantSpec) {
        (
            variant,
            VariantSpec {
                family,
                name,
                aliases,
                deck_size: deck_stock.0,
                stock: deck_stock.1,
                has_reserve: flags[0],
                has_redeal: matches!(family, GameFamily::BelleLucie),
                waste_moves: flags[1],
                runs: flags[2],
                pair_removal: flags[3],
                foundation,
            },
        )
    }

    use FoundationOrder::{
        AceUp, BaseUp, KingDown, None as NoFoundation, PairsToThirteen, SameRankPairs,
    };
    use GameFamily as F;
    use StockKind::{DealRows, DrawToWaste, None as NoStock, RefillGrid};

    const S: u16 = SINGLE_DECK_SIZE;
    const D: u16 = DOUBLE_DECK_SIZE;

    let pinned = [
        row(
            Variant::Klondike(DrawCount::One),
            F::Klondike,
            "klondike_one",
            &["klondike", "klondike_1"],
            (S, DrawToWaste),
            [false, true, true, false],
            AceUp,
        ),
        row(
            Variant::Klondike(DrawCount::Three),
            F::Klondike,
            "klondike_three",
            &["klondike_3"],
            (S, DrawToWaste),
            [false, true, true, false],
            AceUp,
        ),
        row(
            Variant::Spider(SuitCount::One),
            F::Spider,
            "spider_one",
            &["spider", "spider_1"],
            (D, DealRows),
            [false, false, true, false],
            KingDown,
        ),
        row(
            Variant::Spider(SuitCount::Two),
            F::Spider,
            "spider_two",
            &["spider_2"],
            (D, DealRows),
            [false, false, true, false],
            KingDown,
        ),
        row(
            Variant::Spider(SuitCount::Four),
            F::Spider,
            "spider_four",
            &["spider_4"],
            (D, DealRows),
            [false, false, true, false],
            KingDown,
        ),
        row(
            Variant::FreeCell(FreeCellRules::Classic),
            F::FreeCell,
            "free_cell",
            &["freecell", "freecell_classic"],
            (S, NoStock),
            [false, false, true, false],
            AceUp,
        ),
        row(
            Variant::FreeCell(FreeCellRules::BakersGame),
            F::FreeCell,
            "bakers_game",
            &["freecell_bakers_game"],
            (S, NoStock),
            [false, false, true, false],
            AceUp,
        ),
        row(
            Variant::FreeCell(FreeCellRules::EightOff),
            F::FreeCell,
            "eight_off",
            &["freecell_eight_off"],
            (S, NoStock),
            [false, false, true, false],
            AceUp,
        ),
        row(
            Variant::FreeCell(FreeCellRules::SeahavenTowers),
            F::FreeCell,
            "seahaven_towers",
            &["seahaven", "freecell_seahaven_towers"],
            (S, NoStock),
            [false, false, true, false],
            AceUp,
        ),
        row(
            Variant::Pyramid(PyramidRules::Relaxed),
            F::Pyramid,
            "pyramid_relaxed",
            &["pyramid"],
            (S, DrawToWaste),
            [false, true, false, true],
            PairsToThirteen,
        ),
        row(
            Variant::Pyramid(PyramidRules::Classic),
            F::Pyramid,
            "pyramid_classic",
            &[],
            (S, DrawToWaste),
            [false, true, false, true],
            PairsToThirteen,
        ),
        row(
            Variant::Yukon(YukonRules::Classic),
            F::Yukon,
            "yukon_classic",
            &["yukon"],
            (S, NoStock),
            [false, false, true, false],
            AceUp,
        ),
        row(
            Variant::Yukon(YukonRules::Russian),
            F::Yukon,
            "yukon_russian",
            &["russian"],
            (S, NoStock),
            [false, false, true, false],
            AceUp,
        ),
        row(
            Variant::Yukon(YukonRules::Alaska),
            F::Yukon,
            "yukon_alaska",
            &["alaska"],
            (S, NoStock),
            [false, false, true, false],
            AceUp,
        ),
        row(
            Variant::Yukon(YukonRules::Moosehide),
            F::Yukon,
            "yukon_moosehide",
            &["moosehide"],
            (S, NoStock),
            [false, false, true, false],
            AceUp,
        ),
        row(
            Variant::Yukon(YukonRules::Australian),
            F::Yukon,
            "yukon_australian",
            &["australian"],
            (S, DrawToWaste),
            [false, true, true, false],
            AceUp,
        ),
        row(
            Variant::Scorpion(ScorpionRules::Classic),
            F::Scorpion,
            "scorpion_classic",
            &["scorpion"],
            (S, DealRows),
            [false, false, true, false],
            KingDown,
        ),
        row(
            Variant::Scorpion(ScorpionRules::Wasp),
            F::Scorpion,
            "scorpion_wasp",
            &["wasp"],
            (S, DealRows),
            [false, false, true, false],
            KingDown,
        ),
        row(
            Variant::Scorpion(ScorpionRules::ThreeBlindMice),
            F::Scorpion,
            "scorpion_three_blind_mice",
            &["three_blind_mice"],
            (S, NoStock),
            [true, false, true, false],
            KingDown,
        ),
        row(
            Variant::Golf,
            F::Golf,
            "golf",
            &[],
            (S, DrawToWaste),
            [false, false, false, false],
            NoFoundation,
        ),
        row(
            Variant::TriPeaks,
            F::TriPeaks,
            "tri_peaks",
            &["tripeaks"],
            (S, DrawToWaste),
            [false, false, false, false],
            NoFoundation,
        ),
        row(
            Variant::Canfield,
            F::Canfield,
            "canfield",
            &[],
            (S, DrawToWaste),
            [true, true, true, false],
            BaseUp,
        ),
        row(
            Variant::BelleLucie,
            F::BelleLucie,
            "belle_lucie",
            &["la_belle_lucie", "la-belle-lucie"],
            (S, NoStock),
            [false, false, false, false],
            AceUp,
        ),
        row(
            Variant::MonteCarlo(MonteCarloRules::Classic),
            F::MonteCarlo,
            "monte_carlo",
            &["montecarlo", "monte_carlo_classic"],
            (S, RefillGrid),
            [false, false, false, true],
            SameRankPairs,
        ),
        row(
            Variant::MonteCarlo(MonteCarloRules::Thirteens),
            F::MonteCarlo,
            "monte_carlo_thirteens",
            &["montecarlo_thirteens", "monte_carlo_13"],
            (S, RefillGrid),
            [false, false, false, true],
            PairsToThirteen,
        ),
        row(
            Variant::Nestor,
            F::MonteCarlo,
            "nestor",
            &[],
            (S, NoStock),
            [true, false, false, true],
            SameRankPairs,
        ),
    ];

    assert_eq!(pinned.len(), Variant::DEFINED.len());
    for ((variant, expected), listed) in pinned.into_iter().zip(Variant::DEFINED) {
        assert_eq!(variant, listed);
        assert_eq!(variant.spec(), expected, "{variant:?}");
    }
}
