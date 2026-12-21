//! The [`GameRules`] trait and the domain [`Facts`] each concrete variant states about itself.

use crate::solver::SolverRecipe;

use super::{FoundationOrder, Game, GameFamily, GameOptions, OptionDef, StockKind};

/// Whether a variant uses pyramid or peak positions (`PileRef::Pyramid`), and what notation calls
/// them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PyramidKind {
    None,
    Pyramid,
    Peak,
}

/// Domain facts of one concrete variant. Every field is stated explicitly with no inherited
/// defaults so a forgotten fact does not compile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Facts {
    /// Additional accepted slugs for dev-bridge game names.
    pub aliases: &'static [&'static str],
    /// Total cards dealt in a fresh game.
    pub deck_size: u16,
    /// How the stock behaves when triggered.
    pub stock: StockKind,
    /// Cards turned per stock action (`0` when `stock` is `StockKind::None`, `1` or `3` for
    /// draw-to-waste, or the row size for deal-rows).
    pub draw_count: u8,
    /// Whether cells hold dealt reserve cards that leave and accept no incoming cards.
    pub has_reserve: bool,
    /// Whether the game gathers and redeals its piles with [`crate::Move::Redeal`].
    pub has_redeal: bool,
    /// Whether cards may be played out of the waste pile.
    pub waste_moves: bool,
    /// Whether tableau moves can carry multi-card runs or groups.
    pub runs: bool,
    /// Whether moves remove pairs summing to thirteen (`Move::Remove`) instead of transferring
    /// piles.
    pub pair_removal: bool,
    /// How foundations collect cards, if any.
    pub foundation: FoundationOrder,
    /// Whether the table uses pyramid or peak positions, and how notation names them.
    pub pyramid: PyramidKind,
}

/// Complete domain description of one concrete variant, with no default methods.
pub trait GameRules {
    /// Family that owns this variant.
    fn family(&self) -> GameFamily;

    /// Stable snake_case identifier used by saves, counters, exports and localization key suffixes.
    fn key(&self) -> &'static str;

    /// Static domain facts of this variant.
    fn facts(&self) -> Facts;

    /// Per-game rule options that apply to this variant.
    fn options(&self) -> &'static [OptionDef];

    /// Deals a fresh game from `seed` under `options`.
    fn deal(&self, seed: u64, options: GameOptions) -> Box<dyn Game>;

    /// Search recipe for this variant, or `None` when the solver has no model for it.
    fn solver(&self) -> Option<SolverRecipe>;
}
