//! Shared waste-and-stock primitives and step helpers for Golf and TriPeaks: a non-recycling
//! stock, a waste top whose rank governs future plays, and `Draw`/`Play(index)` steps.

mod matching;
mod steps;

use crate::pile::{PileRef, PileSnapshot};
use crate::rules::{RankWrap, rank_plays_onto, rank_plays_onto_with_king_stops};
use crate::solver_models::face::{self, NONE, cards_of, rank, rank_groups};
use crate::solver_models::recipe::{FromStart, SolverRecipe};
use crate::solver_models::search::Strategy;
use crate::variant::GameOptions;
use matching::can_match_ranks;

#[cfg(test)]
pub(super) use steps::engine_move;
pub(super) use steps::{Step, collect_direct, order_steps, play_step};

pub(super) const STOCK_CAPACITY: usize = 24;
/// Empty waste sentinel (`0..=12` are Ace..King).
pub(super) const NO_WASTE: u8 = face::RANKS;
/// Stock count `0..=STOCK_CAPACITY` (`24 < 32`).
pub(super) const STOCK_BITS: u32 = 5;
/// Waste rank `0..=12` or `NO_WASTE` (`13 < 16`).
pub(super) const WASTE_BITS: u32 = 4;

/// Non-recycling stock and waste top rank shared by Golf and TriPeaks.
#[derive(Clone)]
pub(super) struct RankStock {
    stock: [u8; STOCK_CAPACITY],
    stock_len: usize,
    waste: u8,
}

impl RankStock {
    pub(super) fn from_piles(piles: &[PileSnapshot]) -> Option<Self> {
        let mut stock = [NONE; STOCK_CAPACITY];
        let mut stock_len = 0;
        for rank_value in ranks_of(piles, PileRef::Stock) {
            *stock.get_mut(stock_len)? = rank_value;
            stock_len += 1;
        }
        let waste = ranks_of(piles, PileRef::Waste).last().unwrap_or(NO_WASTE);
        Some(Self {
            stock,
            stock_len,
            waste,
        })
    }

    #[inline]
    pub(super) fn can_draw(&self) -> bool {
        self.stock_len > 0
    }

    #[inline]
    pub(super) fn can_play_rank(&self, card_rank: u8, wrap: RankWrap) -> bool {
        self.can_play_rank_with(card_rank, wrap, false)
    }

    #[inline]
    pub(super) fn can_play_rank_with(
        &self,
        card_rank: u8,
        wrap: RankWrap,
        king_stops: bool,
    ) -> bool {
        self.waste != NO_WASTE
            && rank_plays_onto_with_king_stops(card_rank, self.waste, wrap, king_stops)
    }

    #[inline]
    pub(super) fn play_rank(&mut self, card_rank: u8) {
        self.waste = card_rank;
    }

    #[inline]
    pub(super) fn draw(&mut self) {
        if let Some(next) = self.stock_len.checked_sub(1) {
            self.stock_len = next;
            self.waste = self.stock[next];
        }
    }

    /// True when no winning sequence can clear the remaining table cards: either the remaining
    /// ranks form more groups than chains can start, or no matching pairs every table card with
    /// a distinct accepting waste occurrence from the table, stock, or usable current waste.
    #[inline]
    pub(super) fn is_dead_with_counts(
        &self,
        table_counts: &[u8; face::RANKS as usize],
        wrap: RankWrap,
        king_stops: bool,
        can_start_now: bool,
    ) -> bool {
        let mut rank_bits = 0u16;
        for (r, &cnt) in table_counts.iter().enumerate() {
            if cnt > 0 {
                rank_bits |= 1 << r;
            }
        }
        if self.is_dead_with(rank_bits, wrap, king_stops, can_start_now) {
            return true;
        }
        let mut supply = *table_counts;
        for &stock_rank in &self.stock[..self.stock_len] {
            supply[usize::from(stock_rank)] += 1;
        }
        if can_start_now && self.waste != NO_WASTE {
            supply[usize::from(self.waste)] += 1;
        }
        if king_stops {
            supply[usize::from(face::KING)] = 0;
        }
        !can_match_ranks(table_counts, &supply, wrap, king_stops)
    }

    /// True when the remaining ranks form more groups than chains can still start: each
    /// stock card left starts one chain, plus the chain the current waste can already
    /// continue when `can_start_now`, and every group needs a chain of its own.
    #[inline]
    fn is_dead_with(
        &self,
        rank_bits: u16,
        wrap: RankWrap,
        king_stops: bool,
        can_start_now: bool,
    ) -> bool {
        if rank_bits == 0 {
            return false;
        }
        let groups = if king_stops {
            king_stops_groups(rank_bits, wrap)
        } else {
            rank_groups(rank_bits, |a, b| rank_plays_onto(a, b, wrap))
        };
        groups > self.stock_len + usize::from(can_start_now)
    }

    #[inline]
    pub(super) fn pack_tail(&self, prefix: u64) -> u64 {
        let with_stock = (prefix << STOCK_BITS) | (self.stock_len as u64);
        (with_stock << WASTE_BITS) | u64::from(self.waste)
    }
}

/// Rank groups when a king on the waste ends a chain: the other ranks are grouped on
/// their own, and a remaining king adds a group unless a rank it can be played onto is
/// also out, so the king can continue that rank's group instead of starting one.
fn king_stops_groups(rank_bits: u16, wrap: RankWrap) -> usize {
    let king_bit = 1u16 << face::KING;
    let non_king = rank_bits & !king_bit;
    let groups = rank_groups(non_king, |a, b| rank_plays_onto(a, b, wrap));
    let king_has_predecessor = (0..face::RANKS)
        .any(|card| non_king & (1 << card) != 0 && rank_plays_onto(face::KING, card, wrap));
    let king_needs_group = rank_bits & king_bit != 0 && !king_has_predecessor;
    groups + usize::from(king_needs_group)
}

pub(super) fn ranks_of(piles: &[PileSnapshot], pile: PileRef) -> impl Iterator<Item = u8> + '_ {
    cards_of(piles, pile)
        .iter()
        .map(|table_card| rank(face::face(table_card.card)))
}

pub(super) const fn depth_first_recipe<M: FromStart>(
    budget: u64,
    covers: fn(GameOptions) -> bool,
) -> SolverRecipe {
    SolverRecipe::complete::<M>(Strategy::DepthFirst, budget).with_covers(covers)
}
