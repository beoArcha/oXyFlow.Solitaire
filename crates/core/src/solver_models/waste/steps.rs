//! Shared step encoding, generation, ordering, and execution helpers for Golf and TriPeaks.

use crate::moves::Move;
use crate::pile::PileRef;
use crate::solver_models::search::{MoveSink, StepBuf, pack_draw_or_play, unpack_draw_or_play};

/// One search edge for stock-and-waste rank games: turn the stock or play one table card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver_models) enum Step {
    /// Turn the top stock card onto the waste.
    Draw,
    /// Play the card at this index onto the waste.
    Play(u8),
}

impl Step {
    pub(in crate::solver_models) fn pack_with(self, limit: usize) -> Option<u16> {
        let play = match self {
            Self::Draw => None,
            Self::Play(at) => Some(at),
        };
        pack_draw_or_play(limit, play)
    }

    pub(in crate::solver_models) fn unpack_with(limit: usize, raw: u16) -> Option<Self> {
        unpack_draw_or_play(limit, raw, Self::Draw, Self::Play)
    }
}

#[inline]
pub(in crate::solver_models) fn collect_direct(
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
pub(in crate::solver_models) fn order_steps(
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
pub(in crate::solver_models) fn play_step<P>(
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

#[cfg(test)]
pub(in crate::solver_models) fn engine_move<P: Clone>(
    pos: &P,
    step: Step,
    from: fn(u8) -> PileRef,
    on_draw: fn(&mut P),
    on_play: fn(&mut P, usize),
) -> Option<Move> {
    let mut moves = Vec::new();
    let mut next = pos.clone();
    play_step(&mut next, step, from, on_draw, on_play, &mut moves);
    moves.pop()
}
