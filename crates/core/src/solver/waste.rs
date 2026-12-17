//! Shared waste-and-stock primitives and step helpers for Golf and TriPeaks: a non-recycling
//! stock, a waste top whose rank governs future plays, and `Draw`/`Play(index)` steps.

use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot};
use crate::rules::{RankWrap, rank_plays_onto};
use crate::solver::face::{self, NONE, cards_of, rank, rank_groups};
use crate::solver::search::{MoveSink, StepBuf, pack_draw_or_play, unpack_draw_or_play};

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
        self.waste != NO_WASTE && rank_plays_onto(card_rank, self.waste, wrap)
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
        if rank_bits == 0 {
            return false;
        }
        let groups = rank_groups(rank_bits, |a, b| rank_plays_onto(a, b, wrap));
        groups > self.stock_len + usize::from(can_start_now)
    }

    #[inline]
    pub(super) fn pack_tail(&self, prefix: u64) -> u64 {
        let with_stock = (prefix << STOCK_BITS) | (self.stock_len as u64);
        (with_stock << WASTE_BITS) | u64::from(self.waste)
    }
}

pub(super) fn ranks_of(piles: &[PileSnapshot], pile: PileRef) -> impl Iterator<Item = u8> + '_ {
    cards_of(piles, pile)
        .iter()
        .map(|table_card| rank(face::face(table_card.card)))
}

/// One search edge for stock-and-waste rank games: turn the stock or play one table card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver) enum Step {
    /// Turn the top stock card onto the waste.
    Draw,
    /// Play the card at this index onto the waste.
    Play(u8),
}

impl Step {
    pub(super) fn pack_with(self, limit: usize) -> Option<u16> {
        let play = match self {
            Self::Draw => None,
            Self::Play(at) => Some(at),
        };
        pack_draw_or_play(limit, play)
    }

    pub(super) fn unpack_with(limit: usize, raw: u16) -> Option<Self> {
        unpack_draw_or_play(limit, raw, Self::Draw, Self::Play)
    }
}

#[inline]
pub(super) fn collect_direct(
    can_draw: bool,
    limit: usize,
    can_play: impl Fn(usize) -> bool,
    out: &mut StepBuf<Step>,
) {
    if can_draw {
        out.push(Step::Draw);
    }
    out.extend(
        (0..limit)
            .filter(|&at| can_play(at))
            .filter_map(|at| u8::try_from(at).ok().map(Step::Play)),
    );
}

#[inline]
pub(super) fn order_steps(
    out: &mut StepBuf<Step>,
    direct: impl FnOnce(&mut StepBuf<Step>),
    score_play: impl Fn(usize) -> u32,
) {
    out.clear();
    direct(out);
    out.sort_desc_by_score(|step| match step {
        Step::Draw => 0,
        Step::Play(at) => score_play(usize::from(at)),
    });
}

#[inline]
pub(super) fn play_step<P>(
    pos: &mut P,
    step: Step,
    from: fn(u8) -> PileRef,
    on_draw: fn(&mut P),
    on_play: fn(&mut P, usize),
    sink: &mut impl MoveSink,
) {
    match step {
        Step::Draw => {
            sink.emit(|| Move::Stock);
            on_draw(pos);
        }
        Step::Play(at) => {
            sink.emit(|| Move::Transfer {
                from: from(at),
                to: PileRef::Waste,
                count: 1,
            });
            on_play(pos, usize::from(at));
        }
    }
}
