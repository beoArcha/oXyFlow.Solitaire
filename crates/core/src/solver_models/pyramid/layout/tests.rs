use super::*;
use crate::game::{Game, PyramidRules, Variant, deal};
use crate::solver_models::pyramid::position::{MAX_RELAXED_RECYCLES, POSITIONS, TALON_CAPACITY};
use crate::solver_models::search::{Model, run_stored};
use crate::solver_models::tests::{CodecContract, Faults, NO_HOOKS, Picks};
use std::collections::HashSet;
use std::mem::{align_of, size_of};

const RULES: [PyramidRules; 2] = [PyramidRules::Relaxed, PyramidRules::Classic];
const SEEDS: u64 = 100;
const PICKS: Picks = Picks {
    steps: 120,
    choices: 3,
};
const COMPARED_SEEDS: u64 = 6;
const COMPARED_BUDGET: u64 = 10_000;
const UNWINNABLE_CLASSIC_SEED: u64 = 49;

fn from_game(rules: PyramidRules, game: &dyn Game) -> Position {
    let recycles = game.stock_status().and_then(|status| status.recycles_left);
    let mut position = Position::from_piles(rules, &game.piles(), recycles.unwrap_or(0)).unwrap();
    position.settle(&mut Vec::new());
    position
}

fn dealt(rules: PyramidRules, seed: u64) -> Position {
    from_game(rules, deal(Variant::Pyramid(rules), seed).as_ref())
}

const CONTRACT: CodecContract<Position, fn(&Position) -> Option<Layout>> = CodecContract {
    codec_of: Layout::of,
    same: Position::same,
};

#[derive(Default)]
struct Shown {
    recycled_once: bool,
    recycled_twice: bool,
    waste_full: bool,
    talon_card_removed: bool,
    pyramid_card_removed: bool,
}

impl Shown {
    fn record(&mut self, root: &Position, position: &Position) {
        self.recycled_once |= !position.classic && position.recycles_left == 1;
        self.recycled_twice |= !position.classic && position.recycles_left == 0;
        self.waste_full |= position.waste_len > 0 && position.stock_len() == 0;
        self.talon_card_removed |= position.talon_mask != root.talon_mask;
        self.pyramid_card_removed |= position.mask != root.mask;
    }
}

#[test]
fn code_is_exact_64_bits_and_node_is_16_bytes() {
    #[allow(dead_code, reason = "layout proof for T-70 Pyramid 16-byte node")]
    struct PackedNode(Code, u32, u16, u16);
    assert_eq!(size_of::<Code>(), 8);
    assert_eq!(align_of::<Code>(), 8);
    assert_eq!(size_of::<PackedNode>(), 16);
    assert_eq!(PAYLOAD_BITS, 59);
}

#[test]
fn random_reachable_positions_round_trip_from_dealt_and_mid_game_roots() {
    for rules in RULES {
        let mut shown = Shown::default();
        for seed in 0..SEEDS {
            let root = dealt(rules, seed);
            CONTRACT.check_walk(&root, seed, PICKS, |_, after| {
                shown.record(&root, after);
            });
        }
        assert!(shown.waste_full, "{rules:?}");
        assert!(shown.talon_card_removed, "{rules:?}");
        assert!(shown.pyramid_card_removed, "{rules:?}");
        if rules == PyramidRules::Relaxed {
            assert!(shown.recycled_once, "{rules:?}");
            assert!(shown.recycled_twice, "{rules:?}");
        }
    }
}

#[test]
fn every_position_of_a_random_game_is_a_root_and_so_are_its_children() {
    for rules in RULES {
        CONTRACT.check_random_games(Variant::Pyramid(rules), |game| from_game(rules, game));
    }
}

#[test]
fn extremes_of_every_field_and_all_rule_recycle_modes_fit_and_stay_distinct() {
    let relaxed_deal = deal(Variant::Pyramid(PyramidRules::Relaxed), 1);
    let piles = relaxed_deal.piles();
    let relaxed_2 = Position::from_piles(PyramidRules::Relaxed, &piles, 2).unwrap();
    let relaxed_1 = Position::from_piles(PyramidRules::Relaxed, &piles, 1).unwrap();
    let relaxed_0 = Position::from_piles(PyramidRules::Relaxed, &piles, 0).unwrap();
    let classic_0 = Position::from_piles(PyramidRules::Classic, &piles, 0).unwrap();

    let keys = [
        relaxed_2.key(),
        relaxed_1.key(),
        relaxed_0.key(),
        classic_0.key(),
    ];
    let unique: HashSet<u64> = keys.into_iter().collect();
    assert_eq!(unique.len(), 4);
    for &key in &keys {
        assert_eq!(key >> PAYLOAD_BITS, 0);
    }

    assert!(Position::from_piles(PyramidRules::Relaxed, &piles, 3).is_none());
    assert!(Position::from_piles(PyramidRules::Classic, &piles, 1).is_none());

    let layout = Layout::of(&relaxed_2).unwrap();
    assert_eq!(layout.encode(&relaxed_2), Some(relaxed_2.key()));
    for position in [&relaxed_2, &relaxed_1, &relaxed_0] {
        CONTRACT.assert_comes_back(&layout, position);
    }
    assert!(layout.encode(&classic_0).is_none());

    let mut all_drawn = relaxed_2.clone();
    for _ in 0..TALON_CAPACITY {
        all_drawn.draw();
    }
    assert_eq!(all_drawn.waste_len, TALON_CAPACITY as u8);
    assert_eq!(all_drawn.stock_len(), 0);
    CONTRACT.assert_comes_back(&layout, &all_drawn);

    let mut empty = relaxed_2.clone();
    empty.mask = 0;
    empty.talon_mask = 0;
    empty.waste_len = 0;
    empty.recycles_left = 0;
    assert_eq!(empty.key(), 0);
    CONTRACT.assert_comes_back(&layout, &empty);

    let classic_layout = Layout::of(&classic_0).unwrap();
    CONTRACT.assert_comes_back(&classic_layout, &classic_0);
    assert!(classic_layout.encode(&relaxed_0).is_none());
    assert_eq!(relaxed_2.mask, (1u32 << POSITIONS) - 1);
    assert_eq!(relaxed_2.recycles_left, MAX_RELAXED_RECYCLES);
}

#[test]
fn invalid_codes_are_refused_without_panicking() {
    let root = dealt(PyramidRules::Relaxed, 2);
    let layout = Layout::of(&root).unwrap();
    let valid = layout.encode(&root).unwrap();

    for bit in PAYLOAD_BITS..u64::BITS {
        assert!(layout.decode(valid | (1u64 << bit)).is_none(), "bit {bit}");
    }
    let classic_mode = (valid & !(MODE_LIMIT << MODE_SHIFT)) | (MODE_CLASSIC << MODE_SHIFT);
    assert!(layout.decode(classic_mode).is_none());

    let waste_too_high = (valid & !(WASTE_LIMIT << WASTE_SHIFT)) | (25u64 << WASTE_SHIFT);
    assert!(layout.decode(waste_too_high).is_none());

    let mut fewer_recycles = root.clone();
    fewer_recycles.recycles_left = 1;
    let layout_1 = Layout::of(&fewer_recycles).unwrap();
    assert!(layout_1.decode(valid).is_none());

    let mut reduced = root.clone();
    reduced.mask &= !1;
    reduced.talon_mask &= !1;
    let reduced_layout = Layout::of(&reduced).unwrap();
    assert!(reduced_layout.decode(valid).is_none());
}

#[test]
fn packed_and_whole_best_first_searches_agree() {
    for rules in RULES {
        for seed in 0..COMPARED_SEEDS {
            let root = dealt(rules, seed);
            let context = format!("{rules:?} seed {seed}");
            CONTRACT.assert_same_best_first(&root, COMPARED_BUDGET, &context);
        }
    }
}

#[test]
fn damaged_or_lost_code_ends_search_without_a_proof() {
    let root = dealt(PyramidRules::Classic, UNWINNABLE_CLASSIC_SEED);
    let faults = Faults {
        damage: |code: &Code| code | (1u64 << (u64::BITS - 1)),
        restores: &[0, 1, 20],
        keeps: &[0, 1, 2, 20],
    };
    CONTRACT.check_faults(&root, &faults, |faulty| {
        run_stored(&root, |_| Some(faulty), 100_000, NO_HOOKS)
    });
}
