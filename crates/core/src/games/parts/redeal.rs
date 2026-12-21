//! Gather-and-redeal counter with deterministic, undo-safe shuffling derived solely from the deal
//! seed and the redeal number.

use crate::card::Card;
use crate::game::{MerciState, RedealStatus};
use crate::moves::MoveError;
use crate::rng::{MIX_GAMMA, SplitMix64, mix64};

/// Tracks remaining redeals for a deal and shuffles gathered cards deterministically per redeal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RedealPool {
    seed: u64,
    max_redeals: u32,
    done: u32,
}

impl RedealPool {
    /// Creates a pool for `seed` permitting up to `max_redeals` redeals.
    pub(crate) fn new(seed: u64, max_redeals: u32) -> Self {
        Self {
            seed,
            max_redeals,
            done: 0,
        }
    }

    /// Redeals completed so far.
    #[cfg(test)]
    pub(crate) fn done(&self) -> u32 {
        self.done
    }

    /// Redeals remaining.
    pub(crate) fn left(&self) -> u32 {
        self.max_redeals.saturating_sub(self.done)
    }

    /// Whether another redeal is permitted.
    pub(crate) fn can_redeal(&self) -> bool {
        self.left() > 0
    }

    /// Deterministic shuffle seed for redeal number `redeal_number` (starting at 1).
    pub(crate) const fn redeal_seed(seed: u64, redeal_number: u32) -> u64 {
        mix64(seed ^ (redeal_number as u64).wrapping_mul(MIX_GAMMA))
    }

    /// Consumes one redeal and shuffles `cards` with the seed of that redeal number.
    pub(crate) fn shuffle_next(&mut self, cards: &mut [Card]) -> Result<(), MoveError> {
        if !self.can_redeal() {
            return Err(MoveError::NoRedealsLeft);
        }
        self.done = self.done.saturating_add(1);
        let seed = Self::redeal_seed(self.seed, self.done);
        SplitMix64::new(seed).shuffle(cards);
        Ok(())
    }

    /// Read-only status counters including the optional merci state.
    pub(crate) fn status(&self, merci: Option<MerciState>) -> RedealStatus {
        RedealStatus {
            redeals_done: self.done,
            redeals_left: self.left(),
            merci,
        }
    }
}
