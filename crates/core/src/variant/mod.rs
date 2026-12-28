//! The words every part of the engine shares about the games: the variants with their rule sets and
//! options, what each rule set fixes, the deck sizes and the stock counters. What a variant answers
//! about itself through its rules is in `game`.

mod names;
mod options;
mod parameters;

pub use names::{
    BelleLucieRules, CanfieldRules, DrawCount, FreeCellRules, GameFamily, GolfRules,
    MonteCarloRules, NestorRules, PyramidRules, ScorpionRules, SuitCount, TriPeaksRules, Variant,
    YukonRules,
};
pub use options::{FreeCellCells, GameOptions, StockPasses};

/// Standard single-deck card count.
pub const SINGLE_DECK_SIZE: u16 = 52;

/// Double-deck card count used by Spider.
pub const DOUBLE_DECK_SIZE: u16 = 104;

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
