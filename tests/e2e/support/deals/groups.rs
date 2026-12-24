//! Positions of the Yukon and the Scorpion family, whose groups move in any order.

use oxysol_core::{MoveError, ScorpionRules, Variant, YukonRules};

use super::Deal;

/// Yukon moves an unordered stack of five onto the other colour and refuses the same suit and the
/// same colour.
pub(crate) const YUKON_BURIED_CARD: Deal = Deal {
    accepts: &["T2-T7x5"],
    refuses: &[
        ("T1-T6", MoveError::TargetRejects),
        ("T3-T6", MoveError::TargetRejects),
    ],
    ..Deal::new(
        "YUKON_BURIED_CARD",
        Variant::Yukon(YukonRules::Classic),
        0,
        "",
    )
};

/// The first column of Yukon is empty: only a king goes there.
pub(crate) const YUKON_EMPTY_COLUMN: Deal = Deal {
    accepts: &["T6-T1x2"],
    refuses: &[("T7-T1", MoveError::TargetRejects)],
    ..Deal::new(
        "YUKON_EMPTY_COLUMN",
        Variant::Yukon(YukonRules::Classic),
        3,
        "T1-F1",
    )
};

/// Russian Solitaire takes the same suit and refuses the other colour.
pub(crate) const RUSSIAN_SUITS: Deal = Deal {
    accepts: &["T1-T6"],
    refuses: &[("T2-T7x5", MoveError::TargetRejects)],
    ..Deal::new("RUSSIAN_SUITS", Variant::Yukon(YukonRules::Russian), 0, "")
};

/// Alaska takes the same suit one rank down and one rank up and refuses another suit.
pub(crate) const ALASKA_SUITS: Deal = Deal {
    accepts: &["T1-T6", "T2-T3x5"],
    refuses: &[("T2-T7x5", MoveError::TargetRejects)],
    ..Deal::new("ALASKA_SUITS", Variant::Yukon(YukonRules::Alaska), 0, "")
};

/// Moosehide takes the other colour and the other suit of the same colour, and refuses the same
/// suit.
pub(crate) const MOOSEHIDE_SUITS: Deal = Deal {
    accepts: &["T2-T7x5", "T3-T6"],
    refuses: &[("T1-T6", MoveError::TargetRejects)],
    ..Deal::new(
        "MOOSEHIDE_SUITS",
        Variant::Yukon(YukonRules::Moosehide),
        0,
        "",
    )
};

/// The first stock card of Australian Patience goes from the waste onto a column that ends with
/// the next card of its suit, and not onto the same rank of another suit.
pub(crate) const AUSTRALIAN_WASTE: Deal = Deal {
    accepts: &["W-T7"],
    refuses: &[("W-T1", MoveError::TargetRejects)],
    ..Deal::new(
        "AUSTRALIAN_WASTE",
        Variant::Yukon(YukonRules::Australian),
        1,
        "S",
    )
};

/// The first stock card of Australian Patience is an ace.
pub(crate) const AUSTRALIAN_ACE: Deal = Deal {
    accepts: &["W-F1"],
    ..Deal::new(
        "AUSTRALIAN_ACE",
        Variant::Yukon(YukonRules::Australian),
        109,
        "S",
    )
};

/// Australian Patience turns its 24 stock cards once; there is no second pass.
pub(crate) const AUSTRALIAN_STOCK_OUT: Deal = Deal {
    refuses: &[("S", MoveError::StockEmpty)],
    ..Deal::new(
        "AUSTRALIAN_STOCK_OUT",
        Variant::Yukon(YukonRules::Australian),
        1,
        "S S S S S S S S S S S S S S S S S S S S S S S S",
    )
};

/// Scorpion moves a card together with everything above it.
pub(crate) const SCORPION_BURIED_CARD: Deal = Deal {
    accepts: &["T4-T7x4"],
    ..Deal::new(
        "SCORPION_BURIED_CARD",
        Variant::Scorpion(ScorpionRules::Classic),
        0,
        "",
    )
};

/// The seventh column of Scorpion is empty: only a king goes there.
pub(crate) const SCORPION_EMPTY_COLUMN: Deal = Deal {
    accepts: &["T2-T7x2"],
    refuses: &[
        ("T6-T7", MoveError::TargetRejects),
        ("T1-T7x3", MoveError::TargetRejects),
    ],
    ..Deal::new(
        "SCORPION_EMPTY_COLUMN",
        Variant::Scorpion(ScorpionRules::Classic),
        7,
        "T7-T1x7",
    )
};

/// The seventh column of Wasp is empty and takes what no king leads: a card and a group.
pub(crate) const WASP_EMPTY_COLUMN: Deal = Deal {
    accepts: &["T1-T7x3", "T6-T7"],
    ..Deal::new(
        "WASP_EMPTY_COLUMN",
        Variant::Scorpion(ScorpionRules::Wasp),
        7,
        "T7-T1x7",
    )
};

/// Three Blind Mice plays a reserve card onto a column and has no stock.
pub(crate) const BLIND_MICE_RESERVE: Deal = Deal {
    accepts: &["R1-T6"],
    refuses: &[("S", MoveError::Unsupported)],
    ..Deal::new(
        "BLIND_MICE_RESERVE",
        Variant::Scorpion(ScorpionRules::ThreeBlindMice),
        2,
        "",
    )
};

/// The second reserve card of Three Blind Mice goes onto a column as well.
pub(crate) const BLIND_MICE_SECOND_RESERVE: Deal = Deal {
    accepts: &["R2-T2"],
    ..Deal::new(
        "BLIND_MICE_SECOND_RESERVE",
        Variant::Scorpion(ScorpionRules::ThreeBlindMice),
        3,
        "",
    )
};

/// The fifth column of Three Blind Mice is empty: only a king goes there.
pub(crate) const BLIND_MICE_EMPTY_COLUMN: Deal = Deal {
    accepts: &["T9-T5"],
    refuses: &[("T10-T5", MoveError::TargetRejects)],
    ..Deal::new(
        "BLIND_MICE_EMPTY_COLUMN",
        Variant::Scorpion(ScorpionRules::ThreeBlindMice),
        0,
        "T5-T7x5",
    )
};

/// Every deal of this file.
pub(crate) const ALL: &[&Deal] = &[
    &YUKON_BURIED_CARD,
    &YUKON_EMPTY_COLUMN,
    &RUSSIAN_SUITS,
    &ALASKA_SUITS,
    &MOOSEHIDE_SUITS,
    &AUSTRALIAN_WASTE,
    &AUSTRALIAN_ACE,
    &AUSTRALIAN_STOCK_OUT,
    &SCORPION_BURIED_CARD,
    &SCORPION_EMPTY_COLUMN,
    &WASP_EMPTY_COLUMN,
    &BLIND_MICE_RESERVE,
    &BLIND_MICE_SECOND_RESERVE,
    &BLIND_MICE_EMPTY_COLUMN,
];
