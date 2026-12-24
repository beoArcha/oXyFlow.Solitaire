//! Whole games that end with a win: the journeys play the line and make its last move by hand.

use oxysol_core::{
    DrawCount, FreeCellRules, PyramidRules, ScorpionRules, SuitCount, Variant, YukonRules,
};

use super::{Deal, Ending};

/// Klondike, Draw 1, won.
pub(crate) const KLONDIKE_WIN: Deal = Deal {
    ending: Ending::Won,
    ..Deal::new(
        "KLONDIKE_WIN",
        Variant::Klondike(DrawCount::One),
        69,
        "T5-T2 T2-T6x2 T5-T2 T5-F1 T7-T5 T7-T6 S S S S S S S W-F2 S W-F1 S S S S S S S S W-F3 \
           S W-F4 T5-F4 S S S S S S S S S S W-F2 T5-F2 S S S W-F3 T7-F3 S S W-F4 S S S S W-F2 S \
           W-F2 S S W-F4 T4-F4 T6-T4x4 T6-T4 T4-F2 T6-T4 T6-F1 T6-F3 S S S W-F4 S W-F1 S W-F2 \
           W-F2 T2-F2 W-T1 W-T1 T7-T1 T7-F3 T7-T5 T4-T7x6 T4-F2 T4-F1 T7-F3 T7-F4 T3-T4 T5-F3 \
           T5-F4 T3-T5 T7-F3 T7-F4 T1-F4 T1-F2 S W-F1 T3-F1 S S S S S W-F3 T7-F3 T7-F4 W-F3 \
           T7-F3 T4-F3 W-F4 T5-F4 S W-F1 T6-F1 T2-F1 W-F1 T1-F1 S W-F2 T1-F2 S W-F1",
    )
};

/// Spider with one suit, won with eight whole runs.
pub(crate) const SPIDER_WIN: Deal = Deal {
    ending: Ending::Won,
    ..Deal::new(
        "SPIDER_WIN",
        Variant::Spider(SuitCount::One),
        26,
        "T5-T10 T10-T1x2 T7-T10 T10-T2x2 T9-T4 T1-T3x2 T2-T5x2 T3-T1x2 T4-T6 T1-T3x2 T5-T2x2 \
           T3-T1x2 S T8-T1x2 T1-T2x3 T8-T2 T1-T7x3 T3-T7 T3-T1 T7-T1x3 T2-T8x3 T1-T7x3 T8-T6 \
           T7-T1x3 T8-T2x2 T1-T7x3 T6-T9 T7-T1x3 T2-T8x2 T1-T7x3 S T2-T8 T5-T8 T3-T1 T1-T3x2 \
           T3-T4x3 T6-T7 S T1-T3 T3-T8x2 T9-T1 T3-T2 T3-T10 T2-T3x2 T10-T2x2 T4-T5 T4-T1x4 \
           T6-T7 T1-T5x5 T5-T7x5 T7-T10x5 T3-T4x2 T10-T1x5 T1-T5x5 T5-T7x5 T7-T3x2 T7-T1x3 \
           T1-T5x3 T5-T10x3 S T1-T9 T1-T5x2 T5-T4x3 T5-T8x2 T5-T10 T9-T6x2 T9-T6 T8-T9x3 \
           T4-T8x4 T8-T3x7 T10-T3x5 T9-T2x5 T3-T9x3 T2-T3x2 T8-T2x2 T4-T1 T2-T8x2 T3-T2x2 T6-T4 \
           T9-T6 T2-T3x2 T8-T2x2 T6-T9 T2-T8x2 S T5-T3 T9-T3 T4-T3 T2-T3 T9-T6x4 T3-T9x8 \
           T4-T10x3 T8-T4 T6-T8x5 T7-T6 T4-T3x2 T6-T4x4 T3-T6x2 T8-T2x7 T2-T6x7 T9-T2x7 T2-T8x7 \
           T6-T2x7 T2-T3x11 T3-T2x9 T6-T2x3 T8-T2x7 T6-T3x2 T8-T2 T2-T8x2 T8-T1x5 T4-T8x5 T4-T1 \
           T8-T1x6 T10-T8x4 T8-T10x5 T2-T6 T2-T8 T3-T2x4 T2-T5x5 T1-T3x2 T1-T2 T4-T1 T4-T5 \
           T10-T5x6 T2-T10x2 T10-T1x3 T6-T2x2 T1-T6x5 T1-T7 T5-T7 T6-T1x6 T6-T7 T2-T7x2 T6-T5 \
           T9-T2x2 T10-T6 T6-T10 T10-T8x2 T4-T10 T5-T4x2 T9-T5 T9-T8 T2-T8x2 T1-T5x3 T7-T2x6 \
           T7-T2x2 T5-T2x5 T8-T7x4 T7-T2x6 T7-T2x5 T3-T2x2 T7-T8 T7-T8 T10-T8x2 T7-T1 T1-T7x4 \
           T4-T7x2 T7-T8x7",
    )
};

/// FreeCell with four cells, won.
pub(crate) const FREECELL_WIN: Deal = Deal {
    ending: Ending::Won,
    ..Deal::new(
        "FREECELL_WIN",
        Variant::FreeCell(FreeCellRules::Classic),
        116,
        "T1-F1 T2-F2 T4-F1 T6-F3 T4-C1 T4-C2 T4-C3 T4-F3 T4-T6 T4-F2 T8-C4 T8-F1 T1-F1 T5-T4 \
           T5-F3 C1-T4 T1-C1 T1-F1 T8-F1 C3-T4 T1-T4 T1-F3 T5-C3 T5-F4 C4-T4 T3-C4 T3-F3 C2-T5 \
           T2-C2 T2-F2 T7-F2 T2-F2 T1-F2 C4-F3 T7-F1 T2-T6 T2-F1 T2-F3 C2-F1 T3-C2 T3-F4 T3-F1 \
           T8-F1 T5-C4 T5-F1 T5-F3 T8-F3 T8-F1 T7-T1 T7-F3 T7-F3 T7-F4 C1-F4 T3-C1 T3-F4 T4-F4 \
           T4-F2 C1-F4 T4-F4 T6-F2 T4-F2 T6-F4 T4-F4 T6-F2 T1-F4 C2-F3 C4-F2 T6-F4 T6-F3 T6-F2 \
           T6-F4 C3-F2",
    )
};

/// Pyramid, Relaxed: the pyramid is empty and cards are left in the stock.
pub(crate) const PYRAMID_RELAXED_WIN: Deal = Deal {
    ending: Ending::Won,
    ..Deal::new(
        "PYRAMID_RELAXED_WIN",
        Variant::Pyramid(PyramidRules::Relaxed),
        65,
        "P7.3-P7.7 S-P7.6 P6.6-P7.5 S S-P7.2 P6.2-P7.4 P6.4- P6.3-P7.1 P5.2-P6.1 S S-P6.5 S- \
           P5.3-P5.4 S S-P5.1 P4.1-P4.2 S S S-P3.1 S S-P5.5 P4.3-P4.4 S-P3.3 S-P3.2 P2.1-P2.2 \
           S-P1.1",
    )
};

/// Pyramid, Classic: every card of the deck is removed.
pub(crate) const PYRAMID_CLASSIC_WIN: Deal = Deal {
    ending: Ending::Won,
    ..Deal::new(
        "PYRAMID_CLASSIC_WIN",
        Variant::Pyramid(PyramidRules::Classic),
        79,
        "P7.1-P7.5 P7.2-P7.4 P6.4-P7.3 P6.2-P7.6 P6.5- S S- S-W S S-P6.3 P5.3- S-P6.1 S-W \
           S-P5.4 S-P5.1 S S S-P5.2 S S S-P4.1 S-W S S-P7.7 P6.6- S S-P4.2 P3.1-P5.5 S-P4.3 \
           W-P4.4 P3.2-P3.3 P2.1-P2.2 S-W S-W S-W W-P1.1",
    )
};

/// Yukon, won.
pub(crate) const YUKON_WIN: Deal = Deal {
    ending: Ending::Won,
    ..Deal::new(
        "YUKON_WIN",
        Variant::Yukon(YukonRules::Classic),
        23,
        "T4-T5x5 T4-F1 T4-F1 T3-T4x2 T2-T3x2 T3-T4x4 T4-T3x7 T2-T4x2 T5-T2 T5-F1 T3-F1 T3-F2 \
           T7-T1x3 T6-T7x5 T6-F3 T5-T6x8 T5-T2 T6-T2x9 T5-T1 T1-T7x2 T2-T4 T2-T5x5 T7-T4x5 \
           T3-T4x2 T4-T3x6 T7-T4x3 T4-T7x6 T5-T4x3 T7-T5x7 T7-F4 T3-F4 T6-T3 T5-T7x10 T1-F4 \
           T1-T5x2 T7-T1x11 T7-T5 T7-T1 T2-T5x6 T2-F3 T6-T2 T4-F3 T3-T4x10 T3-F2 T1-F2 T1-F3 \
           T1-F4 T1-F1 T7-T3 T7-F2 T4-F4 T5-F3 T4-F1 T5-F2 T1-F4 T5-F3 T5-F1 T4-F4 T5-F4 \
           T4-T3x2 T4-F2 T1-F2 T4-F3 T1-F3 T3-F2 T4-F1 T1-F1 T3-F3 T4-F4 T4-F1 T5-F2 T1-F4 \
           T3-F2 T4-F4 T5-F3 T1-F2 T3-F3 T5-F1 T1-F3 T4-F1 T5-F4 T1-F1 T6-F2 T2-F3 T4-F4 T5-F2",
    )
};

/// Scorpion, won with four whole runs.
pub(crate) const SCORPION_WIN: Deal = Deal {
    ending: Ending::Won,
    ..Deal::new(
        "SCORPION_WIN",
        Variant::Scorpion(ScorpionRules::Classic),
        14,
        "T4-T2x4 T5-T4x5 T2-T1x8 T1-T3 T7-T1x7 T4-T5x3 T3-T7x3 T1-T3x3 T6-T1x4 T3-T6x4 \
           T1-T3x6 T5-T1x5 T1-T3x11 S T3-T5x19 T2-T3x2 T2-T3 T5-T3 T2-T7 T5-T2x4 T5-T7x12 \
           T1-T5x3 T2-T1x2 T7-T2x15 T1-T7x7 T7-T5x4 T4-T7x3 T4-T7 T5-T7 T7-T1x3 T7-T3x4 T6-T7x2 \
           T2-T1x2 T5-T2x4 T2-T4x6 T7-T2 T5-T7 T6-T5x4 T2-T3x2 T2-T5x5 T1-T2x6 T1-T7 T3-T7x11 \
           T3-T5 T5-T3x9 T3-T5x4 T7-T5x5 T3-T7 T1-T3 T4-T3x7 T6-T7",
    )
};

/// Golf, won.
pub(crate) const GOLF_WIN: Deal = Deal {
    ending: Ending::Won,
    ..Deal::new(
        "GOLF_WIN",
        Variant::Golf,
        51,
        "T2-W S S T6-W T1-W T7-W T5-W S T2-W T4-W T2-W T1-W T2-W T6-W T3-W T6-W T3-W T6-W \
           T6-W T7-W S T4-W T3-W T1-W T1-W T5-W S T4-W T5-W T3-W S S T5-W T7-W T1-W T2-W S T5-W \
           T3-W T4-W T7-W S S T7-W S T4-W",
    )
};

/// TriPeaks, won.
pub(crate) const TRIPEAKS_WIN: Deal = Deal {
    ending: Ending::Won,
    ..Deal::new(
        "TRIPEAKS_WIN",
        Variant::TriPeaks,
        315,
        "P4.4-W P4.1-W P4.3-W S P4.10-W S P4.8-W P4.5-W P3.3-W P4.9-W P4.2-W P4.6-W P3.5-W \
           P4.7-W P3.8-W S P3.2-W P3.6-W P3.7-W P2.2-W S P3.1-W P3.4-W P2.1-W P2.3-W P3.9-W \
           P2.4-W P2.6-W P1.2-W P1.1-W S P2.5-W S P1.3-W",
    )
};

/// Canfield, won.
pub(crate) const CANFIELD_WIN: Deal = Deal {
    ending: Ending::Won,
    ..Deal::new(
        "CANFIELD_WIN",
        Variant::Canfield,
        23,
        "S S S S S S S S S S S W-F2 S S S S S S S S S S S W-F3 S S S S S S S S S S S S W-F4 \
           R1-F3 S W-F4 T1-F4 T3-T1 R1-T4 S S S S W-T2 W-F3 T4-F3 S S S S S S S S S S S S S S S \
           S W-F4 T4-F4 S S S S S S S S S S W-T1 S S S S S S S S S S S W-T3 S S S S S S W-T3 S \
           S S S S S S S W-F3 W-T3 W-F2 S S S S S W-F3 T4-T3 W-T1 T4-T1 S S W-T4 T2-T4x2 R1-F1 \
           R1-T2 R1-F2 S S S W-F1 W-F2 S S S S S S W-F1 T1-F1 W-F3 S S S W-F2 T1-F2 S W-F2 W-F1 \
           T1-F1 T1-F3 T2-T1x2 R1-F4 T1-F4 T1-F2 T3-F2 T4-F4 T1-F4 T4-F3 T3-F4 S S S S W-F4 S S \
           S S S W-F1 T2-F1 T4-F1 S S W-F3 T4-F3 S S S W-T1 S S S S W-F4 W-F1 W-F4 W-T2 W-F2 \
           T3-F2 T3-F1 T1-F1 S W-F2 T2-F2 W-F3 T3-F3",
    )
};

/// Every deal of this file.
pub(crate) const ALL: &[&Deal] = &[
    &KLONDIKE_WIN,
    &SPIDER_WIN,
    &FREECELL_WIN,
    &PYRAMID_RELAXED_WIN,
    &PYRAMID_CLASSIC_WIN,
    &YUKON_WIN,
    &SCORPION_WIN,
    &GOLF_WIN,
    &TRIPEAKS_WIN,
    &CANFIELD_WIN,
];
