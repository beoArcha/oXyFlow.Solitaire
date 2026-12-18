//! The serializable record of a session and why a record cannot be restored.

use super::Dealer;
use super::position::position_key;
use super::stock_memory::StockMemory;
use crate::game::{Game, GameOptions, Variant};
use crate::moves::{Move, MoveError};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub(super) struct Replayed {
    pub(super) game: Box<dyn Game>,
    pub(super) positions: Vec<u64>,
    pub(super) stock_memories: Vec<StockMemory>,
}

pub(super) fn replay(
    dealer: Dealer,
    variant: Variant,
    seed: u64,
    options: GameOptions,
    moves: &[Move],
    stock_limit: Option<usize>,
) -> Result<Replayed, RestoreError> {
    let mut game = dealer(variant, seed, options);
    let mut positions = Vec::new();
    let mut stock_memories = Vec::new();
    let mut prev_piles = stock_limit.map(|_| game.piles());
    let mut memory = stock_limit
        .map(|limit| StockMemory::initial(limit, prev_piles.as_deref().unwrap_or_default()));
    if let Some(piles) = prev_piles.as_deref() {
        positions.push(position_key(piles));
    }
    if let Some(mem) = memory.as_ref() {
        stock_memories.push(mem.clone());
    }
    for (index, &mv) in moves.iter().enumerate() {
        game.apply(mv)
            .map_err(|source| RestoreError::MoveRejected { index, source })?;
        if let (Some(prev), Some(mem)) = (prev_piles.as_deref(), memory.as_mut()) {
            let next_piles = game.piles();
            positions.push(position_key(&next_piles));
            mem.observe(prev, &next_piles);
            stock_memories.push(mem.clone());
            prev_piles = Some(next_piles);
        }
    }
    Ok(Replayed {
        game,
        positions,
        stock_memories,
    })
}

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
