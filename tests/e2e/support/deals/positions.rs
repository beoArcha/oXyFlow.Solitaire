//! Positions that show one rule: what they take, what they refuse and why.

use oxysol_core::{
    DrawCount, FreeCellCells, FreeCellRules, GameOptions, MoveError, PyramidRules, ScorpionRules,
    SuitCount, Variant, YukonRules,
};

use super::{Deal, Ending};

/// The first column is empty: a king goes there and no other card does.
pub(crate) const KLONDIKE_EMPTY_COLUMN: Deal = Deal {
    accepts: &["T2-T1"],
    refuses: &[("T7-T1", MoveError::TargetRejects)],
    ..Deal::new(
        "KLONDIKE_EMPTY_COLUMN",
        Variant::Klondike(DrawCount::One),
        10,
        "T1-F1",
    )
};

/// With the option on, a card that is no king goes onto the empty first column.
pub(crate) const KLONDIKE_ANY_ON_EMPTY: Deal = Deal {
    options: GameOptions {
        klondike_any_empty: true,
        ..GameOptions::DEFAULT
    },
    accepts: &["T3-T1"],
    other_rules: Some((GameOptions::DEFAULT, MoveError::TargetRejects)),
    ..Deal::new(
        "KLONDIKE_ANY_ON_EMPTY",
        Variant::Klondike(DrawCount::One),
        1,
        "T1-T7",
    )
};

/// The fifth column is empty and the stock is whole: only the option lets the row be dealt.
pub(crate) const SPIDER_ONE_DEAL_ON_EMPTY: Deal = Deal {
    options: GameOptions {
        spider_deal_empty: true,
        ..GameOptions::DEFAULT
    },
    accepts: &["S"],
    other_rules: Some((GameOptions::DEFAULT, MoveError::EmptyColumnBlocksDeal)),
    ..Deal::new(
        "SPIDER_ONE_DEAL_ON_EMPTY",
        Variant::Spider(SuitCount::One),
        0,
        "T5-T10 T5-T9 T5-T3 T5-T4 T5-T6",
    )
};

/// The fifth column is empty and the stock is whole: only the option lets the row be dealt.
pub(crate) const SPIDER_TWO_DEAL_ON_EMPTY: Deal = Deal {
    options: GameOptions {
        spider_deal_empty: true,
        ..GameOptions::DEFAULT
    },
    accepts: &["S"],
    other_rules: Some((GameOptions::DEFAULT, MoveError::EmptyColumnBlocksDeal)),
    ..Deal::new(
        "SPIDER_TWO_DEAL_ON_EMPTY",
        Variant::Spider(SuitCount::Two),
        0,
        "T5-T10 T5-T9 T5-T3 T5-T4 T5-T6",
    )
};

/// The fifth column is empty and the stock is whole: only the option lets the row be dealt.
pub(crate) const SPIDER_FOUR_DEAL_ON_EMPTY: Deal = Deal {
    options: GameOptions {
        spider_deal_empty: true,
        ..GameOptions::DEFAULT
    },
    accepts: &["S"],
    other_rules: Some((GameOptions::DEFAULT, MoveError::EmptyColumnBlocksDeal)),
    ..Deal::new(
        "SPIDER_FOUR_DEAL_ON_EMPTY",
        Variant::Spider(SuitCount::Four),
        0,
        "T5-T10 T5-T9 T5-T3 T5-T4 T5-T6",
    )
};

/// The fourth column ends with an ordered run of three cards; one cell lets two of them move.
pub(crate) const FREECELL_RUN_OF_THREE: Deal = Deal {
    options: GameOptions {
        freecell_cells: FreeCellCells::One,
        ..GameOptions::DEFAULT
    },
    refuses: &[("T4-T8x3", MoveError::NotEnoughSpace)],
    ..Deal::new(
        "FREECELL_RUN_OF_THREE",
        Variant::FreeCell(FreeCellRules::Classic),
        166,
        "",
    )
};

/// Two cells, one of them taken: a run of three is one card too long.
pub(crate) const FREECELL_TWO_CELLS_LIMIT: Deal = Deal {
    options: GameOptions {
        freecell_cells: FreeCellCells::Two,
        ..GameOptions::DEFAULT
    },
    refuses: &[("T1-T3x3", MoveError::NotEnoughSpace)],
    ..Deal::new(
        "FREECELL_TWO_CELLS_LIMIT",
        Variant::FreeCell(FreeCellRules::Classic),
        112,
        "T3-C1",
    )
};

/// Three cells, all taken: a run of two is one card too long.
pub(crate) const FREECELL_THREE_CELLS_LIMIT: Deal = Deal {
    options: GameOptions {
        freecell_cells: FreeCellCells::Three,
        ..GameOptions::DEFAULT
    },
    refuses: &[("T4-T6x2", MoveError::NotEnoughSpace)],
    ..Deal::new(
        "FREECELL_THREE_CELLS_LIMIT",
        Variant::FreeCell(FreeCellRules::Classic),
        1,
        "T5-C1 T5-C2 T4-C3",
    )
};

/// Four cells, all taken: a run of two is one card too long.
pub(crate) const FREECELL_FOUR_CELLS_LIMIT: Deal = Deal {
    refuses: &[("T2-T5x2", MoveError::NotEnoughSpace)],
    ..Deal::new(
        "FREECELL_FOUR_CELLS_LIMIT",
        Variant::FreeCell(FreeCellRules::Classic),
        0,
        "T5-C1 T5-C2 T5-C3 T5-C4",
    )
};

/// Baker's Game builds in the same suit only; another colour is refused.
pub(crate) const BAKERS_SUITS: Deal = Deal {
    accepts: &["T4-T8"],
    refuses: &[
        ("T3-T5", MoveError::TargetRejects),
        ("T2-T4", MoveError::TargetRejects),
    ],
    ..Deal::new(
        "BAKERS_SUITS",
        Variant::FreeCell(FreeCellRules::BakersGame),
        2,
        "",
    )
};

/// The seventh column of Baker's Game is empty and takes a card that is no king.
pub(crate) const BAKERS_EMPTY_COLUMN: Deal = Deal {
    accepts: &["T1-T7"],
    ..Deal::new(
        "BAKERS_EMPTY_COLUMN",
        Variant::FreeCell(FreeCellRules::BakersGame),
        16,
        "T7-C1 T7-C2 T7-C3 T7-T1x2 T7-C4",
    )
};

/// The fifth column of Eight Off is empty: only a king goes there.
pub(crate) const EIGHT_OFF_EMPTY_COLUMN: Deal = Deal {
    accepts: &["T4-T5"],
    refuses: &[("T8-T5", MoveError::TargetRejects)],
    ..Deal::new(
        "EIGHT_OFF_EMPTY_COLUMN",
        Variant::FreeCell(FreeCellRules::EightOff),
        6,
        "T5-T2x2 T5-F1 T5-C5 T5-C6 T5-C7",
    )
};

/// Eight Off with every cell taken and an empty column, which takes kings only and so carries no
/// run: two cards are too many.
pub(crate) const EIGHT_OFF_RUN_LIMIT: Deal = Deal {
    refuses: &[("T5-T1x2", MoveError::NotEnoughSpace)],
    ..Deal::new(
        "EIGHT_OFF_RUN_LIMIT",
        Variant::FreeCell(FreeCellRules::EightOff),
        1,
        "T8-C5 T8-C6 T8-C7 T8-C8 T8-F1 T8-T5",
    )
};

/// The eighth column of Seahaven Towers is empty: only a king goes there.
pub(crate) const SEAHAVEN_EMPTY_COLUMN: Deal = Deal {
    accepts: &["T1-T8"],
    refuses: &[("T10-T8", MoveError::TargetRejects)],
    ..Deal::new(
        "SEAHAVEN_EMPTY_COLUMN",
        Variant::FreeCell(FreeCellRules::SeahavenTowers),
        69,
        "T8-T4x2 T8-C1 T8-F1 T8-F2",
    )
};

/// A free king, a free pair, two free cards that do not add up to 13, and a covered card.
pub(crate) const PYRAMID_RELAXED_START: Deal = Deal {
    accepts: &["P7.3-", "P7.2-P7.6"],
    refuses: &[
        ("P7.6-P7.7", MoveError::NotAPair),
        ("P6.1-P7.1", MoveError::Blocked),
    ],
    ..Deal::new(
        "PYRAMID_RELAXED_START",
        Variant::Pyramid(PyramidRules::Relaxed),
        6,
        "",
    )
};

/// A free king, a free pair, two free cards that do not add up to 13, and a covered card.
pub(crate) const PYRAMID_CLASSIC_START: Deal = Deal {
    accepts: &["P7.3-", "P7.2-P7.6"],
    refuses: &[
        ("P7.6-P7.7", MoveError::NotAPair),
        ("P6.1-P7.1", MoveError::Blocked),
    ],
    ..Deal::new(
        "PYRAMID_CLASSIC_START",
        Variant::Pyramid(PyramidRules::Classic),
        6,
        "",
    )
};

/// The deal of `PYRAMID_RELAXED_WIN` (relaxed, seed 65) six moves before its end, where the engine
/// knows the way to the win.
pub(crate) const PYRAMID_CERTAIN_WIN: Deal = Deal {
    ending: Ending::CertainWin,
    ..Deal::new(
        "PYRAMID_CERTAIN_WIN",
        Variant::Pyramid(PyramidRules::Relaxed),
        65,
        "P7.3-P7.7 S-P7.6 P6.6-P7.5 S S-P7.2 P6.2-P7.4 P6.4- P6.3-P7.1 P5.2-P6.1 S S-P6.5 S- \
           P5.3-P5.4 S S-P5.1 P4.1-P4.2 S S S-P3.1 S",
    )
};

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

/// The first stock card of Australian Patience goes from the waste onto a column.
pub(crate) const AUSTRALIAN_WASTE: Deal = Deal {
    accepts: &["W-T7"],
    ..Deal::new(
        "AUSTRALIAN_WASTE",
        Variant::Yukon(YukonRules::Australian),
        1,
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
    refuses: &[("T6-T7", MoveError::TargetRejects)],
    ..Deal::new(
        "SCORPION_EMPTY_COLUMN",
        Variant::Scorpion(ScorpionRules::Classic),
        7,
        "T7-T1x7",
    )
};

/// The seventh column of Wasp is empty and takes a group that no king leads.
pub(crate) const WASP_EMPTY_COLUMN: Deal = Deal {
    accepts: &["T1-T7x3"],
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

/// Only the wrap option lets an ace and a king meet on the waste.
pub(crate) const GOLF_WRAP: Deal = Deal {
    options: GameOptions {
        golf_wrap: true,
        ..GameOptions::DEFAULT
    },
    accepts: &["T4-W"],
    other_rules: Some((GameOptions::DEFAULT, MoveError::TargetRejects)),
    ..Deal::new("GOLF_WRAP", Variant::Golf, 1, "")
};

/// A queen goes onto the king of the waste, unless a king stops the chain.
pub(crate) const GOLF_QUEEN_ON_KING: Deal = Deal {
    accepts: &["T2-W"],
    other_rules: Some((
        GameOptions {
            golf_king_stops: true,
            ..GameOptions::DEFAULT
        },
        MoveError::TargetRejects,
    )),
    ..Deal::new("GOLF_QUEEN_ON_KING", Variant::Golf, 36, "")
};

/// The stock of Golf is used up and no column card fits.
pub(crate) const GOLF_NO_MOVES: Deal = Deal {
    ending: Ending::NoMoves,
    ..Deal::new(
        "GOLF_NO_MOVES",
        Variant::Golf,
        299,
        "S S S S S S S S S S S S S S S S",
    )
};

/// An ace and a king meet on the waste, unless the option forbids the wrap.
pub(crate) const TRIPEAKS_WRAP: Deal = Deal {
    accepts: &["P4.2-W"],
    other_rules: Some((
        GameOptions {
            tripeaks_no_wrap: true,
            ..GameOptions::DEFAULT
        },
        MoveError::TargetRejects,
    )),
    ..Deal::new("TRIPEAKS_WRAP", Variant::TriPeaks, 14, "")
};

/// A whole column of Canfield moves; the reserve fills its place.
pub(crate) const CANFIELD_WHOLE_COLUMN: Deal = Deal {
    accepts: &["T1-T2"],
    ..Deal::new("CANFIELD_WHOLE_COLUMN", Variant::Canfield, 0, "")
};

/// Only the option lets a part of a column move.
pub(crate) const CANFIELD_PARTIAL_MOVE: Deal = Deal {
    options: GameOptions {
        canfield_partial_move: true,
        ..GameOptions::DEFAULT
    },
    accepts: &["T3-T4"],
    other_rules: Some((GameOptions::DEFAULT, MoveError::InvalidSequence)),
    ..Deal::new("CANFIELD_PARTIAL_MOVE", Variant::Canfield, 3, "T2-T3")
};

/// The reserve of Canfield is used up, so an empty column takes the waste card.
pub(crate) const CANFIELD_RESERVE_OUT: Deal = Deal {
    accepts: &["W-T2"],
    ..Deal::new(
        "CANFIELD_RESERVE_OUT",
        Variant::Canfield,
        40,
        "T3-F2 T3-F2 R1-F1 T4-F1 R1-F3 T1-T4 R1-T3 S S S S S W-F4 S W-F2 W-F1 S S S S S S \
           W-T4 W-T4 T3-T4x2 R1-F4 W-F3 W-T2 S S S S W-T2 W-F1 T3-F1 R1-F2 R1-T2 T1-T3 T2-T1x4",
    )
};

/// The last fan is empty and stays empty; a card still goes onto its own suit.
pub(crate) const BELLE_LUCIE_EMPTY_FAN: Deal = Deal {
    accepts: &["T4-T1"],
    refuses: &[("T1-T18", MoveError::TargetRejects)],
    ..Deal::new("BELLE_LUCIE_EMPTY_FAN", Variant::BelleLucie, 2, "T18-T14")
};

/// One redeal is left, so a buried card stays where it is.
pub(crate) const BELLE_LUCIE_BEFORE_MERCI: Deal = Deal {
    options: GameOptions {
        belle_lucie_merci: true,
        ..GameOptions::DEFAULT
    },
    accepts: &["D"],
    refuses: &[("T1.1-T2", MoveError::MerciUnavailable)],
    ..Deal::new("BELLE_LUCIE_BEFORE_MERCI", Variant::BelleLucie, 0, "D")
};

/// No redeal is left, and only the option lets one buried card out.
pub(crate) const BELLE_LUCIE_MERCI: Deal = Deal {
    options: GameOptions {
        belle_lucie_merci: true,
        ..GameOptions::DEFAULT
    },
    accepts: &["T1.1-T2"],
    refuses: &[("D", MoveError::NoRedealsLeft)],
    other_rules: Some((GameOptions::DEFAULT, MoveError::Unsupported)),
    ..Deal::new("BELLE_LUCIE_MERCI", Variant::BelleLucie, 0, "D D")
};

/// The merci is used, and there is no second one.
pub(crate) const BELLE_LUCIE_AFTER_MERCI: Deal = Deal {
    options: GameOptions {
        belle_lucie_merci: true,
        ..GameOptions::DEFAULT
    },
    refuses: &[("T1.1-T2", MoveError::MerciUnavailable)],
    ..Deal::new(
        "BELLE_LUCIE_AFTER_MERCI",
        Variant::BelleLucie,
        0,
        "D D T1.1-T2",
    )
};

/// Every cell is taken and no card can move.
pub(crate) const FREECELL_NO_MOVES: Deal = Deal {
    ending: Ending::NoMoves,
    ..Deal::new(
        "FREECELL_NO_MOVES",
        Variant::FreeCell(FreeCellRules::Classic),
        136,
        "T6-C1 T4-C2 T6-C3 T4-C4",
    )
};

/// One legal move is left and the game is provably lost.
pub(crate) const FREECELL_NO_WIN: Deal = Deal {
    accepts: &["T4-T3"],
    ending: Ending::NoWin,
    ..Deal::new(
        "FREECELL_NO_WIN",
        Variant::FreeCell(FreeCellRules::Classic),
        170,
        "T4-C1 T3-C4 T4-C3 T7-C2 T7-T4",
    )
};

/// Every deal of this file.
pub(crate) const ALL: &[&Deal] = &[
    &KLONDIKE_EMPTY_COLUMN,
    &KLONDIKE_ANY_ON_EMPTY,
    &SPIDER_ONE_DEAL_ON_EMPTY,
    &SPIDER_TWO_DEAL_ON_EMPTY,
    &SPIDER_FOUR_DEAL_ON_EMPTY,
    &FREECELL_RUN_OF_THREE,
    &FREECELL_TWO_CELLS_LIMIT,
    &FREECELL_THREE_CELLS_LIMIT,
    &FREECELL_FOUR_CELLS_LIMIT,
    &BAKERS_SUITS,
    &BAKERS_EMPTY_COLUMN,
    &EIGHT_OFF_EMPTY_COLUMN,
    &EIGHT_OFF_RUN_LIMIT,
    &SEAHAVEN_EMPTY_COLUMN,
    &PYRAMID_RELAXED_START,
    &PYRAMID_CLASSIC_START,
    &PYRAMID_CERTAIN_WIN,
    &YUKON_BURIED_CARD,
    &YUKON_EMPTY_COLUMN,
    &RUSSIAN_SUITS,
    &ALASKA_SUITS,
    &MOOSEHIDE_SUITS,
    &AUSTRALIAN_WASTE,
    &AUSTRALIAN_STOCK_OUT,
    &SCORPION_BURIED_CARD,
    &SCORPION_EMPTY_COLUMN,
    &WASP_EMPTY_COLUMN,
    &BLIND_MICE_RESERVE,
    &BLIND_MICE_EMPTY_COLUMN,
    &GOLF_WRAP,
    &GOLF_QUEEN_ON_KING,
    &GOLF_NO_MOVES,
    &TRIPEAKS_WRAP,
    &CANFIELD_WHOLE_COLUMN,
    &CANFIELD_PARTIAL_MOVE,
    &CANFIELD_RESERVE_OUT,
    &BELLE_LUCIE_EMPTY_FAN,
    &BELLE_LUCIE_BEFORE_MERCI,
    &BELLE_LUCIE_MERCI,
    &BELLE_LUCIE_AFTER_MERCI,
    &FREECELL_NO_MOVES,
    &FREECELL_NO_WIN,
];
