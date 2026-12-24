//! The deals the journeys play: a seed, the rule options and the moves that lead to the position a
//! journey needs, in the notation of the engine. The moves are pinned instead of asked from the
//! solver, so a journey costs no search and a better solver changes none. `tests/e2e/deals.rs`
//! holds every deal against what is said about it here.

use oxysol_core::notation::read_move;
use oxysol_core::{GameOptions, Move, MoveError, Session, Variant};

pub(crate) mod groups;
pub(crate) mod positions;
pub(crate) mod wins;

/// What is true of the game after the moves of a [`Deal`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ending {
    /// The game goes on.
    Open,
    /// The last move wins.
    Won,
    /// The engine offers the moves that finish the game.
    CertainWin,
    /// No legal move is left.
    NoMoves,
    /// Legal moves are left, and neither a hint nor the solver finds a win.
    NoWin,
}

/// A position a journey starts from.
#[derive(Clone)]
pub(crate) struct Deal {
    pub(crate) name: &'static str,
    pub(crate) variant: Variant,
    pub(crate) options: GameOptions,
    pub(crate) seed: u64,
    /// The moves from the deal to the position, separated by spaces.
    pub(crate) line: &'static str,
    /// Moves the position takes, each on its own.
    pub(crate) accepts: &'static [&'static str],
    /// Moves the position refuses, with the reason.
    pub(crate) refuses: &'static [(&'static str, MoveError)],
    /// Rule options under which the same line leads to the same place but every move of
    /// `accepts` is refused, with the reason.
    pub(crate) other_rules: Option<(GameOptions, MoveError)>,
    pub(crate) ending: Ending,
}

impl Deal {
    const fn new(name: &'static str, variant: Variant, seed: u64, line: &'static str) -> Self {
        Self {
            name,
            variant,
            options: GameOptions::DEFAULT,
            seed,
            line,
            accepts: &[],
            refuses: &[],
            other_rules: None,
            ending: Ending::Open,
        }
    }

    /// The move `code` of this deal's game.
    pub(crate) fn read(&self, code: &str) -> Move {
        read_move(self.variant, code).expect("a pinned move code can be read")
    }

    /// The moves of the line.
    pub(crate) fn moves(&self) -> Vec<Move> {
        let codes = self.line.split_whitespace();
        codes.map(|code| self.read(code)).collect()
    }

    /// A game of this deal under `options` with the whole line played.
    pub(crate) fn play_under(&self, options: GameOptions) -> Session {
        self.play_first(usize::MAX, options)
    }

    /// A game of this deal under `options` with the first `count` moves of the line played.
    pub(crate) fn play_first(&self, count: usize, options: GameOptions) -> Session {
        let mut session = Session::with_options(self.variant, self.seed, options);
        for code in self.line.split_whitespace().take(count) {
            let played = session.apply(self.read(code));
            assert_eq!(played, Ok(()), "{}: {code}", self.name);
        }
        session
    }
}

/// Every pinned deal.
pub(crate) fn all() -> impl Iterator<Item = &'static Deal> {
    let positions = positions::ALL.iter().chain(groups::ALL);
    positions.chain(wins::ALL).copied()
}
