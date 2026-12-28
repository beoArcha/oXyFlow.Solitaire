//! Exact rank-supply matching for non-recycling stock-and-waste games.
//!
//! In any winning sequence, each remaining table card `c` is played onto a distinct waste card
//! occurrence `w(c)` whose rank accepts `c.rank`, because playing `c` covers `w(c)` permanently.
//! Every `w(c)` comes from the remaining table cards, the remaining stock cards, or the current
//! waste card (only when some currently free table card can play onto it; otherwise the first move
//! must draw and covers the waste immediately). When a king stops a chain, kings cannot serve as
//! `w(c)`. If no matching covers all remaining table cards, no winning sequence can exist.
//!
//! Because each rank plays onto at most two adjacent ranks, the bipartite graph between table
//! cards and waste occurrences decomposes into two paths without wrap, one path with wrap and
//! king stops, or one 26-cycle with wrap and no king stops. On a path, matching left vertices in
//! order and greedily taking capacity from the earlier right neighbor is exact; on the 26-cycle,
//! trying each feasible count matched from ace to king breaks it into a path.

use crate::rules::RankWrap;
use crate::solver_models::face;

const RANKS_LEN: usize = face::RANKS as usize;
const EVEN_COUNT: usize = 7;
const ODD_COUNT: usize = 6;
const NON_KING_COUNT: usize = RANKS_LEN - 1;

/// Rank order walking the alternating 26-cycle: even ranks first, then odd ranks.
const CYCLE_LEFT: [usize; RANKS_LEN] = [0, 2, 4, 6, 8, 10, 12, 1, 3, 5, 7, 9, 11];
/// Right-side rank order aligned with [`CYCLE_LEFT`]: odd ranks first, then even ranks ending at
/// king so wrap-around connects the last entry back to ace.
const CYCLE_RIGHT: [usize; RANKS_LEN] = [1, 3, 5, 7, 9, 11, 0, 2, 4, 6, 8, 10, 12];

fn gather(counts: &[u8; RANKS_LEN], order: [usize; RANKS_LEN]) -> [u8; RANKS_LEN] {
    std::array::from_fn(|i| counts[order[i]])
}

/// Checks whether a path-bipartite graph has a matching covering every element of `left`.
///
/// When `starts_with_right` is `false`, `left[i]` connects to `right[i - 1]` and `right[i]`;
/// when `true`, `left[i]` connects to `right[i]` and `right[i + 1]`.
fn can_match_path(left: &[u8], right: &[u8], starts_with_right: bool) -> bool {
    let mut r_idx = usize::from(starts_with_right);
    let mut prev_rem = if starts_with_right { right[0] } else { 0 };
    for &need_total in left {
        let need = need_total.saturating_sub(prev_rem);
        let Some(&next_cap) = right.get(r_idx) else {
            if need > 0 {
                return false;
            }
            prev_rem = 0;
            continue;
        };
        r_idx += 1;
        if need > next_cap {
            return false;
        }
        prev_rem = next_cap - need;
    }
    true
}

/// Returns `true` when every table card in `left` can be matched to a distinct accepting waste
/// occurrence in `right` under `wrap` and `king_stops`.
pub(super) fn can_match_ranks(
    left: &[u8; RANKS_LEN],
    right: &[u8; RANKS_LEN],
    wrap: RankWrap,
    king_stops: bool,
) -> bool {
    let mut l_cyc = gather(left, CYCLE_LEFT);
    let mut r_cyc = gather(right, CYCLE_RIGHT);
    if wrap == RankWrap::NoWrap {
        return can_match_path(&l_cyc[..EVEN_COUNT], &r_cyc[..ODD_COUNT], false)
            && can_match_path(&l_cyc[EVEN_COUNT..], &r_cyc[ODD_COUNT..], true);
    }
    if king_stops {
        return can_match_path(&l_cyc, &r_cyc[..NON_KING_COUNT], false);
    }
    let (orig_l0, orig_r12) = (l_cyc[0], r_cyc[NON_KING_COUNT]);
    (0..=orig_l0.min(orig_r12)).any(|ace_to_king| {
        l_cyc[0] = orig_l0 - ace_to_king;
        r_cyc[NON_KING_COUNT] = orig_r12 - ace_to_king;
        can_match_path(&l_cyc, &r_cyc, false)
    })
}

#[cfg(test)]
mod tests {
    use super::{RANKS_LEN, can_match_ranks};
    use crate::rng::SplitMix64;
    use crate::rules::{RankWrap, rank_plays_onto_with_king_stops};

    fn augment(
        u: usize,
        adj: &[Vec<usize>],
        match_r: &mut [Option<usize>],
        seen: &mut [bool],
    ) -> bool {
        for &v in &adj[u] {
            if seen[v] {
                continue;
            }
            seen[v] = true;
            if match_r[v].is_none() || augment(match_r[v].unwrap(), adj, match_r, seen) {
                match_r[v] = Some(u);
                return true;
            }
        }
        false
    }

    fn exact_match_reference(
        left: &[u8; RANKS_LEN],
        right: &[u8; RANKS_LEN],
        wrap: RankWrap,
        king_stops: bool,
    ) -> bool {
        let mut r_ranks = Vec::new();
        for (r, &cnt) in right.iter().enumerate() {
            for _ in 0..cnt {
                r_ranks.push(r as u8);
            }
        }
        let mut adj = Vec::new();
        for (l, &cnt) in left.iter().enumerate() {
            let lr = l as u8;
            let neighbors: Vec<usize> = r_ranks
                .iter()
                .enumerate()
                .filter(|&(_, &rr)| rank_plays_onto_with_king_stops(lr, rr, wrap, king_stops))
                .map(|(idx, _)| idx)
                .collect();
            for _ in 0..cnt {
                adj.push(neighbors.clone());
            }
        }
        let mut match_r = vec![None; r_ranks.len()];
        for u in 0..adj.len() {
            let mut seen = vec![false; r_ranks.len()];
            if !augment(u, &adj, &mut match_r, &mut seen) {
                return false;
            }
        }
        true
    }

    #[test]
    fn matches_independent_bipartite_matcher_on_random_counts() {
        let mut rng = SplitMix64::new(0x0193_b000);
        let modes = [
            (RankWrap::NoWrap, false),
            (RankWrap::NoWrap, true),
            (RankWrap::Wrap, false),
            (RankWrap::Wrap, true),
        ];
        for _ in 0..2_000 {
            let left: [u8; RANKS_LEN] = std::array::from_fn(|_| rng.below(5) as u8);
            let mut right: [u8; RANKS_LEN] = std::array::from_fn(|i| left[i] + rng.below(3) as u8);
            for &(wrap, king_stops) in &modes {
                if king_stops {
                    right[usize::from(crate::solver_models::face::KING)] = 0;
                }
                assert_eq!(
                    can_match_ranks(&left, &right, wrap, king_stops),
                    exact_match_reference(&left, &right, wrap, king_stops),
                    "wrap={wrap:?} king_stops={king_stops} left={left:?} right={right:?}"
                );
            }
        }
    }

    #[test]
    fn detects_path_and_cycle_deficits_missed_by_per_rank_counts() {
        let mut left = [0u8; RANKS_LEN];
        left[0] = 2;
        left[2] = 2;
        let mut right = [0u8; RANKS_LEN];
        right[1] = 2;
        right[3] = 1;
        assert!(!can_match_ranks(&left, &right, RankWrap::NoWrap, false));
        right[3] = 2;
        assert!(can_match_ranks(&left, &right, RankWrap::NoWrap, false));

        let mut left = [0u8; RANKS_LEN];
        left[12] = 2;
        let mut right = [0u8; RANKS_LEN];
        right[11] = 1;
        right[0] = 0;
        assert!(!can_match_ranks(&left, &right, RankWrap::Wrap, true));
        right[0] = 1;
        assert!(can_match_ranks(&left, &right, RankWrap::Wrap, true));
    }
}
