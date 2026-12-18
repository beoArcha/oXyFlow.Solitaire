//! The serializable record of a session and why a record cannot be restored.

use crate::game::{GameOptions, Variant};
use crate::moves::{Move, MoveError};
use serde::{Deserialize, Serialize};
use thiserror::Error;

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
