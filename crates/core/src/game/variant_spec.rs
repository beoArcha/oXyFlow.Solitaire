//! Domain descriptor for a concrete [`Variant`], built from [`Variant::rules`].

use super::{GameFamily, Variant};

/// How a variant's stock behaves when triggered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StockKind {
    /// The variant deals no stock pile.
    None,
    /// Triggering the stock turns cards onto a waste pile (and may recycle the waste).
    DrawToWaste,
    /// Triggering the stock deals cards directly onto tableau columns.
    DealRows,
    /// Triggering the stock closes gaps in reading order and fills open grid slots from the stock.
    RefillGrid,
}

impl StockKind {
    /// Whether the variant has a stock pile at all.
    pub const fn is_present(self) -> bool {
        matches!(self, Self::DrawToWaste | Self::DealRows | Self::RefillGrid)
    }
}

/// How a variant's foundations collect cards, if it has any.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FoundationOrder {
    /// The variant has no foundation piles (Golf, TriPeaks).
    None,
    /// Foundations build upward from ace to king.
    AceUp,
    /// Foundations build upward from a deal-specific base rank, wrapping from king to ace.
    BaseUp,
    /// Foundations collect complete king-to-ace runs.
    KingDown,
    /// A single discard foundation collects pairs summing to thirteen and lone kings.
    PairsToThirteen,
    /// A single discard foundation collects removed pairs of the same rank.
    SameRankPairs,
}

/// Domain facts for one concrete [`Variant`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VariantSpec {
    pub family: GameFamily,
    /// Stable snake_case identifier, never derived from `Debug` or display text.
    pub name: &'static str,
    /// Additional accepted slugs for dev-bridge game names.
    pub aliases: &'static [&'static str],
    /// Total cards dealt in a fresh game.
    pub deck_size: u16,
    pub stock: StockKind,
    /// Whether cells hold dealt reserve cards that leave and accept no incoming cards.
    pub has_reserve: bool,
    /// Whether the game gathers and redeals its piles with [`crate::Move::Redeal`].
    pub has_redeal: bool,
    /// Whether cards may be played out of the waste pile.
    pub waste_moves: bool,
    /// Whether tableau moves can carry multi-card runs or groups.
    pub runs: bool,
    /// Whether moves remove pairs summing to thirteen (`Move::Remove`) instead of transferring piles.
    pub pair_removal: bool,
    pub foundation: FoundationOrder,
}

impl Variant {
    /// Domain descriptor of this concrete variant, read from [`Variant::rules`].
    pub fn spec(self) -> VariantSpec {
        let rules = self.rules();
        let facts = rules.facts();
        VariantSpec {
            family: rules.family(),
            name: rules.key(),
            aliases: facts.aliases,
            deck_size: facts.deck_size,
            stock: facts.stock,
            has_reserve: facts.has_reserve,
            has_redeal: facts.has_redeal,
            waste_moves: facts.waste_moves,
            runs: facts.runs,
            pair_removal: facts.pair_removal,
            foundation: facts.foundation,
        }
    }

    /// Whether the variant deals part of the deck to a stock.
    pub fn has_stock(self) -> bool {
        self.rules().facts().stock.is_present()
    }

    /// Whether the cells of the variant are a reserve rather than free cells.
    pub fn has_reserve(self) -> bool {
        self.rules().facts().has_reserve
    }

    /// Whether the variant gathers and redeals its piles.
    pub fn has_redeal(self) -> bool {
        self.rules().facts().has_redeal
    }

    /// Looks up a variant by its stable name or any of its aliases (ASCII case-insensitive,
    /// surrounding whitespace ignored).
    pub fn from_slug(slug: &str) -> Option<Self> {
        let trimmed = slug.trim();
        Self::ALL.into_iter().find(|variant| {
            let rules = variant.rules();
            rules.key().eq_ignore_ascii_case(trimmed)
                || rules
                    .facts()
                    .aliases
                    .iter()
                    .any(|alias| alias.eq_ignore_ascii_case(trimmed))
        })
    }
}
