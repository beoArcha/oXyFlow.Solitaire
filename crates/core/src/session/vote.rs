//! World sampling and quorum voting over solver completions for player-knowledge hints.

use super::position::visible_seed;
use super::sample::UnknownPool;
use super::stock_memory::StockMemory;
use crate::game::{Game, GameOptions, StockStatus, Variant};
use crate::moves::Move;
use crate::pile::PileSnapshot;
use crate::rng::SplitMix64;
use crate::solver::{self, SolveBudget, Verdict};

/// Number of completed worlds sampled when hinting under player knowledge with unknown cards.
pub(super) const SAMPLE_WORLDS: usize = 5;

/// Per-world solver node budget for each sampled completion, keeping p90 <= 150 ms for every
/// variant and worst < 500 ms in release even when comparing against the rule hint.
pub(super) const SAMPLE_WORLD_BUDGET: SolveBudget = SolveBudget::nodes(3_500);

/// Minimum world votes (a majority of `SAMPLE_WORLDS`) for a sampled move to be chosen.
pub(super) const VOTE_QUORUM: usize = 3;

/// Extra winning worlds a sampled override must score above a non-stock, non-revealing rule hint.
pub(super) const CLEAR_MARGIN: usize = 2;

/// Minimum world votes needed to override a non-stock rule hint that reveals a hidden card.
pub(super) const REVEALING_RULE_QUORUM: usize = SAMPLE_WORLDS - 1;

pub(super) struct SearchContext {
    pub(super) variant: Variant,
    pub(super) options: GameOptions,
}

impl SearchContext {
    pub(super) fn pick_sampled_move(
        &self,
        game: &dyn Game,
        piles: &[PileSnapshot],
        memory: &StockMemory,
        rule: impl FnOnce() -> Option<Move>,
        usable: impl Fn(Move) -> bool,
    ) -> Option<Move> {
        let votes = self.world_votes(piles, game.stock_status(), memory)?;
        let (cand, cand_wins) = quorum_winner(&votes, VOTE_QUORUM)?;
        if !usable(cand) {
            return None;
        }
        Some(self.resolve_against_rule(game, piles, memory, rule(), cand, cand_wins))
    }

    fn resolve_against_rule(
        &self,
        game: &dyn Game,
        piles: &[PileSnapshot],
        memory: &StockMemory,
        rule: Option<Move>,
        cand: Move,
        cand_wins: usize,
    ) -> Move {
        let Some(rule) = rule else {
            return cand;
        };
        if cand == rule || self.cand_beats_rule(game, piles, memory, rule, cand_wins) {
            cand
        } else {
            rule
        }
    }

    fn cand_beats_rule(
        &self,
        game: &dyn Game,
        piles: &[PileSnapshot],
        memory: &StockMemory,
        rule: Move,
        cand_wins: usize,
    ) -> bool {
        let mut probe = game.fork();
        if probe.apply(rule).is_err() {
            return true;
        }
        let next_piles = probe.piles();
        if rule == Move::Stock {
            return true;
        }
        if unseen_cards(&next_piles) != unseen_cards(piles) {
            return cand_wins >= REVEALING_RULE_QUORUM;
        }
        let next_memory = memory.after_move(Some(piles), &next_piles);
        let rwins = self.world_wins(&next_piles, probe.stock_status(), &next_memory);
        cand_wins >= rwins + CLEAR_MARGIN
    }

    pub(super) fn world_votes(
        &self,
        piles: &[PileSnapshot],
        stock_status: Option<StockStatus>,
        memory: &StockMemory,
    ) -> Option<Vec<(Move, usize)>> {
        let mut votes = Vec::new();
        self.sample_worlds(piles, stock_status, memory, |moves| {
            if let Some(&mv) = moves.first() {
                tally_vote(&mut votes, mv);
            }
        })?;
        Some(votes)
    }

    pub(super) fn world_wins(
        &self,
        piles: &[PileSnapshot],
        stock_status: Option<StockStatus>,
        memory: &StockMemory,
    ) -> usize {
        let mut wins = 0;
        let _ = self.sample_worlds(piles, stock_status, memory, |_| wins += 1);
        wins
    }

    fn sample_worlds(
        &self,
        piles: &[PileSnapshot],
        stock_status: Option<StockStatus>,
        memory: &StockMemory,
        mut on_win: impl FnMut(Vec<Move>),
    ) -> Option<()> {
        let pool = UnknownPool::build(self.variant, piles, memory)?;
        let seed = visible_seed(self.variant, self.options, piles, stock_status, memory);
        let mut rng = SplitMix64::new(seed);
        let mut world = pool.world_template();
        let mut shuffled = Vec::new();
        for _ in 0..SAMPLE_WORLDS {
            pool.fill_world(&mut rng, &mut shuffled, &mut world);
            if let Verdict::Winnable { moves } = solver::solve_from_piles(
                self.variant,
                self.options,
                &world,
                stock_status,
                SAMPLE_WORLD_BUDGET,
            ) {
                on_win(moves);
            }
        }
        Some(())
    }
}

pub(super) fn tally_vote(votes: &mut Vec<(Move, usize)>, mv: Move) {
    if let Some((_, count)) = votes.iter_mut().find(|(candidate, _)| *candidate == mv) {
        *count += 1;
    } else {
        votes.push((mv, 1));
    }
}

pub(super) fn quorum_winner(votes: &[(Move, usize)], min_votes: usize) -> Option<(Move, usize)> {
    let best = votes.iter().map(|&(_, count)| count).max()?;
    if best < min_votes {
        return None;
    }
    let mut winners = votes.iter().filter(|&&(_, count)| count == best);
    let &(winner, count) = winners.next()?;
    winners.next().is_none().then_some((winner, count))
}

pub(super) fn unseen_cards(piles: &[PileSnapshot]) -> usize {
    piles
        .iter()
        .map(|snapshot| snapshot.cards.iter().filter(|card| !card.face_up).count())
        .sum()
}
