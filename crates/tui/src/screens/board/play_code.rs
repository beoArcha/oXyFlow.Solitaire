//! Playing a move by its snapshot code (P8-78): the way the bridge and the MCP server name a move
//! without finding the card on the screen.

use oxysol_core::MoveError;
use oxysol_core::notation::{NotationError, read_move};
use thiserror::Error;

use super::BoardScreen;
use crate::screens::Effect;
use crate::storage::counters::MoveSource;

/// Why a move code was not played. Every variant leaves the game, its history and its counters as
/// they were.
#[derive(Debug, Error)]
pub enum PlayError {
    #[error("no game is running on the board")]
    NoGame,
    #[error("the game is won")]
    Won,
    #[error("the move code `{code}` cannot be read")]
    Unreadable {
        code: String,
        #[source]
        source: NotationError,
    },
    #[error("`{code}` cannot be played: {source}")]
    Illegal {
        code: String,
        #[source]
        source: MoveError,
    },
}

impl BoardScreen {
    /// Plays the move code `code` of the running game as the player's own move: the same counters,
    /// cues, history, save and win handling a move of the hand or the mouse gets, because the move
    /// goes through [`BoardScreen::play_from`] like every other. The engine is asked on a copy of
    /// the game first, so a refused code changes nothing at all.
    pub fn play_code(&mut self, code: &str) -> Result<Effect, PlayError> {
        let mv = self.checked_move(code)?;
        self.interrupt_finish();
        Ok(self.play_from(mv, MoveSource::Manual))
    }

    fn checked_move(&self, code: &str) -> Result<oxysol_core::Move, PlayError> {
        let session = self.session.as_ref().ok_or(PlayError::NoGame)?;
        if session.game().is_won() {
            return Err(PlayError::Won);
        }
        let mv = read_move(session.variant(), code).map_err(|source| PlayError::Unreadable {
            code: code.to_owned(),
            source,
        })?;
        session
            .game()
            .fork()
            .apply(mv)
            .map_err(|source| PlayError::Illegal {
                code: code.to_owned(),
                source,
            })?;
        Ok(mv)
    }
}
