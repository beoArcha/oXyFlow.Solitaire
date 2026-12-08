use std::collections::{HashMap, HashSet};

use super::*;
use crate::achievements::variant_name;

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
        assert_eq!(spec.name, variant_name(variant), "{variant:?}");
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
    for variant in Variant::ALL {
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
        }

        let dealt_reserve = piles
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
            variant.family() == GameFamily::Pyramid,
            "{variant:?}"
        );
        if spec.waste_moves {
            assert_eq!(spec.stock, StockKind::DrawToWaste, "{variant:?}");
        }
    }
}

#[test]
fn waste_moves_runs_and_foundation_order_match_variant_rules() {
    for variant in Variant::ALL {
        let spec = variant.spec();
        let expected_waste_moves = matches!(
            variant,
            Variant::Klondike(DrawCount::One | DrawCount::Three)
                | Variant::Pyramid(PyramidRules::Relaxed | PyramidRules::Classic)
                | Variant::Yukon(YukonRules::Australian)
        );
        assert_eq!(spec.waste_moves, expected_waste_moves, "{variant:?}");

        let expected_runs = !matches!(
            variant.family(),
            GameFamily::Pyramid | GameFamily::Golf | GameFamily::TriPeaks
        );
        assert_eq!(spec.runs, expected_runs, "{variant:?}");

        let expected_foundation = match variant.family() {
            GameFamily::Klondike | GameFamily::FreeCell | GameFamily::Yukon => {
                FoundationOrder::AceUp
            }
            GameFamily::Spider | GameFamily::Scorpion => FoundationOrder::KingDown,
            GameFamily::Pyramid => FoundationOrder::PairsToThirteen,
            GameFamily::Golf | GameFamily::TriPeaks => FoundationOrder::None,
        };
        assert_eq!(spec.foundation, expected_foundation, "{variant:?}");
    }
}
