//! Compressing a Monte Carlo position into its remaining matching pairs and lone Kings for the
//! adjacency-closure dead test.

use super::super::grid::{GRID_SIZE, MAX_CARDS, THIRTEEN_RANK_SUM, slots_adjacent};
use super::super::position::Position;
use crate::solver_models::face::{KING, NONE};
use crate::variant::MonteCarloRules;

const RANKS: usize = 13;
pub(super) const MAX_PER_RANK: usize = 4;
/// Maximum matching pairs in a standard 52-card deck: `13 * C(4, 2) = 78` in Classic,
/// `6 * (4 * 4) = 96` in Thirteens.
pub(super) const MAX_MATCHING_PAIRS: usize = 96;
/// Number of complementary rank-sum pairs below King in Thirteens (`Ace+Q` through `6+7`).
const COMPLEMENT_GROUPS: usize = 6;

#[derive(Clone, Copy)]
pub(super) struct MatchPair {
    pub(super) first: usize,
    pub(super) second: usize,
    pub(super) initially_adjacent: bool,
}

pub(super) struct Compressed {
    pub(super) count: usize,
    pub(super) pairs: [MatchPair; MAX_MATCHING_PAIRS],
    pub(super) pair_len: usize,
    pub(super) kings: [u8; MAX_PER_RANK],
    pub(super) king_len: usize,
}

struct RankBuckets {
    count: usize,
    by_rank: [[u8; MAX_PER_RANK]; RANKS],
    rank_len: [usize; RANKS],
    slot_of: [u8; MAX_CARDS],
}

fn group_by_rank(pos: &Position) -> Option<RankBuckets> {
    let mut buckets = RankBuckets {
        count: 0,
        by_rank: [[0; MAX_PER_RANK]; RANKS],
        rank_len: [0; RANKS],
        slot_of: [NONE; MAX_CARDS],
    };
    let mut occ = pos.occupied;
    let mut rem = pos.remaining;
    while rem != 0 {
        let card = rem.trailing_zeros() as usize;
        if occ != 0 {
            buckets.slot_of[buckets.count] = occ.trailing_zeros() as u8;
            occ &= occ - 1;
        }
        let rank = usize::from(pos.ranks[card]);
        let idx = *buckets.rank_len.get(rank)?;
        *buckets.by_rank[rank].get_mut(idx)? = buckets.count as u8;
        buckets.rank_len[rank] = idx + 1;
        buckets.count += 1;
        rem &= rem - 1;
    }
    Some(buckets)
}

fn make_pair(slot_of: &[u8; MAX_CARDS], can_close: bool, a: usize, b: usize) -> MatchPair {
    let (first, second) = if a < b { (a, b) } else { (b, a) };
    let now_adj = slot_of[first] != NONE
        && slot_of[second] != NONE
        && slots_adjacent(usize::from(slot_of[first]), usize::from(slot_of[second]));
    let close_adj = can_close && second < GRID_SIZE && slots_adjacent(first, second);
    MatchPair {
        first,
        second,
        initially_adjacent: now_adj || close_adj,
    }
}

fn fill_classic_pairs(buckets: &RankBuckets, can_close: bool, out: &mut Compressed) {
    for (cards, &len) in buckets.by_rank.iter().zip(&buckets.rank_len) {
        let slice = &cards[..len];
        for (a, &first) in slice.iter().enumerate() {
            for &second in &slice[a + 1..] {
                out.pairs[out.pair_len] = make_pair(
                    &buckets.slot_of,
                    can_close,
                    usize::from(first),
                    usize::from(second),
                );
                out.pair_len += 1;
            }
        }
    }
}

fn fill_thirteens(buckets: &RankBuckets, can_close: bool, out: &mut Compressed) {
    for low in 0..COMPLEMENT_GROUPS {
        let high = usize::from(THIRTEEN_RANK_SUM) - low;
        let lows = &buckets.by_rank[low][..buckets.rank_len[low]];
        let highs = &buckets.by_rank[high][..buckets.rank_len[high]];
        for &a in lows {
            for &b in highs {
                out.pairs[out.pair_len] =
                    make_pair(&buckets.slot_of, can_close, usize::from(a), usize::from(b));
                out.pair_len += 1;
            }
        }
    }
    let king = usize::from(KING);
    let king_len = buckets.rank_len[king];
    out.kings[..king_len].copy_from_slice(&buckets.by_rank[king][..king_len]);
    out.king_len = king_len;
}

pub(super) fn compress(pos: &Position) -> Option<Compressed> {
    let buckets = group_by_rank(pos)?;
    let can_close = pos.has_unpacked_grid();
    let empty_pair = MatchPair {
        first: 0,
        second: 0,
        initially_adjacent: false,
    };
    let mut out = Compressed {
        count: buckets.count,
        pairs: [empty_pair; MAX_MATCHING_PAIRS],
        pair_len: 0,
        kings: [0; MAX_PER_RANK],
        king_len: 0,
    };
    match pos.rules {
        MonteCarloRules::Classic => fill_classic_pairs(&buckets, can_close, &mut out),
        MonteCarloRules::Thirteens => fill_thirteens(&buckets, can_close, &mut out),
    }
    Some(out)
}
