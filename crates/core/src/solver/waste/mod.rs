//! Shared waste-and-stock primitives and step helpers for Golf and TriPeaks: a non-recycling
//! stock, a waste top whose rank governs future plays, and `Draw`/`Play(index)` steps.

mod steps;

use crate::pile::{PileRef, PileSnapshot};
use crate::rules::{RankWrap, rank_plays_onto, rank_plays_onto_with_king_stops};
use crate::solver::face::{self, NONE, cards_of, rank, rank_groups};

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

    #[inline]
    pub(super) fn is_dead(&self, rank_bits: u16, wrap: RankWrap, can_start_now: bool) -> bool {
        self.is_dead_with(rank_bits, wrap, false, can_start_now)
    }

    #[inline]
    pub(super) fn is_dead_with(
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

macro_rules! waste_model {
    ($key:ty, $limit:expr, $pile:expr) => {
        impl Position {
            fn play_step(&mut self, step: Step, sink: &mut impl $crate::solver::search::MoveSink) {
                $crate::solver::waste::play_step(self, step, $pile, Self::draw, Self::play, sink);
            }

            #[cfg(test)]
            fn engine_move(&self, step: Step) -> Option<$crate::moves::Move> {
                let mut moves = Vec::new();
                self.clone().play_step(step, &mut moves);
                moves.pop()
            }
        }

        impl $crate::solver::search::Model for Position {
            type Step = Step;
            type Key = $key;

            fn is_won(&self) -> bool {
                Position::is_won(self)
            }

            fn key(&self) -> $key {
                Position::key(self)
            }

            fn steps(&self, out: &mut $crate::solver::search::StepBuf<Step>) {
                self.ordered(out);
            }

            fn apply(&mut self, step: Step) {
                self.play_step(step, &mut $crate::solver::search::NoMoves);
            }

            fn replay(&mut self, step: Step, moves: &mut Vec<$crate::moves::Move>) {
                self.play_step(step, moves);
            }

            fn pack_step(step: Step) -> Option<u16> {
                step.pack_with($limit)
            }

            fn unpack_step(raw: u16) -> Option<Step> {
                Step::unpack_with($limit, raw)
            }

            fn settle(&mut self, _moves: &mut Vec<$crate::moves::Move>) {}

            fn is_dead(&self) -> bool {
                Position::is_dead(self)
            }

            fn search_depth_first(
                &self,
                prefix: &[$crate::moves::Move],
                budget: u64,
                hooks: $crate::solver::search::Hooks,
            ) -> $crate::solver::search::Searched {
                $crate::solver::search::run_depth_first_table(self, prefix, budget, hooks)
            }
        }

        /// Depth-first recipe with default node budget `budget`.
        pub(crate) const fn recipe(budget: u64) -> $crate::solver::recipe::SolverRecipe {
            $crate::solver::recipe::SolverRecipe::complete::<Position>(
                $crate::solver::search::Strategy::DepthFirst,
                budget,
            )
            .with_covers(covers)
        }
    };
}

pub(super) use waste_model;
