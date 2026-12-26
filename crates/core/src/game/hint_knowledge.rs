//! What a hint may know: a setting of the session that every game reads.

/// What a hint may know about the cards the player cannot see.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HintKnowledge {
    /// Every card, face-down cards and the stock order included.
    Full,
    /// Only what the player can see: the look ahead never goes past a move that turns a card
    /// over or draws from the stock. `stock_memory` is how many stock cards already seen the
    /// player remembers; the solver sampling reads it through the session's stock memory.
    Player { stock_memory: u8 },
    /// Only what the player can see, as with `Player`, and the game's own ranked rules with their
    /// look ahead: it never goes past a move that turns a card over or draws from the stock, and
    /// the solver and its sampling are never asked.
    Rules,
}

impl HintKnowledge {
    /// The most stock cards a hint may remember: the full Klondike stock; a shorter stock
    /// caps what is remembered.
    pub const MAX_STOCK_MEMORY: u8 = 24;
    /// The fewest stock cards a hint may remember.
    pub const MIN_STOCK_MEMORY: u8 = 1;
    /// Stock cards a hint with player knowledge remembers by default.
    pub const DEFAULT_STOCK_MEMORY: u8 = 3;
    /// The knowledge of a hint in play: the player's, remembering three stock cards.
    pub const DEFAULT: HintKnowledge = HintKnowledge::Player {
        stock_memory: Self::DEFAULT_STOCK_MEMORY,
    };
}

impl Default for HintKnowledge {
    fn default() -> Self {
        Self::DEFAULT
    }
}
