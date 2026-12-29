//! A game in progress with history. Undo and restore rebuild the game by replaying the move log
//! from the seed, restart re-deals it, and redo re-applies the next recorded move; no move is ever
//! inverted.

use crate::game::{Game, GameOptions, HintKnowledge, Variant, deal_with};
use crate::moves::{Move, MoveError};
use std::cell::OnceCell;

mod hint;
mod no_win;
mod position;
mod record;
mod sample;
mod stock_memory;
mod vote;

pub use hint::HintAnswer;
pub(crate) use position::position_key;
use record::replay;
pub use record::{RestoreError, SessionRecord};
use stock_memory::StockMemory;

type Dealer = fn(Variant, u64, GameOptions) -> Box<dyn Game>;

/// A game plus its move log. The game is always the deal with `moves[..cursor]` applied.
pub struct Session {
    variant: Variant,
    seed: u64,
    options: GameOptions,
    dealer: Dealer,
    game: Box<dyn Game>,
    moves: Vec<Move>,
    cursor: usize,
    /// The key of every position from the deal through the whole move log: as many entries as
    /// moves plus one, so the positions of the current history are `..=cursor`.
    positions: Vec<u64>,
    /// Snapshot of remembered stock cards and their talon indices at every position `0..=moves.len()`.
    stock_memories: Vec<StockMemory>,
    /// What this position answers, kept until the position changes.
    answers: Answers,
    knowledge: HintKnowledge,
}

/// The answers of one position, worked out at the first question. A new position gets an empty
/// set, so nothing computed for the old one can leak into it.
#[derive(Default)]
struct Answers {
    legal_moves: OnceCell<Vec<Move>>,
    hint: OnceCell<Option<Move>>,
    hint_answer: OnceCell<HintAnswer>,
    rule_hint: OnceCell<Option<Move>>,
}

impl Session {
    /// Starts a fresh deal of `variant` from `seed` with default options.
    pub fn new(variant: Variant, seed: u64) -> Self {
        Self::with_options(variant, seed, GameOptions::DEFAULT)
    }

    /// Starts a fresh deal of `variant` from `seed` with `options` (normalized to `variant`).
    pub fn with_options(variant: Variant, seed: u64, options: GameOptions) -> Self {
        Self::with_dealer(variant, seed, options.for_variant(variant), deal_with)
    }

    pub(crate) fn with_dealer(
        variant: Variant,
        seed: u64,
        options: GameOptions,
        dealer: Dealer,
    ) -> Self {
        let options = options.for_variant(variant);
        let game = dealer(variant, seed, options);
        let piles = game.piles();
        let positions = vec![position_key(&piles)];
        let limit = StockMemory::limit_for(variant, HintKnowledge::DEFAULT);
        let stock_memories = vec![StockMemory::initial(limit, &piles)];
        Self {
            variant,
            seed,
            options,
            dealer,
            game,
            moves: Vec::new(),
            cursor: 0,
            positions,
            stock_memories,
            answers: Answers::default(),
            knowledge: HintKnowledge::DEFAULT,
        }
    }

    /// Rebuilds a session by replaying `record`. The whole log is validated, including the
    /// part after the cursor that can still be redone.
    pub fn restore(record: SessionRecord) -> Result<Self, RestoreError> {
        Self::restore_with(record, deal_with)
    }

    pub(crate) fn restore_with(
        record: SessionRecord,
        dealer: Dealer,
    ) -> Result<Self, RestoreError> {
        let SessionRecord {
            variant,
            seed,
            options,
            moves,
            cursor,
        } = record;
        let options = options.for_variant(variant);
        if cursor > moves.len() {
            return Err(RestoreError::CursorBeyondMoves {
                cursor,
                len: moves.len(),
            });
        }
        let limit = StockMemory::limit_for(variant, HintKnowledge::DEFAULT);
        let applied = moves.get(..cursor).unwrap_or_default();
        let first = replay(dealer, variant, seed, options, applied, Some(limit))?;
        let (positions, stock_memories) = if cursor < moves.len() {
            let full = replay(dealer, variant, seed, options, &moves, Some(limit))?;
            (full.positions, full.stock_memories)
        } else {
            (first.positions, first.stock_memories)
        };
        Ok(Self {
            variant,
            seed,
            options,
            dealer,
            game: first.game,
            moves,
            cursor,
            positions,
            stock_memories,
            answers: Answers::default(),
            knowledge: HintKnowledge::DEFAULT,
        })
    }

    /// The serializable state of this session.
    pub fn record(&self) -> SessionRecord {
        SessionRecord {
            variant: self.variant,
            seed: self.seed,
            options: self.options,
            moves: self.moves.clone(),
            cursor: self.cursor,
        }
    }

    /// Applies `mv` and drops any moves that could have been redone. A rejected move changes
    /// neither the game nor the history.
    pub fn apply(&mut self, mv: Move) -> Result<(), MoveError> {
        let limit = self.stock_limit();
        let before = (limit > 0).then(|| self.game.piles());
        self.game.apply(mv)?;
        let after = self.game.piles();
        let memory = self.stock_memories.get(self.cursor).map_or_else(
            || StockMemory::initial(limit, &after),
            |current| current.after_move(before.as_deref(), &after),
        );
        self.moves.truncate(self.cursor);
        self.moves.push(mv);
        self.cursor = self.moves.len();
        self.positions.truncate(self.cursor);
        self.positions.push(position_key(&after));
        self.stock_memories.truncate(self.cursor);
        self.stock_memories.push(memory);
        self.position_changed();
        Ok(())
    }

    /// Tries `mv` on a copy of the game and changes nothing: not the position, the history or the
    /// counters. The answer is the one [`Session::apply`] would give for the move now.
    pub fn probe(&self, mv: Move) -> Result<(), MoveError> {
        self.game.fork().apply(mv)
    }

    /// Steps one move back. `Ok(false)` at the start of the history; `Err` when the logged
    /// moves no longer replay, leaving the session unchanged.
    pub fn undo(&mut self) -> Result<bool, RestoreError> {
        let Some(target) = self.cursor.checked_sub(1) else {
            return Ok(false);
        };
        let applied = self.moves.get(..target).unwrap_or_default();
        let replayed = replay(
            self.dealer,
            self.variant,
            self.seed,
            self.options,
            applied,
            None,
        )?;
        self.game = replayed.game;
        self.cursor = target;
        self.position_changed();
        Ok(true)
    }

    /// Re-applies the next undone move. `Ok(false)` at the end of the history; `Err` when the
    /// logged move is refused, leaving the session unchanged.
    pub fn redo(&mut self) -> Result<bool, RestoreError> {
        let Some(&mv) = self.moves.get(self.cursor) else {
            return Ok(false);
        };
        let index = self.cursor;
        self.game
            .apply(mv)
            .map_err(|source| RestoreError::MoveRejected { index, source })?;
        self.cursor += 1;
        self.position_changed();
        Ok(true)
    }

    /// The moves applied now, in order: the way from the deal to the current position. A read of
    /// the log, so it costs no copy of the whole record.
    pub fn played(&self) -> &[Move] {
        self.moves.get(..self.cursor).unwrap_or_default()
    }

    /// Whether [`Session::undo`] has a move to step back over.
    pub fn can_undo(&self) -> bool {
        self.cursor > 0
    }

    /// Whether [`Session::redo`] has an undone move to re-apply.
    pub fn can_redo(&self) -> bool {
        self.cursor < self.moves.len()
    }

    /// How many moves are applied now: every executed move counts once, an undo takes one back
    /// and a redo puts it again, so it equals the history cursor.
    pub fn moves_made(&self) -> usize {
        self.cursor
    }

    /// Back to the dealt position of the same seed with an empty history.
    pub fn restart(&mut self) {
        self.game = (self.dealer)(self.variant, self.seed, self.options);
        let piles = self.game.piles();
        self.moves.clear();
        self.cursor = 0;
        self.positions.clear();
        self.positions.push(position_key(&piles));
        self.stock_memories.clear();
        self.stock_memories
            .push(StockMemory::initial(self.stock_limit(), &piles));
        self.position_changed();
    }

    /// The current game, read-only; every change goes through [`Session::apply`].
    pub fn game(&self) -> &dyn Game {
        self.game.as_ref()
    }

    /// Every move the game allows now, as [`Game::legal_moves`] gives them. Worked out at the
    /// first question and kept until the position changes.
    pub fn legal_moves(&self) -> &[Move] {
        self.answers
            .legal_moves
            .get_or_init(|| self.game.legal_moves())
    }

    fn position_changed(&mut self) {
        self.answers = Answers::default();
    }

    pub(super) fn stock_limit(&self) -> usize {
        StockMemory::limit_for(self.variant, self.knowledge)
    }

    pub(super) fn rebuild_stock_memories(&mut self, limit: usize) -> Result<(), RestoreError> {
        let replayed = replay(
            self.dealer,
            self.variant,
            self.seed,
            self.options,
            &self.moves,
            Some(limit),
        )?;
        self.stock_memories = replayed.stock_memories;
        Ok(())
    }

    /// The moves that finish the current game when it is a certain win, see
    /// [`Game::forced_finish`]. Nothing is applied: the caller plays them through
    /// [`Session::apply`], so each one is recorded in the history.
    pub fn forced_finish(&self) -> Option<Vec<Move>> {
        self.game.forced_finish()
    }

    /// The variant being played.
    pub fn variant(&self) -> Variant {
        self.variant
    }

    /// The seed of the deal.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// The options of the deal (normalized to the variant).
    pub fn options(&self) -> GameOptions {
        self.options
    }
}

#[cfg(test)]
mod cache_tests;
#[cfg(test)]
mod hint_tests;
#[cfg(test)]
mod no_win_tests;
#[cfg(test)]
mod stock_memory_tests;
#[cfg(test)]
mod tests;
