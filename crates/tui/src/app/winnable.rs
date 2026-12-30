//! The winnable check in play. `w` asks two questions at once: whether the deal can be won,
//! which is the check of the deal that the history already stores, and whether the game can still
//! be won from the position now, which has its own lane in the solver so it never waits behind a
//! batch of deals.
//!
//! An answer belongs to a position of one game: the variant, the seed, the options and the moves
//! played so far.
//! After every input the position is compared with that of the running game, in
//! [`App::attend_solver`], so no command that moves cards has to know about the check; starting,
//! resuming or restarting a game drops the answer too, as the new game may be at the same position.
//! The two answers never contradict each other: a position that can be won makes the deal
//! winnable, and a deal that cannot be won makes the position unwinnable.

use oxysol_core::{GameOptions, Move, Session, Variant};

use super::App;
use crate::screens::board::Question;
use crate::solver::{Answer, DealCheck, Lane, Proof, Query, Win};

/// The position a question was asked about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Spot {
    pub(super) variant: Variant,
    pub(super) seed: u64,
    pub(super) options: GameOptions,
    pub(super) played: Vec<Move>,
}

impl Spot {
    pub(super) fn of(session: &Session) -> Self {
        Self {
            variant: session.variant(),
            seed: session.seed(),
            options: session.options(),
            played: session.played().to_vec(),
        }
    }

    pub(super) fn same_deal(&self, session: &Session) -> bool {
        self.variant == session.variant()
            && self.seed == session.seed()
            && self.options == session.options()
    }

    pub(super) fn is_where(&self, session: &Session) -> bool {
        self.same_deal(session) && self.played == session.played()
    }
}

/// How far the question about the position has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Stage {
    /// The solver works on the query with this id.
    Checking(u64),
    /// Nothing has been played, so the position is the deal and the answer is the deal's.
    AtDeal,
    Known(Proof),
}

impl Stage {
    fn question(self) -> Question {
        match self {
            Stage::AtDeal => Question::Deal,
            Stage::Checking(_) | Stage::Known(_) => Question::Here,
        }
    }

    fn is_checking(self) -> bool {
        match self {
            Stage::Checking(_) => true,
            Stage::AtDeal | Stage::Known(_) => false,
        }
    }

    fn is_open_to_refute(self) -> bool {
        match self {
            Stage::Checking(_) | Stage::Known(Proof::Unknown) => true,
            Stage::AtDeal | Stage::Known(Proof::Winnable | Proof::Unwinnable) => false,
        }
    }
}

/// The position asked about and what is known of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Asked {
    spot: Spot,
    stage: Stage,
    moves: Vec<Move>,
    win: Option<Win>,
}

impl Asked {
    pub(super) fn new(spot: Spot, stage: Stage, moves: Vec<Move>) -> Self {
        Self {
            spot,
            stage,
            moves,
            win: None,
        }
    }

    pub(super) fn at_deal(spot: Spot) -> Self {
        Self::new(spot, Stage::AtDeal, Vec::new())
    }

    pub(super) fn is_where(&self, session: &Session) -> bool {
        self.spot.is_where(session)
    }

    pub(super) fn stage_kind(&self) -> Stage {
        self.stage
    }

    pub(super) fn moves(&self) -> &[Move] {
        &self.moves
    }

    pub(super) fn owns(&self, id: u64) -> bool {
        self.stage == Stage::Checking(id)
    }

    /// Whether the position question is still being checked.
    pub(super) fn is_checking(&self) -> bool {
        self.stage.is_checking()
    }

    /// Whether nothing has been played, so the position is the deal and shows the deal's check.
    pub(super) fn is_at_deal(&self) -> bool {
        matches!(self.stage, Stage::AtDeal)
    }
}

impl App {
    /// The key `w`: asks the question about the deal and the one about the position, unless this
    /// very position was asked about already, in which case the status line repeats the answer.
    pub(super) fn ask_winnable(&mut self) {
        let Some(session) = self.screens.board.session() else {
            return;
        };
        if self
            .winnable
            .as_ref()
            .is_some_and(|asked| asked.spot.is_where(session))
        {
            self.repeat_winnable();
            return;
        }
        let spot = Spot::of(session);
        if self.screens.board.deal() == DealCheck::Unchecked {
            self.start_check(spot.variant, spot.seed, spot.options);
        }
        let stage = self.ask_position(&spot);
        self.winnable = Some(Asked::new(spot, stage, Vec::new()));
        self.show_here();
        match self.settled_answer() {
            Some((question, proof)) => {
                self.screens
                    .board
                    .announce_answer(question, proof, self.now, &self.glyphs);
            }
            None => self.screens.board.announce_asked(self.now, &self.glyphs),
        }
    }

    pub(super) fn ask_position(&mut self, spot: &Spot) -> Stage {
        if spot.played.is_empty() {
            return Stage::AtDeal;
        }
        if self.screens.board.deal() == DealCheck::Known(Proof::Unwinnable) {
            return Stage::Known(Proof::Unwinnable);
        }
        let id = self.next_query_id();
        self.screens.board.start_here_work(self.now);
        self.services.solver.submit(Query {
            id,
            variant: spot.variant,
            seed: spot.seed,
            options: spot.options,
            played: spot.played.clone(),
        });
        Stage::Checking(id)
    }

    /// The answer the question asked about already has: that of the position, or that of the deal
    /// while nothing has been played.
    fn settled_answer(&self) -> Option<(Question, Proof)> {
        let asked = self.winnable.as_ref()?;
        match self.here_check() {
            DealCheck::Known(proof) => Some((asked.stage.question(), proof)),
            DealCheck::Unchecked | DealCheck::Checking => None,
        }
    }

    fn repeat_winnable(&mut self) {
        if let Some((question, proof)) = self.settled_answer() {
            self.screens.board.repeat_answer(question, proof);
        }
    }

    /// What the facts say about the position now.
    fn here_check(&self) -> DealCheck {
        match self.winnable.as_ref().map(|asked| asked.stage) {
            None => DealCheck::Unchecked,
            Some(Stage::Checking(_)) => DealCheck::Checking,
            Some(Stage::AtDeal) => self.screens.board.deal(),
            Some(Stage::Known(proof)) => DealCheck::Known(proof),
        }
    }

    pub(super) fn show_here(&mut self) {
        let here = self.here_check();
        let win = match self.winnable.as_ref() {
            Some(asked) if asked.is_at_deal() => self.screens.board.win(Question::Deal),
            Some(asked) => asked.win,
            None => None,
        };
        self.screens.board.set_here(here);
        self.screens.board.set_win(Question::Here, win);
    }

    /// Called after every input, once all its moves are made: an answer about a position the game
    /// has left is dropped before the new answers of the solver are read.
    pub(super) fn attend_solver(&mut self) {
        self.follow_best_line();
        self.follow_winnable();
        self.poll_solver();
    }

    fn follow_winnable(&mut self) {
        let Some(asked) = self.winnable.as_ref() else {
            return;
        };
        let here = self
            .screens
            .board
            .session()
            .is_some_and(|session| asked.spot.is_where(session));
        if !here {
            self.drop_winnable();
        }
    }

    /// Forgets the question and cancels its query.
    pub(super) fn drop_winnable(&mut self) {
        self.best_move_wanted = false;
        if let Some(asked) = self.winnable.take()
            && asked.stage.is_checking()
        {
            self.services.solver.cancel(Lane::Position);
        }
        self.screens.board.set_here(DealCheck::Unchecked);
        self.screens.board.clear_best_move_wait();
    }

    fn set_stage(&mut self, stage: Stage) {
        if let Some(asked) = self.winnable.as_mut() {
            asked.stage = stage;
        }
    }

    /// The answer of the solver for the position asked about.
    pub(super) fn on_position_answer(&mut self, answer: Answer) {
        let (proof, win) = (answer.proof, answer.win());
        let moves = answer.moves;
        self.set_stage(Stage::Known(proof));
        let spot = self.winnable.as_ref().map(|asked| asked.spot.clone());
        if let Some(asked) = self.winnable.as_mut() {
            asked.moves = moves.clone();
            asked.win = win;
        }
        if proof == Proof::Winnable {
            if let Some(base) = spot {
                self.remember_line(base, moves.clone());
            }
            self.deal_follows_position();
        }
        self.show_here();
        self.screens
            .board
            .announce_answer(Question::Here, proof, self.now, &self.glyphs);
        if self.best_move_wanted {
            self.deliver_best_move(proof, &moves);
        }
    }

    /// A position that can be won makes the deal winnable and ends a check of the deal that still
    /// runs. The level of the deal then stays unknown, because only that check measures it.
    fn deal_follows_position(&mut self) {
        if self.screens.board.deal() == DealCheck::Known(Proof::Winnable) {
            return;
        }
        if self.check.take().is_some() {
            self.services.solver.cancel(Lane::Deals);
        }
        self.screens
            .board
            .set_deal(DealCheck::Known(Proof::Winnable));
        self.record_proof(Proof::Winnable);
    }

    /// The check of the deal has answered. While a question is open, a deal that cannot be won
    /// settles a position that was being checked or was left unknown. The status line belongs to the
    /// question asked last: after a question about a position the facts alone tell about the deal.
    pub(super) fn on_deal_answer(&mut self, proof: Proof, moves: &[Move]) {
        let Some(stage) = self.winnable.as_ref().map(|asked| asked.stage) else {
            return;
        };
        let refutes = proof == Proof::Unwinnable && stage.is_open_to_refute();
        if refutes {
            if stage.is_checking() {
                self.services.solver.cancel(Lane::Position);
            }
            self.set_stage(Stage::Known(Proof::Unwinnable));
        }
        self.show_here();
        if stage == Stage::AtDeal {
            self.screens
                .board
                .announce_answer(Question::Deal, proof, self.now, &self.glyphs);
        }
        if refutes {
            self.screens
                .board
                .announce_answer(Question::Here, proof, self.now, &self.glyphs);
        }
        if self.best_move_wanted && (stage == Stage::AtDeal || refutes) {
            self.deliver_best_move(proof, moves);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::Harness;

    fn test_spot() -> Spot {
        Spot {
            variant: Variant::Klondike(oxysol_core::DrawCount::One),
            seed: 42,
            options: GameOptions::DEFAULT,
            played: Vec::new(),
        }
    }

    #[test]
    fn here_check_and_settled_answer_agree_for_every_stage_and_deal() {
        let mut h = Harness::new();
        let spot = test_spot();
        let stages = [
            Stage::Checking(1),
            Stage::AtDeal,
            Stage::Known(Proof::Winnable),
            Stage::Known(Proof::Unwinnable),
            Stage::Known(Proof::Unknown),
        ];
        let deals = [
            DealCheck::Unchecked,
            DealCheck::Checking,
            DealCheck::Known(Proof::Winnable),
            DealCheck::Known(Proof::Unwinnable),
            DealCheck::Known(Proof::Unknown),
        ];
        for stage in stages {
            for deal in deals {
                h.app.screens.board.set_deal(deal);
                h.app.winnable = Some(Asked::new(spot.clone(), stage, Vec::new()));
                let expected = match h.app.here_check() {
                    DealCheck::Known(proof) => Some((stage.question(), proof)),
                    DealCheck::Unchecked | DealCheck::Checking => None,
                };
                assert_eq!(h.app.settled_answer(), expected, "{stage:?} {deal:?}");
            }
        }
    }

    #[test]
    fn on_deal_answer_refutes_only_checking_or_unknown_positions() {
        let mut h = Harness::new();
        let spot = test_spot();
        for (stage, expected) in [
            (Stage::Checking(7), Stage::Known(Proof::Unwinnable)),
            (
                Stage::Known(Proof::Unknown),
                Stage::Known(Proof::Unwinnable),
            ),
            (Stage::AtDeal, Stage::AtDeal),
            (Stage::Known(Proof::Winnable), Stage::Known(Proof::Winnable)),
        ] {
            h.app.winnable = Some(Asked::new(spot.clone(), stage, Vec::new()));
            h.app.on_deal_answer(Proof::Unwinnable, &[]);
            assert_eq!(
                h.app.winnable.as_ref().map(|asked| asked.stage),
                Some(expected),
                "{stage:?}"
            );
        }
    }
}
