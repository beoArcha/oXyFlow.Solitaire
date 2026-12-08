//! Static domain descriptor for every concrete [`Variant`] and its [`GameFamily`] (decision T-72).

use super::{
    DrawCount, FreeCellRules, PyramidRules, ScorpionRules, SuitCount, Variant, YukonRules,
};

/// Standard single-deck card count.
pub const SINGLE_DECK_SIZE: u16 = 52;

/// Double-deck card count used by Spider.
pub const DOUBLE_DECK_SIZE: u16 = 104;

/// Top-level grouping of related solitaire games.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameFamily {
    Klondike,
    Spider,
    FreeCell,
    Pyramid,
    Yukon,
    Scorpion,
    Golf,
    TriPeaks,
}

impl GameFamily {
    /// Every family in menu order.
    pub const ALL: [GameFamily; 8] = [
        GameFamily::Klondike,
        GameFamily::Spider,
        GameFamily::FreeCell,
        GameFamily::Pyramid,
        GameFamily::Yukon,
        GameFamily::Scorpion,
        GameFamily::Golf,
        GameFamily::TriPeaks,
    ];
}

/// How a variant's stock behaves when triggered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StockKind {
    /// The variant deals no stock pile.
    None,
    /// Triggering the stock turns cards onto a waste pile (and may recycle the waste).
    DrawToWaste,
    /// Triggering the stock deals cards directly onto tableau columns.
    DealRows,
}

impl StockKind {
    /// Whether the variant has a stock pile at all.
    pub const fn is_present(self) -> bool {
        matches!(self, Self::DrawToWaste | Self::DealRows)
    }
}

/// How a variant's foundations collect cards, if it has any.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FoundationOrder {
    /// The variant has no foundation piles (Golf, TriPeaks).
    None,
    /// Foundations build upward from ace to king.
    AceUp,
    /// Foundations collect complete king-to-ace runs.
    KingDown,
    /// A single discard foundation collects pairs summing to thirteen and lone kings.
    PairsToThirteen,
}

/// Static domain facts for one concrete [`Variant`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VariantSpec {
    pub family: GameFamily,
    /// Stable snake_case identifier, never derived from `Debug` or display text.
    pub name: &'static str,
    /// Additional accepted slugs for CLI and dev-bridge input.
    pub aliases: &'static [&'static str],
    /// Total cards dealt in a fresh game.
    pub deck_size: u16,
    pub stock: StockKind,
    /// Whether cells hold dealt reserve cards that leave and accept no incoming cards.
    pub has_reserve: bool,
    /// Whether cards may be played out of the waste pile.
    pub waste_moves: bool,
    /// Whether tableau moves can carry multi-card runs or groups.
    pub runs: bool,
    /// Whether moves remove pairs summing to thirteen (`Move::Remove`) instead of transferring piles.
    pub pair_removal: bool,
    pub foundation: FoundationOrder,
}

const KLONDIKE_BASE: VariantSpec = VariantSpec {
    family: GameFamily::Klondike,
    name: "",
    aliases: &[],
    deck_size: SINGLE_DECK_SIZE,
    stock: StockKind::DrawToWaste,
    has_reserve: false,
    waste_moves: true,
    runs: true,
    pair_removal: false,
    foundation: FoundationOrder::AceUp,
};

const SPIDER_BASE: VariantSpec = VariantSpec {
    family: GameFamily::Spider,
    name: "",
    aliases: &[],
    deck_size: DOUBLE_DECK_SIZE,
    stock: StockKind::DealRows,
    has_reserve: false,
    waste_moves: false,
    runs: true,
    pair_removal: false,
    foundation: FoundationOrder::KingDown,
};

const FREECELL_BASE: VariantSpec = VariantSpec {
    family: GameFamily::FreeCell,
    name: "",
    aliases: &[],
    deck_size: SINGLE_DECK_SIZE,
    stock: StockKind::None,
    has_reserve: false,
    waste_moves: false,
    runs: true,
    pair_removal: false,
    foundation: FoundationOrder::AceUp,
};

const PYRAMID_BASE: VariantSpec = VariantSpec {
    family: GameFamily::Pyramid,
    name: "",
    aliases: &[],
    deck_size: SINGLE_DECK_SIZE,
    stock: StockKind::DrawToWaste,
    has_reserve: false,
    waste_moves: true,
    runs: false,
    pair_removal: true,
    foundation: FoundationOrder::PairsToThirteen,
};

const YUKON_BASE: VariantSpec = VariantSpec {
    family: GameFamily::Yukon,
    name: "",
    aliases: &[],
    deck_size: SINGLE_DECK_SIZE,
    stock: StockKind::None,
    has_reserve: false,
    waste_moves: false,
    runs: true,
    pair_removal: false,
    foundation: FoundationOrder::AceUp,
};

const SCORPION_BASE: VariantSpec = VariantSpec {
    family: GameFamily::Scorpion,
    name: "",
    aliases: &[],
    deck_size: SINGLE_DECK_SIZE,
    stock: StockKind::DealRows,
    has_reserve: false,
    waste_moves: false,
    runs: true,
    pair_removal: false,
    foundation: FoundationOrder::KingDown,
};

impl Variant {
    /// Static domain descriptor of this concrete variant.
    pub const fn spec(self) -> VariantSpec {
        match self {
            Variant::Klondike(DrawCount::One) => VariantSpec {
                name: "klondike_one",
                aliases: &["klondike", "klondike_1"],
                ..KLONDIKE_BASE
            },
            Variant::Klondike(DrawCount::Three) => VariantSpec {
                name: "klondike_three",
                aliases: &["klondike_3"],
                ..KLONDIKE_BASE
            },
            Variant::Spider(SuitCount::One) => VariantSpec {
                name: "spider_one",
                aliases: &["spider", "spider_1"],
                ..SPIDER_BASE
            },
            Variant::Spider(SuitCount::Two) => VariantSpec {
                name: "spider_two",
                aliases: &["spider_2"],
                ..SPIDER_BASE
            },
            Variant::Spider(SuitCount::Four) => VariantSpec {
                name: "spider_four",
                aliases: &["spider_4"],
                ..SPIDER_BASE
            },
            Variant::FreeCell(FreeCellRules::Classic) => VariantSpec {
                name: "free_cell",
                aliases: &["freecell", "freecell_classic"],
                ..FREECELL_BASE
            },
            Variant::FreeCell(FreeCellRules::BakersGame) => VariantSpec {
                name: "bakers_game",
                aliases: &["freecell_bakers_game"],
                ..FREECELL_BASE
            },
            Variant::FreeCell(FreeCellRules::EightOff) => VariantSpec {
                name: "eight_off",
                aliases: &["freecell_eight_off"],
                ..FREECELL_BASE
            },
            Variant::FreeCell(FreeCellRules::SeahavenTowers) => VariantSpec {
                name: "seahaven_towers",
                aliases: &["seahaven", "freecell_seahaven_towers"],
                ..FREECELL_BASE
            },
            Variant::Pyramid(PyramidRules::Relaxed) => VariantSpec {
                name: "pyramid_relaxed",
                aliases: &["pyramid"],
                ..PYRAMID_BASE
            },
            Variant::Pyramid(PyramidRules::Classic) => VariantSpec {
                name: "pyramid_classic",
                aliases: &[],
                ..PYRAMID_BASE
            },
            Variant::Yukon(YukonRules::Classic) => VariantSpec {
                name: "yukon_classic",
                aliases: &["yukon"],
                ..YUKON_BASE
            },
            Variant::Yukon(YukonRules::Russian) => VariantSpec {
                name: "yukon_russian",
                aliases: &["russian"],
                ..YUKON_BASE
            },
            Variant::Yukon(YukonRules::Alaska) => VariantSpec {
                name: "yukon_alaska",
                aliases: &["alaska"],
                ..YUKON_BASE
            },
            Variant::Yukon(YukonRules::Moosehide) => VariantSpec {
                name: "yukon_moosehide",
                aliases: &["moosehide"],
                ..YUKON_BASE
            },
            Variant::Yukon(YukonRules::Australian) => VariantSpec {
                name: "yukon_australian",
                aliases: &["australian"],
                stock: StockKind::DrawToWaste,
                waste_moves: true,
                ..YUKON_BASE
            },
            Variant::Scorpion(ScorpionRules::Classic) => VariantSpec {
                name: "scorpion_classic",
                aliases: &["scorpion"],
                ..SCORPION_BASE
            },
            Variant::Scorpion(ScorpionRules::Wasp) => VariantSpec {
                name: "scorpion_wasp",
                aliases: &["wasp"],
                ..SCORPION_BASE
            },
            Variant::Scorpion(ScorpionRules::ThreeBlindMice) => VariantSpec {
                name: "scorpion_three_blind_mice",
                aliases: &["three_blind_mice"],
                stock: StockKind::None,
                has_reserve: true,
                ..SCORPION_BASE
            },
            Variant::Golf => VariantSpec {
                family: GameFamily::Golf,
                name: "golf",
                aliases: &[],
                deck_size: SINGLE_DECK_SIZE,
                stock: StockKind::DrawToWaste,
                has_reserve: false,
                waste_moves: false,
                runs: false,
                pair_removal: false,
                foundation: FoundationOrder::None,
            },
            Variant::TriPeaks => VariantSpec {
                family: GameFamily::TriPeaks,
                name: "tri_peaks",
                aliases: &["tripeaks"],
                deck_size: SINGLE_DECK_SIZE,
                stock: StockKind::DrawToWaste,
                has_reserve: false,
                waste_moves: false,
                runs: false,
                pair_removal: false,
                foundation: FoundationOrder::None,
            },
        }
    }

    /// Game family that owns this variant.
    pub const fn family(self) -> GameFamily {
        self.spec().family
    }

    /// Whether the variant deals part of the deck to a stock.
    pub const fn has_stock(self) -> bool {
        self.spec().stock.is_present()
    }

    /// Whether the cells of the variant are a reserve rather than free cells.
    pub const fn has_reserve(self) -> bool {
        self.spec().has_reserve
    }

    /// Looks up a variant by its stable name or any of its aliases (ASCII case-insensitive,
    /// surrounding whitespace ignored).
    pub fn from_slug(slug: &str) -> Option<Self> {
        let trimmed = slug.trim();
        Self::ALL.into_iter().find(|variant| {
            let spec = variant.spec();
            spec.name.eq_ignore_ascii_case(trimmed)
                || spec
                    .aliases
                    .iter()
                    .any(|alias| alias.eq_ignore_ascii_case(trimmed))
        })
    }
}
