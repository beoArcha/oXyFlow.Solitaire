//! The contract between the engine and the TUI: the [`Game`] trait, the playable [`Variant`]s,
//! [`GameRules`], and [`deal`].

use crate::moves::{Move, MoveError};
use crate::pile::{PileRef, PileSnapshot};

mod catalog;
mod hint_knowledge;
mod names;
mod options;
mod rules;
mod variant_spec;

pub use catalog::Catalog;
pub use hint_knowledge::HintKnowledge;
pub use names::{
    BelleLucieRules, CanfieldRules, DrawCount, FreeCellRules, GameFamily, GolfRules, PyramidRules,
    ScorpionRules, SuitCount, TriPeaksRules, Variant, YukonRules,
};
pub use options::{FreeCellCells, GameOptions, OptionDef, OptionId, OptionValues, StockPasses};
pub use rules::{Facts, GameRules, PyramidKind};
pub use variant_spec::{
    DOUBLE_DECK_SIZE, FoundationOrder, SINGLE_DECK_SIZE, StockKind, VariantSpec,
};

/// The state of a game's stock, read-only. A recycle turns the waste back into the stock and
/// completes one pass. The first traversal is pass 1 and is in progress until its recycle, so the
/// pass in progress is `recycles + 1`. Pyramid's "3 passes" (Relaxed) are the first traversal plus
/// 2 recycles, so its `recycles_left` is 2 right after the deal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StockStatus {
    /// Recycles made so far: 0 right after the deal, +1 for each waste turned back into the stock.
    /// A rejected recycle does not count. Spider never recycles, so it is always 0.
    pub recycles: u32,
    /// Recycles still allowed. `None` when the stock is unlimited (Klondike). `Some(0)` when no
    /// recycle can happen at all (Spider) or the last allowed one has been made (Pyramid).
    pub recycles_left: Option<u32>,
    /// Spider only: the row deals still in the stock, one per 10 cards. `None` for other games.
    pub deals_left: Option<u32>,
}

/// Availability of the optional single buried-card rescue (merci) in a redeal game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MerciState {
    /// Allowed only after the last redeal has been made.
    Locked,
    /// Ready to use once.
    Available,
    /// Already used in this deal.
    Used,
}

/// Redeal counters of a game that gathers and redeals its piles instead of drawing from a stock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RedealStatus {
    /// Redeals completed so far: 0 right after the deal.
    pub redeals_done: u32,
    /// Redeals still allowed.
    pub redeals_left: u32,
    /// Merci availability, or `None` when the option is off.
    pub merci: Option<MerciState>,
}

/// One running game. The trait has no supertraits: the single-threaded TUI needs neither `Send`
/// nor `Debug`, and a bound can be added later without touching the games.
pub trait Game {
    /// Validates, executes and performs automatic effects. On `Err` the state is unchanged.
    fn apply(&mut self, mv: Move) -> Result<(), MoveError>;

    /// Exactly the moves that [`Game::apply`] accepts.
    fn legal_moves(&self) -> Vec<Move>;

    /// The moves this game is willing to suggest under `knowledge`, best first and without
    /// duplicates. Each game ranks them by its own rules, and a move the rules refuse on
    /// purpose is left out; not every move of [`Game::legal_moves`] is a candidate.
    fn hint_candidates(&self, knowledge: HintKnowledge) -> Vec<Move>;

    /// The best hint under `knowledge`: the first of [`Game::hint_candidates`].
    fn hint(&self, knowledge: HintKnowledge) -> Option<Move> {
        self.hint_candidates(knowledge).into_iter().next()
    }

    /// An independent copy of this game, so a caller can apply a move and look at the result
    /// without touching the game it copied.
    fn fork(&self) -> Box<dyn Game>;

    /// Whether the game is won.
    fn is_won(&self) -> bool;

    /// Read-only view of every pile, cards bottom to top.
    fn piles(&self) -> Vec<PileSnapshot>;

    /// The stock counters, or `None` for a game without a stock ([`Variant::has_stock`]).
    fn stock_status(&self) -> Option<StockStatus>;

    /// The redeal counters, or `None` for a game without redeals ([`Variant::has_redeal`]).
    fn redeal_status(&self) -> Option<RedealStatus> {
        None
    }

    /// The moves that finish the game when the rest of it is a certain win, otherwise `None`.
    /// Applied one after another through [`Game::apply`] they are all legal and the last one makes
    /// [`Game::is_won`] true. Pure and deterministic: a fixed greedy rule per game, never a search
    /// beyond a small documented bound, and every sequence is verified on a clone before it is
    /// returned. `None` also for a game that is already won.
    fn forced_finish(&self) -> Option<Vec<Move>>;

    /// Whether the card at `pile` is covered by a card still on the table, so that it may not leave
    /// yet. Read-only. Only Pyramid and TriPeaks have covered cards; every other game, and every
    /// pile that is not a peak/pyramid position or is empty, answers `false`.
    fn is_covered(&self, _pile: PileRef) -> bool {
        false
    }
}

/// Deals `variant` from `seed` with the default options. The same pair always gives the same deal.
pub fn deal(variant: Variant, seed: u64) -> Box<dyn Game> {
    deal_with(variant, seed, GameOptions::DEFAULT)
}

/// Deals `variant` from `seed` under `options`. Each game reads only its own fields.
pub fn deal_with(variant: Variant, seed: u64, options: GameOptions) -> Box<dyn Game> {
    variant.rules().deal(seed, options)
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod variant_spec_tests;
