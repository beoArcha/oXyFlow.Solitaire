//! A game in progress with history. Undo, redo, restart and restore all rebuild the game by
//! replaying the move log from the seed (decision T-03); no move is ever inverted.

use crate::game::{Game, GameOptions, Variant, deal_with};
use crate::moves::{Move, MoveError};
use serde::{Deserialize, Serialize};
use std::cell::OnceCell;
use thiserror::Error;

mod position;

use position::position_key;

type Dealer = fn(Variant, u64, GameOptions) -> Box<dyn Game>;

/// Everything needed to rebuild a session: the deal, its options, the move log and the history cursor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionRecord {
    pub variant: Variant,
    pub seed: u64,
    #[serde(default, skip_serializing_if = "is_default_options")]
    pub options: GameOptions,
    pub moves: Vec<Move>,
    /// Number of moves currently applied; moves after it can be redone.
    pub cursor: usize,
}

fn is_default_options(options: &GameOptions) -> bool {
    options.is_default()
}

/// Why a [`SessionRecord`] cannot be restored.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RestoreError {
    #[error("history cursor {cursor} is beyond the {len} recorded moves")]
    CursorBeyondMoves { cursor: usize, len: usize },
    #[error("recorded move {index} was rejected while replaying")]
    MoveRejected {
        index: usize,
        #[source]
        source: MoveError,
    },
}

/// A game plus its move log. The game is always the deal with `moves[..cursor]` applied.
pub struct Session {
    variant: Variant,
    seed: u64,
    options: GameOptions,
    dealer: Dealer,
    game: Box<dyn Game>,
    moves: Vec<Move>,
    cursor: usize,
    /// The key of every position from the deal up to `moves.len()`: as many entries as moves plus
    /// one, so the positions the game has had so far are `..=cursor` (T-85).
    positions: Vec<u64>,
    /// What this position answers, kept until the position changes (T-85).
    answers: Answers,
}

/// The answers of one position, worked out at the first question. A new position gets an empty
/// set, so nothing computed for the old one can leak into it.
#[derive(Default)]
struct Answers {
    legal_moves: OnceCell<Vec<Move>>,
    hint: OnceCell<Option<Move>>,
}

fn replay(
    dealer: Dealer,
    variant: Variant,
    seed: u64,
    options: GameOptions,
    moves: &[Move],
    keys: bool,
) -> Result<(Box<dyn Game>, Vec<u64>), RestoreError> {
    let mut game = dealer(variant, seed, options);
    let mut positions = Vec::new();
    if keys {
        positions.push(position_key(&game.piles()));
    }
    for (index, &mv) in moves.iter().enumerate() {
        game.apply(mv)
            .map_err(|source| RestoreError::MoveRejected { index, source })?;
        if keys {
            positions.push(position_key(&game.piles()));
        }
    }
    Ok((game, positions))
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
        let positions = vec![position_key(&game.piles())];
        Self {
            variant,
            seed,
            options,
            dealer,
            game,
            moves: Vec::new(),
            cursor: 0,
            positions,
            answers: Answers::default(),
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
        let applied = moves.get(..cursor).unwrap_or_default();
        let (game, applied_positions) = replay(dealer, variant, seed, options, applied, true)?;
        let positions = if cursor < moves.len() {
            replay(dealer, variant, seed, options, &moves, true)?.1
        } else {
            applied_positions
        };
        Ok(Self {
            variant,
            seed,
            options,
            dealer,
            game,
            moves,
            cursor,
            positions,
            answers: Answers::default(),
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
        self.game.apply(mv)?;
        self.moves.truncate(self.cursor);
        self.moves.push(mv);
        self.cursor = self.moves.len();
        self.positions.truncate(self.cursor);
        self.positions.push(position_key(&self.game.piles()));
        self.position_changed();
        Ok(())
    }

    /// Steps one move back. `false` at the start of the history.
    pub fn undo(&mut self) -> bool {
        let Some(target) = self.cursor.checked_sub(1) else {
            return false;
        };
        let applied = self.moves.get(..target).unwrap_or_default();
        let Ok((game, _)) = replay(
            self.dealer,
            self.variant,
            self.seed,
            self.options,
            applied,
            false,
        ) else {
            return false;
        };
        self.game = game;
        self.cursor = target;
        self.position_changed();
        true
    }

    /// Re-applies the next undone move. `false` at the end of the history.
    pub fn redo(&mut self) -> bool {
        let Some(&mv) = self.moves.get(self.cursor) else {
            return false;
        };
        if self.game.apply(mv).is_err() {
            return false;
        }
        self.cursor += 1;
        self.position_changed();
        true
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
        self.moves.clear();
        self.cursor = 0;
        self.positions.clear();
        self.positions.push(position_key(&self.game.piles()));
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

    /// The best hint that does not return to a position this game has already had: the first of
    /// [`Game::hint_candidates`] whose result is not among the positions so far. `None` when every
    /// candidate repeats. Pure: neither the game nor the history changes, and the answer is
    /// worked out at the first question and kept until the position changes.
    pub fn hint(&self) -> Option<Move> {
        *self.answers.hint.get_or_init(|| self.find_hint())
    }

    fn find_hint(&self) -> Option<Move> {
        self.game.hint_candidates().into_iter().find(|&mv| {
            let mut next = self.game.fork();
            next.apply(mv)
                .is_ok_and(|()| !self.reached(position_key(&next.piles())))
        })
    }

    fn reached(&self, key: u64) -> bool {
        self.positions
            .get(..=self.cursor)
            .unwrap_or_default()
            .contains(&key)
    }

    fn position_changed(&mut self) {
        self.answers = Answers::default();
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
mod tests;
