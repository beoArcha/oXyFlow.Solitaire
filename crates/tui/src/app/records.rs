//! What the main menu and the win dialog read from the saved game and the stored wins: the summary
//! that the Resume row names, and the personal bests of a won game.

use std::time::Duration;

use oxysol_core::Variant;

use super::persist::{millis, move_count};
use super::{App, Modal};
use crate::storage::GameId;
use crate::view::SavedSummary;
use crate::widgets::overlay::PersonalBest;

/// The game that was won, as the personal bests compare it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WonGame {
    pub id: GameId,
    pub variant: Variant,
    pub undo_allowed: bool,
    pub elapsed_ms: u64,
    pub moves: u32,
}

/// Compares a won game with `best`, the shortest time and fewest moves of its earlier wins as
/// [`Storage::best_win`](crate::storage::Storage::best_win) answers them. A first win has
/// nothing to beat and a tie beats nothing, so neither is a personal best.
pub fn personal_best(best: (Option<u64>, Option<u32>), game: WonGame) -> PersonalBest {
    PersonalBest {
        time: best.0.is_some_and(|earlier| game.elapsed_ms < earlier),
        moves: best.1.is_some_and(|earlier| game.moves < earlier),
    }
}

impl App {
    /// The saved game as the Resume row names it; `None` without a save.
    pub(super) fn saved_summary(&self) -> Option<SavedSummary> {
        self.saved.as_ref().map(|saved| SavedSummary {
            variant: saved.record.variant,
            elapsed: Duration::from_millis(saved.elapsed_ms),
            moves: saved.record.cursor,
        })
    }

    /// Fills the personal bests into a win dialog. Other dialogs pass through.
    pub(super) fn with_personal_best(&self, modal: Modal) -> Modal {
        let Modal::Win(mut dialog) = modal else {
            return modal;
        };
        dialog.best = self.personal_best();
        Modal::Win(dialog)
    }

    /// The personal bests of the running game. Without a game, or when the best win cannot be
    /// read, there are none; the read failure is logged here.
    fn personal_best(&self) -> PersonalBest {
        let (Some(id), Some(session)) =
            (self.screens.board.game_id(), self.screens.board.session())
        else {
            return PersonalBest::default();
        };
        let game = WonGame {
            id,
            variant: session.variant(),
            undo_allowed: self.screens.board.undo_allowed(),
            elapsed_ms: millis(self.screens.board.elapsed(self.now)),
            moves: move_count(session.moves_made()),
        };
        let best =
            self.services
                .storage
                .borrow()
                .best_win(game.variant, game.undo_allowed, game.id);
        match best {
            Ok(best) => personal_best(best, game),
            Err(error) => {
                tracing::warn!(
                    error = &error as &dyn std::error::Error,
                    "the personal bests could not be read"
                );
                PersonalBest::default()
            }
        }
    }
}
