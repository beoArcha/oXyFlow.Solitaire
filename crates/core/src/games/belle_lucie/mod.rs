//! La Belle Lucie: all 52 cards face up in 17 fans of three and one fan of one, four ace-up
//! foundations, single-card same-suit descending builds on fans, empty fans stay empty, two
//! deterministic redeals, and an optional once-per-game merci draw after the last redeal.

mod family;
mod moves;
mod rules;
#[cfg(test)]
mod tests;

use crate::card::Rank;
use crate::deck;
use crate::game::{
    Game, GameOptions, HintKnowledge, MerciState, RedealStatus, SINGLE_DECK_SIZE, StockStatus,
};
use crate::games::parts::{BaseFoundations, Fans, RedealPool};
use crate::games::progress::{self, HintProfile};
use crate::moves::{Move, MoveError};
use crate::pile::PileSnapshot;

pub(super) const FOUNDATIONS: usize = 4;
pub(super) const FANS: usize = 18;
pub(super) const CARDS_PER_FAN: usize = 3;
pub(super) const MAX_REDEALS: u32 = 2;

/// A La Belle Lucie game composed from shared base-rank foundations (at Ace), fans and a
/// deterministic redeal pool.
#[derive(Debug, Clone)]
pub(crate) struct BelleLucie {
    foundations: BaseFoundations<FOUNDATIONS>,
    fans: Fans<FANS>,
    redeals: RedealPool,
    merci_enabled: bool,
    merci_used: bool,
}

impl BelleLucie {
    /// Deals a shuffled deck from `seed` under `options`: 17 fans of three cards and one fan of
    /// one card, all face up, with two redeals.
    pub(crate) fn deal_with(seed: u64, options: GameOptions) -> Self {
        let mut cards = deck::standard();
        deck::shuffle_with_seed(&mut cards, seed);
        Self {
            foundations: BaseFoundations::new(Rank::Ace),
            fans: Fans::deal_chunked(cards, CARDS_PER_FAN),
            redeals: RedealPool::new(seed, MAX_REDEALS),
            merci_enabled: options.belle_lucie_merci,
            merci_used: false,
        }
    }

    #[cfg(test)]
    fn from_parts(
        foundations: BaseFoundations<FOUNDATIONS>,
        fans: Fans<FANS>,
        redeals: RedealPool,
        merci_enabled: bool,
        merci_used: bool,
    ) -> Self {
        Self {
            foundations,
            fans,
            redeals,
            merci_enabled,
            merci_used,
        }
    }

    /// Current state of the merci option, or `None` when the option is switched off.
    pub(super) fn merci_state(&self) -> Option<MerciState> {
        if !self.merci_enabled {
            return None;
        }
        if self.merci_used {
            Some(MerciState::Used)
        } else if self.redeals.can_redeal() {
            Some(MerciState::Locked)
        } else {
            Some(MerciState::Available)
        }
    }
}

/// Hint profile used by La Belle Lucie: all cards are visible, so rule ranking suffices.
const HINT_PROFILE: HintProfile = HintProfile::Rules;

impl Game for BelleLucie {
    fn apply(&mut self, mv: Move) -> Result<(), MoveError> {
        if self.is_won() {
            return Err(MoveError::Unsupported);
        }
        self.execute(mv)
    }

    fn legal_moves(&self) -> Vec<Move> {
        if self.is_won() {
            return Vec::new();
        }
        self.enumerate_moves()
    }

    fn hint_candidates(&self, knowledge: HintKnowledge) -> Vec<Move> {
        if self.is_won() {
            return Vec::new();
        }
        progress::candidates(self, HINT_PROFILE, knowledge, || self.suggestions())
    }

    fn fork(&self) -> Box<dyn Game> {
        Box::new(self.clone())
    }

    fn is_won(&self) -> bool {
        self.foundations.total_cards() == usize::from(SINGLE_DECK_SIZE)
    }

    fn piles(&self) -> Vec<PileSnapshot> {
        self.foundations
            .snapshots()
            .chain(self.fans.snapshots())
            .collect()
    }

    fn stock_status(&self) -> Option<StockStatus> {
        None
    }

    fn redeal_status(&self) -> Option<RedealStatus> {
        Some(self.redeals.status(self.merci_state()))
    }

    fn forced_finish(&self) -> Option<Vec<Move>> {
        self.finishing_moves()
    }
}
