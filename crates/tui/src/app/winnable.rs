//! The winnable check in play (T-47). `w` asks two questions at once: whether the deal can be won,
//! which is the check of the deal that the history already stores, and whether the game can still
//! be won from the position now, which has its own lane in the solver so it never waits behind a
//! batch of deals.
//!
//! An answer belongs to a position: the variant, the seed and the moves played so far. After every
//! input the position is compared with that of the running game, in [`App::follow_winnable`] and
//! nowhere else; when it differs the answer is dropped and its query cancelled, so no command that
//! moves cards has to know about the check. The two answers never contradict each other: a
//! position that can be won makes the deal winnable, and a deal that cannot be won leaves no
//! position to ask about.

use oxysol_core::{Move, Session, Variant};

use super::App;
use crate::screens::board::Question;
use crate::solver::{DealCheck, Lane, Proof, Query};

/// The position a question was asked about.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Spot {
    variant: Variant,
    seed: u64,
    played: Vec<Move>,
}

impl Spot {
    fn of(session: &Session) -> Self {
        Self {
            variant: session.variant(),
            seed: session.seed(),
            played: session.played().to_vec(),
        }
    }

    fn is_where(&self, session: &Session) -> bool {
        self.variant == session.variant()
            && self.seed == session.seed()
            && self.played == session.played()
    }
}

/// How far the question about the position has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// The solver works on the query with this id.
    Checking(u64),
    /// Nothing has been played, so the position is the deal and the answer is the deal's.
    AtDeal,
    Known(Proof),
}

/// The position asked about and what is known of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Asked {
    spot: Spot,
    stage: Stage,
}

impl Asked {
    pub(super) fn owns(&self, id: u64) -> bool {
        self.stage == Stage::Checking(id)
    }
}

impl App {
    /// The key `w`: asks the question about the deal and the one about the position, unless this
    /// very position was asked about already, in which case the status line repeats the answer.
    pub(super) fn ask_winnable(&mut self) {
        let Some(session) = self.board.session() else {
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
        if self.board.deal() == DealCheck::Unchecked {
            self.start_check(spot.variant, spot.seed);
        }
        let stage = self.ask_position(&spot);
        self.winnable = Some(Asked { spot, stage });
        self.show_here();
        self.board.announce_asked(self.now, &self.glyphs);
    }

    fn ask_position(&mut self, spot: &Spot) -> Stage {
        if spot.played.is_empty() {
            return Stage::AtDeal;
        }
        if self.board.deal() == DealCheck::Known(Proof::Unwinnable) {
            return Stage::Known(Proof::Unwinnable);
        }
        let id = self.next_query_id();
        self.solver.submit(Query {
            id,
            variant: spot.variant,
            seed: spot.seed,
            played: spot.played.clone(),
        });
        Stage::Checking(id)
    }

    fn repeat_winnable(&mut self) {
        let answer = match (
            self.winnable.as_ref().map(|asked| asked.stage),
            self.board.deal(),
        ) {
            (Some(Stage::Known(proof)), _) => Some((Question::Here, proof)),
            (Some(Stage::AtDeal), DealCheck::Known(proof)) => Some((Question::Deal, proof)),
            _ => None,
        };
        if let Some((question, proof)) = answer {
            self.board.repeat_answer(question, proof);
        }
    }

    /// What the facts say about the position now.
    fn here_check(&self) -> DealCheck {
        match self.winnable.as_ref().map(|asked| asked.stage) {
            None => DealCheck::Unchecked,
            Some(Stage::Checking(_)) => DealCheck::Checking,
            Some(Stage::AtDeal) => self.board.deal(),
            Some(Stage::Known(proof)) => DealCheck::Known(proof),
        }
    }

    fn show_here(&mut self) {
        let here = self.here_check();
        self.board.set_here(here);
    }

    /// Called after every input, next to `poll_solver`: drops the answer when the running game is
    /// no longer at the position it was asked about, and keeps the two answers consistent.
    pub(super) fn follow_winnable(&mut self) {
        let Some(asked) = self.winnable.as_ref() else {
            return;
        };
        let moved = !self
            .board
            .session()
            .is_some_and(|session| asked.spot.is_where(session));
        if moved {
            self.drop_winnable();
            return;
        }
        let refuted = self.board.deal() == DealCheck::Known(Proof::Unwinnable);
        if refuted && matches!(asked.stage, Stage::Checking(_)) {
            self.solver.cancel(Lane::Position);
            self.set_stage(Stage::Known(Proof::Unwinnable));
        }
        self.show_here();
    }

    fn drop_winnable(&mut self) {
        if let Some(Asked {
            stage: Stage::Checking(_),
            ..
        }) = self.winnable.take()
        {
            self.solver.cancel(Lane::Position);
        }
        self.board.set_here(DealCheck::Unchecked);
    }

    fn set_stage(&mut self, stage: Stage) {
        if let Some(asked) = self.winnable.as_mut() {
            asked.stage = stage;
        }
    }

    /// The answer of the solver for the position asked about.
    pub(super) fn on_position_answer(&mut self, proof: Proof) {
        let refuted = self.board.deal() == DealCheck::Known(Proof::Unwinnable);
        let proof = if refuted { Proof::Unwinnable } else { proof };
        self.set_stage(Stage::Known(proof));
        if proof == Proof::Winnable {
            self.deal_follows_position();
        }
        self.show_here();
        self.board
            .announce_answer(Question::Here, proof, self.now, &self.glyphs);
    }

    fn deal_follows_position(&mut self) {
        if self.board.deal() == DealCheck::Known(Proof::Winnable) {
            return;
        }
        if self.check.take().is_some() {
            self.solver.cancel(Lane::Deals);
        }
        self.board.set_deal(DealCheck::Known(Proof::Winnable));
        self.record_proof(Proof::Winnable);
    }

    /// Tells the status line the answer for the deal, when a question is open.
    pub(super) fn announce_deal(&mut self, proof: Proof) {
        if self.winnable.is_some() {
            self.board
                .announce_answer(Question::Deal, proof, self.now, &self.glyphs);
        }
    }
}
