use super::*;
use crate::rng::SplitMix64;
use crate::solver::{
    DEFAULT_AUSTRALIAN_NODES, DEFAULT_FREECELL_NODES, DEFAULT_GOLF_NODES, DEFAULT_KLONDIKE_NODES,
    DEFAULT_PYRAMID_NODES, DEFAULT_SPIDER_MULTI_NODES, DEFAULT_SPIDER_NODES,
    DEFAULT_TRIPEAKS_NODES, DEFAULT_YUKON_NODES,
};
use std::collections::HashSet;
use std::fmt::Debug;

fn check_sequence<K>(budget: u64, keys: &[K])
where
    K: VisitedKey + Hash + Debug,
{
    let mut table = VisitedTable::with_budget(budget);
    let mut reference = HashSet::new();
    for &key in keys {
        let got = table.insert(key);
        let expected = reference.insert(key);
        assert_eq!(got, expected, "insert mismatch for key {key:?}");
        assert!(table.contains(key), "missing key {key:?}");
        assert_eq!(table.len(), reference.len(), "len mismatch");
    }
    for &key in keys {
        assert_eq!(table.contains(key), reference.contains(&key));
    }
}

fn check_absent<K>(table: &VisitedTable<K>, reference: &HashSet<K>, probes: &[K])
where
    K: VisitedKey + Hash + Debug,
{
    for &key in probes {
        assert_eq!(
            table.contains(key),
            reference.contains(&key),
            "contains mismatch for key {key:?}"
        );
    }
}

#[test]
fn differential_u32_random_and_low_bit_keys() {
    let mut rng = SplitMix64::new(0x101);
    for budget in [0, 1, 2, 7, 100, 10_000] {
        let pool_size = budget.max(16) as usize;
        let low_bit_pool: Vec<u32> = (0..pool_size)
            .map(|i| 0xA500_0000_u32 | (i as u32 & 0xFFFF))
            .collect();
        let mut seq = vec![0u32, 1, 0, u32::MAX, u32::MAX - 1, 1, 2, 3];
        for _ in 0..(pool_size * 3) {
            let pick = usize::try_from(rng.below(low_bit_pool.len() as u64)).unwrap();
            let key = low_bit_pool[pick];
            seq.push(key);
            seq.push(key ^ 1);
        }
        check_sequence(budget, &seq);

        let random_pool: Vec<u32> = (0..pool_size).map(|_| rng.next_u64() as u32).collect();
        let mut rand_seq = Vec::with_capacity(pool_size * 3);
        for _ in 0..(pool_size * 3) {
            let pick = usize::try_from(rng.below(random_pool.len() as u64)).unwrap();
            rand_seq.push(random_pool[pick]);
        }
        check_sequence(budget, &rand_seq);
    }
}

#[test]
fn differential_u64_random_and_low_bit_keys() {
    let mut rng = SplitMix64::new(0x202);
    for budget in [0, 1, 2, 7, 100, 10_000] {
        let pool_size = budget.max(16) as usize;
        let mut seq = vec![0u64, 1, 0, u64::MAX, u64::MAX - 1, 1 << 63, (1 << 63) | 1];
        for i in 0..(pool_size * 2) {
            let low = rng.next_u64() & 0xFFF;
            seq.push(0xDEAD_BEEF_0000_0000_u64 | low);
            seq.push(i as u64);
        }
        check_sequence(budget, &seq);

        let mut table = VisitedTable::with_budget(budget);
        let mut reference = HashSet::new();
        let mut probes = Vec::new();
        for _ in 0..pool_size {
            let key = rng.next_u64();
            assert_eq!(table.insert(key), reference.insert(key));
            probes.push(key ^ 1);
            probes.push(rng.next_u64());
        }
        check_absent(&table, &reference, &probes);
    }
}

#[test]
fn differential_u128_random_and_low_bit_keys() {
    let mut rng = SplitMix64::new(0x303);
    for budget in [0, 1, 2, 7, 100, 10_000] {
        let pool_size = budget.max(16) as usize;
        let high_prefix: u128 = 0x0123_4567_89AB_CDEF_FEDC_BA98_0000_0000;
        let mut seq = vec![0u128, 1, 0, u128::MAX, u128::MAX - 1, 1u128 << 64];
        for _ in 0..(pool_size * 3) {
            let low = u128::from(rng.next_u64() & 0x3FFF);
            let key = high_prefix | low;
            seq.push(key);
            seq.push(key ^ 1);
        }
        check_sequence(budget, &seq);

        let mut rand_seq = Vec::with_capacity(pool_size * 2);
        for _ in 0..pool_size {
            let key = (u128::from(rng.next_u64()) << 64) | u128::from(rng.next_u64());
            rand_seq.push(key);
            rand_seq.push(key);
        }
        check_sequence(budget, &rand_seq);
    }
}

#[test]
fn default_budgets_stay_at_or_below_load_limit_without_growth() {
    for budget in [
        DEFAULT_SPIDER_NODES,
        DEFAULT_KLONDIKE_NODES,
        DEFAULT_FREECELL_NODES,
        DEFAULT_YUKON_NODES,
        DEFAULT_SPIDER_MULTI_NODES,
        DEFAULT_AUSTRALIAN_NODES,
        DEFAULT_PYRAMID_NODES,
        DEFAULT_TRIPEAKS_NODES,
        DEFAULT_GOLF_NODES,
    ] {
        let slots = slots_for_budget(budget);
        let max_entries = budget + 1;
        assert!(
            max_entries * LOAD_DENOMINATOR <= (slots as u64) * LOAD_NUMERATOR,
            "budget {budget} exceeded 0.7 load with {slots} slots"
        );
        assert!(
            max_load_for(slots) as u64 >= max_entries,
            "budget {budget} max_load below max_entries"
        );
    }

    let budget = 10_000;
    let mut table = VisitedTable::<u64>::with_budget(budget);
    let initial = table.capacity();
    for key in 0..=budget {
        assert!(table.insert(key));
    }
    assert_eq!(table.capacity(), initial);
    assert_eq!(table.len() as u64, budget + 1);
}

#[test]
fn defensive_growth_preserves_all_keys_past_initial_budget() {
    let mut table = VisitedTable::<u64>::with_budget(10);
    let initial = table.capacity();
    let mut reference = HashSet::new();
    for key in 0..1_000u64 {
        assert_eq!(table.insert(key), reference.insert(key));
    }
    assert!(table.capacity() > initial);
    assert_eq!(table.len(), reference.len());
    for key in 0..1_000u64 {
        assert!(table.contains(key));
        assert!(!table.insert(key));
    }
}

#[test]
fn low_bit_keys_spread_across_slots_after_mix_and_fast_range() {
    let slots = slots_for_budget(1_024);
    let mut buckets = HashSet::new();
    for key in 0..1_024u32 {
        buckets.insert(fast_range(key.hash_u64(), slots));
    }
    assert!(
        buckets.len() > 500,
        "expected wide spread across {slots} slots, got only {} distinct initial slots",
        buckets.len()
    );
}

#[test]
fn full_budget_depth_first_searches_never_grow_visited_table() {
    use crate::game::{PyramidRules, Variant};
    use crate::solver::{SolveBudget, Verdict, solve_report};

    for (variant, seed, budget) in [
        (Variant::Golf, 7, 500),
        (Variant::TriPeaks, 8, 500),
        (Variant::Pyramid(PyramidRules::Classic), 49, 500),
        (Variant::Pyramid(PyramidRules::Relaxed), 96, 500),
    ] {
        let report = solve_report(variant, seed, SolveBudget::nodes(budget));
        assert_eq!(report.verdict, Verdict::Unknown, "{variant:?} seed {seed}");
        assert_eq!(report.nodes, budget, "{variant:?} seed {seed}");
    }
}
