//! Super hint ("Best move"): asks the solver for the current position through the same
//! `Lane::Position` path (and `Lane::Deals` at the start of a deal) as the winnable check,
//! reuses any cached answer from it, and keeps the proven winning line while the player follows
//! it forward. Another move, an undo, a restart or a new game drops the line.

use oxysol_core::{GameOptions, Move, Session, Variant};

use super::App;
use super::winnable::{Asked, Spot, Stage};
use crate::effect::Effect;
use crate::solver::{DealCheck, Proof};

/// A proven winning line from `base`, kept while the player follows it forward.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct BestLine {
    base: Spot,
    moves: Vec<Move>,
    /// Longest prefix length reached on this line, so an undo drops it even when landing back on
    /// `base` or an earlier step of the line.
    furthest: usize,
}

impl BestLine {
    fn new(base: Spot, moves: Vec<Move>) -> Self {
        let furthest = base.played.len();
        Self {
            base,
            moves,
            furthest,
        }
    }

    fn matches_forward(&self, session: &Session) -> Option<usize> {
        if !self.base.same_deal(session) {
            return None;
        }
        let played = session.played();
        if played.len() < self.furthest {
            return None;
        }
        let base_len = self.base.played.len();
        let offset = played.len().checked_sub(base_len)?;
        if played.get(..base_len)? != self.base.played.as_slice() {
            return None;
        }
        let rest = played.get(base_len..)?;
        if rest != self.moves.get(..offset)? {
            return None;
        }
        Some(offset)
    }

    fn next_move(&self, session: &Session) -> Option<Move> {
        let offset = self.matches_forward(session)?;
        self.moves
            .get(offset)
            .copied()
            .filter(|mv| session.legal_moves().contains(mv))
    }

    pub(super) fn advance(&mut self, session: &Session) -> bool {
        let Some(offset) = self.matches_forward(session) else {
            return false;
        };
        if offset >= self.moves.len() {
            return false;
        }
        self.furthest = session.played().len();
        true
    }
}

/// The winning line cached for the deal start of one game (`played.is_empty()`), from either the
/// chosen-deal check or the winnable-deal search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DealMoves {
    variant: Variant,
    seed: u64,
    options: GameOptions,
    moves: Vec<Move>,
}

impl DealMoves {
    pub(super) fn new(variant: Variant, seed: u64, options: GameOptions, moves: Vec<Move>) -> Self {
        Self {
            variant,
            seed,
            options,
            moves,
        }
    }

    fn matches(&self, session: &Session) -> bool {
        self.variant == session.variant()
            && self.seed == session.seed()
            && self.options == session.options()
    }
}

impl App {
    /// Handles `b` (`check_switch = true`) and full-knowledge `h` (`check_switch = false`) through
    /// one path to the solver.
    pub(super) fn ask_best_move(&mut self, check_switch: bool) {
        if check_switch && !self.settings.best_move {
            self.screens.board.refuse_best_move_off();
            return;
        }
        if !self.screens.board.winnable_available() {
            self.screens.board.refuse_best_move_unavailable();
            return;
        }
        let Some(session) = self.screens.board.session() else {
            return;
        };
        if let Some(mv) = self
            .solver
            .best_line
            .as_ref()
            .and_then(|line| line.next_move(session))
        {
            self.screens.board.show_best_move(mv);
            return;
        }
        if self.reuse_cached_best_move() {
            return;
        }
        self.start_best_move_search();
    }

    fn reuse_cached_best_move(&mut self) -> bool {
        let Some(session) = self.screens.board.session() else {
            return false;
        };
        let asked_here = self
            .solver
            .winnable
            .as_ref()
            .filter(|asked| asked.is_where(session))
            .map(|asked| (asked.stage_kind(), asked.moves().to_vec()));
        if let Some((stage, moves)) = asked_here {
            return self.reuse_asked(stage, &moves);
        }
        if session.played().is_empty() {
            return self.reuse_deal_start();
        }
        false
    }

    fn reuse_asked(&mut self, stage: Stage, moves: &[Move]) -> bool {
        match stage {
            Stage::Checking(_) => {
                self.wait_for_best_move();
                true
            }
            Stage::AtDeal => self.reuse_deal_start(),
            Stage::Known(proof) => {
                self.deliver_best_move(proof, moves);
                true
            }
        }
    }

    fn reuse_deal_start(&mut self) -> bool {
        match self.screens.board.deal() {
            DealCheck::Unchecked => false,
            DealCheck::Checking => {
                self.attach_at_deal();
                self.wait_for_best_move();
                true
            }
            DealCheck::Known(proof) => {
                let moves = self.matching_deal_moves();
                self.deliver_best_move(proof, &moves);
                true
            }
        }
    }

    fn attach_at_deal(&mut self) {
        if let Some(session) = self.screens.board.session() {
            self.solver.winnable = Some(Asked::at_deal(Spot::of(session)));
        }
    }

    fn matching_deal_moves(&self) -> Vec<Move> {
        let (Some(session), Some(deal_moves)) = (
            self.screens.board.session(),
            self.solver.deal_moves.as_ref(),
        ) else {
            return Vec::new();
        };
        if deal_moves.matches(session) {
            deal_moves.moves.clone()
        } else {
            Vec::new()
        }
    }

    fn start_best_move_search(&mut self) {
        let Some(session) = self.screens.board.session() else {
            return;
        };
        let spot = Spot::of(session);
        if spot.played.is_empty() {
            self.start_check(spot.variant, spot.seed, spot.options);
            self.solver.winnable = Some(Asked::at_deal(spot));
        } else {
            let stage = self.ask_position(&spot);
            self.solver.winnable = Some(Asked::new(spot, stage, Vec::new()));
            self.show_here();
        }
        self.wait_for_best_move();
    }

    fn wait_for_best_move(&mut self) {
        self.solver.best_move_wanted = true;
        self.screens
            .board
            .announce_best_move_asked(self.now, &self.view.glyphs);
    }

    /// Stores the winning line of a deal start so pressing `b` before moving needs no new search.
    pub(super) fn record_deal_moves(
        &mut self,
        variant: Variant,
        seed: u64,
        options: GameOptions,
        moves: Vec<Move>,
    ) {
        self.solver.record_deal_moves(variant, seed, options, moves);
    }

    pub(super) fn clear_deal_moves(&mut self) {
        self.solver.clear_deal_moves();
    }

    pub(super) fn remember_line(&mut self, base: Spot, moves: Vec<Move>) {
        if moves.is_empty() {
            return;
        }
        self.solver.best_line = Some(BestLine::new(base, moves));
    }

    /// Keeps `best_line` while the player follows it forward and drops it on another move, an
    /// undo, a restart or a new game.
    pub(super) fn follow_best_line(&mut self) {
        self.solver.follow_best_line(self.screens.board.session());
    }

    pub(super) fn drop_best_line(&mut self) {
        self.solver.drop_best_line();
    }

    pub(super) fn deliver_best_move(&mut self, proof: Proof, moves: &[Move]) {
        self.solver.best_move_wanted = false;
        let effect = match proof {
            Proof::Winnable => {
                let first = moves.first().copied();
                let (spot, legal) = match self.screens.board.session() {
                    Some(session) => (
                        Some(Spot::of(session)),
                        first.is_some_and(|mv| session.legal_moves().contains(&mv)),
                    ),
                    None => (None, false),
                };
                match (first, spot, legal) {
                    (Some(mv), Some(base), true) => {
                        self.remember_line(base, moves.to_vec());
                        self.screens.board.show_best_move(mv);
                        Effect::None
                    }
                    _ => self.screens.board.show_best_move_not_found(),
                }
            }
            Proof::Unwinnable => self.screens.board.show_best_move_no_win(),
            Proof::Unknown => self.screens.board.show_best_move_not_found(),
        };
        if !matches!(effect, Effect::None) {
            self.apply(effect);
        }
    }
}
