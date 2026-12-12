//! The contract between the engine and the TUI: the [`Game`] trait, the playable [`Variant`]s and
//! [`deal`], the only place that knows every game.

use crate::games::freecell::FreeCell;
use crate::games::golf::Golf;
use crate::games::klondike::Klondike;
use crate::games::pyramid::Pyramid;
use crate::games::scorpion::Scorpion;
use crate::games::spider::Spider;
use crate::games::tripeaks::TriPeaks;
use crate::games::yukon::Yukon;
use crate::moves::{Move, MoveError};
use crate::pile::{PileRef, PileSnapshot};
use serde::{Deserialize, Serialize};

mod variant_spec;
pub use variant_spec::{
    DOUBLE_DECK_SIZE, FoundationOrder, GameFamily, SINGLE_DECK_SIZE, StockKind, VariantSpec,
};

/// Cards turned over from the stock at once in Klondike.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DrawCount {
    One,
    Three,
}

/// Number of suits in a Spider deal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SuitCount {
    One,
    Two,
    Four,
}

/// Pyramid rule set (R-11): `Relaxed` allows 3 passes through the stock and is won when the pyramid
/// is empty; `Classic` allows 1 pass and is won when all 52 cards are removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PyramidRules {
    Relaxed,
    Classic,
}

/// Rule set of the Yukon family (P4-10a). Every rule set shares the Yukon group moves; it chooses
/// only how columns are built and how the cards are dealt (`games::yukon::setup`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum YukonRules {
    /// Classic Yukon: columns build down in alternating colours; 21 face-down, 31 face-up cards.
    Classic,
    /// Russian Solitaire: the classic deal; columns build downward in the same suit.
    Russian,
    /// Alaska: the classic deal; columns build up or down by one rank in the same suit.
    Alaska,
    /// Moosehide: the classic deal; columns build down by one rank in any suit but the card's own.
    Moosehide,
    /// Australian Patience: seven columns of four face-up cards, a stock turned once to a waste;
    /// columns build downward in the same suit.
    Australian,
}

/// Rule set of the FreeCell family (P7-10, P7-11): `Classic` builds columns down in alternating
/// colors, `BakersGame` in the same suit, `EightOff` and `SeahavenTowers` in the same suit with
/// kings only on empty columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FreeCellRules {
    Classic,
    BakersGame,
    EightOff,
    SeahavenTowers,
}

/// Number of free cells in FreeCell and Baker's Game (P7-10, T-53, T-70).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FreeCellCells {
    One,
    Two,
    Three,
    #[default]
    Four,
}

impl FreeCellCells {
    /// Every supported cell count, from fewest to most.
    pub const ALL: [FreeCellCells; 4] = [
        FreeCellCells::One,
        FreeCellCells::Two,
        FreeCellCells::Three,
        FreeCellCells::Four,
    ];

    /// Number of free cells in this configuration.
    pub const fn count(self) -> usize {
        match self {
            Self::One => 1,
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
        }
    }

    /// Reads a cell count in `1..=4`.
    pub const fn from_count(count: usize) -> Option<Self> {
        match count {
            1 => Some(Self::One),
            2 => Some(Self::Two),
            3 => Some(Self::Three),
            4 => Some(Self::Four),
            _ => None,
        }
    }
}

/// Rule set of the Scorpion family (P7-05, P7-57): the same moves; the deal and the empty-column rule
/// differ (`games::scorpion::setup`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScorpionRules {
    /// Scorpion: an empty column accepts only a king, or a group with a king at the bottom.
    Classic,
    /// Wasp: an empty column accepts any face-up card or group.
    Wasp,
    /// Three Blind Mice: ten columns, two reserve cards instead of a stock; the empty-column rule of
    /// Scorpion.
    ThreeBlindMice,
}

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

/// Passes through the stock allowed in Klondike (first traversal plus recycles).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StockPasses {
    #[default]
    Unlimited,
    Three,
    One,
}

/// Per-game rule options (`Default` keeps every rule as today). Each game reads only the fields
/// that belong to it; missing JSON/TOML fields fall back to their defaults.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct GameOptions {
    /// Klondike: passes through the stock (`Unlimited`, `Three`, `One`).
    pub klondike_passes: StockPasses,
    /// Klondike: whether any card (or run) may go onto an empty column instead of a king only.
    pub klondike_any_empty: bool,
    /// Spider: whether a row may be dealt from the stock while a column is empty.
    pub spider_deal_empty: bool,
    /// Golf: whether a king and an ace are adjacent (wrap-around).
    pub golf_wrap: bool,
    /// Golf: whether a king on top of the waste ends the chain (nothing may be played onto a king).
    pub golf_king_stops: bool,
    /// TriPeaks: whether a king and an ace are not adjacent (`true`); the default has them adjacent.
    pub tripeaks_no_wrap: bool,
    /// FreeCell family: how many free cells are on the table (`One`..=`Four`, default `Four`).
    pub freecell_cells: FreeCellCells,
}

impl GameOptions {
    /// The default rules (every option as today).
    pub const DEFAULT: Self = Self {
        klondike_passes: StockPasses::Unlimited,
        klondike_any_empty: false,
        spider_deal_empty: false,
        golf_wrap: false,
        golf_king_stops: false,
        tripeaks_no_wrap: false,
        freecell_cells: FreeCellCells::Four,
    };

    /// Keeps only the options that apply to `variant`; resets every other field to its default.
    pub const fn for_variant(self, variant: Variant) -> Self {
        match variant {
            Variant::Klondike(DrawCount::One | DrawCount::Three) => Self {
                klondike_passes: self.klondike_passes,
                klondike_any_empty: self.klondike_any_empty,
                ..Self::DEFAULT
            },
            Variant::Spider(SuitCount::One | SuitCount::Two | SuitCount::Four) => Self {
                spider_deal_empty: self.spider_deal_empty,
                ..Self::DEFAULT
            },
            Variant::FreeCell(FreeCellRules::Classic | FreeCellRules::BakersGame) => Self {
                freecell_cells: self.freecell_cells,
                ..Self::DEFAULT
            },
            Variant::FreeCell(FreeCellRules::EightOff | FreeCellRules::SeahavenTowers) => {
                Self::DEFAULT
            }
            Variant::Golf => Self {
                golf_wrap: self.golf_wrap,
                golf_king_stops: self.golf_king_stops,
                ..Self::DEFAULT
            },
            Variant::TriPeaks => Self {
                tripeaks_no_wrap: self.tripeaks_no_wrap,
                ..Self::DEFAULT
            },
            Variant::Pyramid(PyramidRules::Relaxed | PyramidRules::Classic)
            | Variant::Yukon(
                YukonRules::Classic
                | YukonRules::Russian
                | YukonRules::Alaska
                | YukonRules::Moosehide
                | YukonRules::Australian,
            )
            | Variant::Scorpion(
                ScorpionRules::Classic | ScorpionRules::Wasp | ScorpionRules::ThreeBlindMice,
            ) => Self::DEFAULT,
        }
    }

    /// Whether every field equals the default rules.
    pub fn is_default(self) -> bool {
        self == Self::DEFAULT
    }

    /// Whether every option that applies to `variant` equals the default rules.
    pub fn is_default_for(self, variant: Variant) -> bool {
        self.for_variant(variant).is_default()
    }
}

/// A playable game with its options. Serialized with stable snake_case names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Variant {
    Klondike(DrawCount),
    Spider(SuitCount),
    FreeCell(FreeCellRules),
    Pyramid(PyramidRules),
    Yukon(YukonRules),
    Scorpion(ScorpionRules),
    Golf,
    TriPeaks,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum VariantWire {
    Klondike(DrawCount),
    Spider(SuitCount),
    FreeCell(FreeCellRules),
    Pyramid(PyramidRules),
    Yukon(YukonRules),
    Scorpion(ScorpionRules),
    Golf,
    TriPeaks,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum LegacyVariant {
    FreeCell,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum VariantInput {
    Current(VariantWire),
    Legacy(LegacyVariant),
}

impl<'de> Deserialize<'de> for Variant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match VariantInput::deserialize(deserializer)? {
            VariantInput::Current(wire) => Ok(match wire {
                VariantWire::Klondike(draw) => Self::Klondike(draw),
                VariantWire::Spider(suits) => Self::Spider(suits),
                VariantWire::FreeCell(rules) => Self::FreeCell(rules),
                VariantWire::Pyramid(rules) => Self::Pyramid(rules),
                VariantWire::Yukon(rules) => Self::Yukon(rules),
                VariantWire::Scorpion(rules) => Self::Scorpion(rules),
                VariantWire::Golf => Self::Golf,
                VariantWire::TriPeaks => Self::TriPeaks,
            }),
            VariantInput::Legacy(LegacyVariant::FreeCell) => {
                Ok(Self::FreeCell(FreeCellRules::Classic))
            }
        }
    }
}

impl Variant {
    /// Every concrete variant the menu can offer.
    pub const ALL: [Variant; 21] = [
        Variant::Klondike(DrawCount::One),
        Variant::Klondike(DrawCount::Three),
        Variant::Spider(SuitCount::One),
        Variant::Spider(SuitCount::Two),
        Variant::Spider(SuitCount::Four),
        Variant::FreeCell(FreeCellRules::Classic),
        Variant::FreeCell(FreeCellRules::BakersGame),
        Variant::FreeCell(FreeCellRules::EightOff),
        Variant::FreeCell(FreeCellRules::SeahavenTowers),
        Variant::Pyramid(PyramidRules::Relaxed),
        Variant::Pyramid(PyramidRules::Classic),
        Variant::Yukon(YukonRules::Classic),
        Variant::Yukon(YukonRules::Russian),
        Variant::Yukon(YukonRules::Alaska),
        Variant::Yukon(YukonRules::Moosehide),
        Variant::Yukon(YukonRules::Australian),
        Variant::Scorpion(ScorpionRules::Classic),
        Variant::Scorpion(ScorpionRules::Wasp),
        Variant::Scorpion(ScorpionRules::ThreeBlindMice),
        Variant::Golf,
        Variant::TriPeaks,
    ];
}

/// One running game. The trait has no supertraits: the single-threaded TUI needs neither `Send`
/// nor `Debug`, and a bound can be added later without touching the games.
pub trait Game {
    /// Validates, executes and performs automatic effects. On `Err` the state is unchanged.
    fn apply(&mut self, mv: Move) -> Result<(), MoveError>;

    /// Exactly the moves that [`Game::apply`] accepts.
    fn legal_moves(&self) -> Vec<Move>;

    /// The moves this game is willing to suggest, best first and without duplicates (T-85). Each
    /// game ranks them by its own rules, and a move the rules refuse on purpose is left out; not
    /// every move of [`Game::legal_moves`] is a candidate.
    fn hint_candidates(&self) -> Vec<Move>;

    /// The best hint: the first of [`Game::hint_candidates`].
    fn hint(&self) -> Option<Move> {
        self.hint_candidates().into_iter().next()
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
    match variant {
        Variant::Klondike(draw) => Box::new(Klondike::deal_with(draw, seed, options)),
        Variant::Spider(suits) => Box::new(Spider::deal_with(suits, seed, options)),
        Variant::FreeCell(rules) => Box::new(FreeCell::deal_with(rules, seed, options)),
        Variant::Pyramid(rules) => Box::new(Pyramid::deal(rules, seed)),
        Variant::Yukon(rules) => Box::new(Yukon::deal(rules, seed)),
        Variant::Scorpion(rules) => Box::new(Scorpion::deal(rules, seed)),
        Variant::Golf => Box::new(Golf::deal_with(seed, options)),
        Variant::TriPeaks => Box::new(TriPeaks::deal_with(seed, options)),
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod variant_spec_tests;
