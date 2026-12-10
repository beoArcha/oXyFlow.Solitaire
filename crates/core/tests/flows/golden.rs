//! Golden deals: the initial layout of every variant for seed 42 in both views. A change to the
//! shuffle, the deck order or the dealing breaks these tests, and with them every saved game (T-03,
//! R-18). Piles and cards use the snapshot codes (P8-34): `T2: 4S 9D KH` is the full view, every
//! card by its face, and `T2: XX KC` the player view, `XX` for a face-down card, bottom to top.

use crate::common::{SEED, layout, player_layout};
use oxysol_core::{DrawCount, FreeCellRules, PyramidRules, SuitCount, Variant, YukonRules, deal};

fn assert_golden(variant: Variant, full: &str, player: &str) {
    let piles = deal(variant, SEED).piles();
    assert_eq!(layout(variant, &piles), full, "{variant:?} full");
    assert_eq!(player_layout(variant, &piles), player, "{variant:?} player");
}

const KLONDIKE_DRAW_ONE: &str = "\
S: 4H 3D TH JS 4C 6S 7S 3S 8D QD 9S KH 5H 6C QS 9D JD QC 3C 9H QH 9C JC TC
W:
F1:
F2:
F3:
F4:
T1: 7C
T2: 3H KC
T3: AS 2S AC
T4: AH KD TD 5C
T5: 8S JH 2H 4S 6H
T6: 5D 2D 5S 6D AD 7D
T7: 2C 8H 8C 4D 7H KS TS";
const KLONDIKE_DRAW_ONE_PLAYER: &str = "\
S: XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX
W:
F1:
F2:
F3:
F4:
T1: 7C
T2: XX KC
T3: XX XX AC
T4: XX XX XX 5C
T5: XX XX XX XX 6H
T6: XX XX XX XX XX 7D
T7: XX XX XX XX XX XX TS";

const KLONDIKE_DRAW_THREE: &str = "\
S: 4H 3D TH JS 4C 6S 7S 3S 8D QD 9S KH 5H 6C QS 9D JD QC 3C 9H QH 9C JC TC
W:
F1:
F2:
F3:
F4:
T1: 7C
T2: 3H KC
T3: AS 2S AC
T4: AH KD TD 5C
T5: 8S JH 2H 4S 6H
T6: 5D 2D 5S 6D AD 7D
T7: 2C 8H 8C 4D 7H KS TS";
const KLONDIKE_DRAW_THREE_PLAYER: &str = "\
S: XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX
W:
F1:
F2:
F3:
F4:
T1: 7C
T2: XX KC
T3: XX XX AC
T4: XX XX XX 5C
T5: XX XX XX XX 6H
T6: XX XX XX XX XX 7D
T7: XX XX XX XX XX XX TS";

const SPIDER_ONE_SUIT: &str = "\
S: 9S KS AS QS 5S JS 4S 6S 8S 3S 9S 2S 3S TS 5S KS 8S 5S 2S 2S JS AS 5S 4S 6S 7S KS 9S JS TS 6S TS AS 7S 4S 6S 9S AS 3S QS QS 8S AS KS 4S QS 6S 7S 7S TS
F1:
F2:
F3:
F4:
F5:
F6:
F7:
F8:
T1: QS 6S 9S 5S AS TS
T2: 8S 4S 5S 8S 3S JS
T3: 8S QS AS QS 5S 7S
T4: JS KS 9S 3S TS AS
T5: 9S 5S 4S 4S JS
T6: 8S 6S JS 9S QS
T7: 3S 7S TS 2S JS
T8: 3S 8S TS 3S KS
T9: 7S KS 2S 2S KS
T10: 2S 7S 4S 6S 2S";
const SPIDER_ONE_SUIT_PLAYER: &str = "\
S: XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX
F1:
F2:
F3:
F4:
F5:
F6:
F7:
F8:
T1: XX XX XX XX XX TS
T2: XX XX XX XX XX JS
T3: XX XX XX XX XX 7S
T4: XX XX XX XX XX AS
T5: XX XX XX XX JS
T6: XX XX XX XX QS
T7: XX XX XX XX JS
T8: XX XX XX XX KS
T9: XX XX XX XX KS
T10: XX XX XX XX 2S";

const SPIDER_TWO_SUITS: &str = "\
S: 9H KS AS QH 5S JH 4S 6H 8S 3S 9S 2H 3S TS 5H KH 8H 5H 2S 2S JS AH 5S 4S 6S 7S KS 9H JS TH 6S TH AS 7H 4H 6H 9S AS 3H QH QS 8S AH KH 4H QH 6S 7S 7H TS
F1:
F2:
F3:
F4:
F5:
F6:
F7:
F8:
T1: QH 6S 9S 5S AH TH
T2: 8H 4S 5S 8S 3S JS
T3: 8S QS AS QS 5H 7S
T4: JH KS 9H 3H TS AH
T5: 9S 5H 4H 4S JH
T6: 8H 6H JS 9H QS
T7: 3S 7H TS 2H JH
T8: 3H 8H TH 3H KH
T9: 7S KS 2H 2S KH
T10: 2H 7H 4H 6H 2S";
const SPIDER_TWO_SUITS_PLAYER: &str = "\
S: XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX
F1:
F2:
F3:
F4:
F5:
F6:
F7:
F8:
T1: XX XX XX XX XX TH
T2: XX XX XX XX XX JS
T3: XX XX XX XX XX 7S
T4: XX XX XX XX XX AH
T5: XX XX XX XX JH
T6: XX XX XX XX QS
T7: XX XX XX XX JH
T8: XX XX XX XX KH
T9: XX XX XX XX KH
T10: XX XX XX XX 2S";

const SPIDER_FOUR_SUITS: &str = "\
S: 9S KH AC QD 5C JD 4C 6D 8C 3H 9H 2S 3C TH 5S KD 8D 5S 2H 2C JH AS 5H 4C 6H 7H KC 9D JC TS 6H TS AC 7S 4D 6S 9C AH 3S QS QH 8H AS KS 4S QS 6C 7C 7D TC
F1:
F2:
F3:
F4:
F5:
F6:
F7:
F8:
T1: QD 6C 9C 5H AD TD
T2: 8S 4H 5C 8H 3H JC
T3: 8C QC AH QC 5D 7H
T4: JD KH 9D 3D TC AD
T5: 9H 5D 4S 4H JS
T6: 8D 6S JH 9S QH
T7: 3C 7D TH 2D JS
T8: 3S 8S TD 3D KS
T9: 7C KC 2D 2C KD
T10: 2S 7S 4D 6D 2H";
const SPIDER_FOUR_SUITS_PLAYER: &str = "\
S: XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX
F1:
F2:
F3:
F4:
F5:
F6:
F7:
F8:
T1: XX XX XX XX XX TD
T2: XX XX XX XX XX JC
T3: XX XX XX XX XX 7H
T4: XX XX XX XX XX AD
T5: XX XX XX XX JS
T6: XX XX XX XX QH
T7: XX XX XX XX JS
T8: XX XX XX XX KS
T9: XX XX XX XX KD
T10: XX XX XX XX 2H";

const FREECELL: &str = "\
F1:
F2:
F3:
F4:
C1:
C2:
C3:
C4:
T1: 7C 3H KC AS 2S AC AH
T2: KD TD 5C 8S JH 2H 4S
T3: 6H 5D 2D 5S 6D AD 7D
T4: 2C 8H 8C 4D 7H KS TS
T5: 4H 3D TH JS 4C 6S
T6: 7S 3S 8D QD 9S KH
T7: 5H 6C QS 9D JD QC
T8: 3C 9H QH 9C JC TC";
const FREECELL_PLAYER: &str = "\
F1:
F2:
F3:
F4:
C1:
C2:
C3:
C4:
T1: 7C 3H KC AS 2S AC AH
T2: KD TD 5C 8S JH 2H 4S
T3: 6H 5D 2D 5S 6D AD 7D
T4: 2C 8H 8C 4D 7H KS TS
T5: 4H 3D TH JS 4C 6S
T6: 7S 3S 8D QD 9S KH
T7: 5H 6C QS 9D JD QC
T8: 3C 9H QH 9C JC TC";

const PYRAMID_RELAXED: &str = "\
S: 4H 3D TH JS 4C 6S 7S 3S 8D QD 9S KH 5H 6C QS 9D JD QC 3C 9H QH 9C JC TC
W:
F1:
P1.1: 7C
P2.1: 3H
P2.2: KC
P3.1: AS
P3.2: 2S
P3.3: AC
P4.1: AH
P4.2: KD
P4.3: TD
P4.4: 5C
P5.1: 8S
P5.2: JH
P5.3: 2H
P5.4: 4S
P5.5: 6H
P6.1: 5D
P6.2: 2D
P6.3: 5S
P6.4: 6D
P6.5: AD
P6.6: 7D
P7.1: 2C
P7.2: 8H
P7.3: 8C
P7.4: 4D
P7.5: 7H
P7.6: KS
P7.7: TS";
const PYRAMID_RELAXED_PLAYER: &str = "\
S: XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX TC
W:
F1:
P1.1: 7C
P2.1: 3H
P2.2: KC
P3.1: AS
P3.2: 2S
P3.3: AC
P4.1: AH
P4.2: KD
P4.3: TD
P4.4: 5C
P5.1: 8S
P5.2: JH
P5.3: 2H
P5.4: 4S
P5.5: 6H
P6.1: 5D
P6.2: 2D
P6.3: 5S
P6.4: 6D
P6.5: AD
P6.6: 7D
P7.1: 2C
P7.2: 8H
P7.3: 8C
P7.4: 4D
P7.5: 7H
P7.6: KS
P7.7: TS";

const PYRAMID_CLASSIC: &str = "\
S: 4H 3D TH JS 4C 6S 7S 3S 8D QD 9S KH 5H 6C QS 9D JD QC 3C 9H QH 9C JC TC
W:
F1:
P1.1: 7C
P2.1: 3H
P2.2: KC
P3.1: AS
P3.2: 2S
P3.3: AC
P4.1: AH
P4.2: KD
P4.3: TD
P4.4: 5C
P5.1: 8S
P5.2: JH
P5.3: 2H
P5.4: 4S
P5.5: 6H
P6.1: 5D
P6.2: 2D
P6.3: 5S
P6.4: 6D
P6.5: AD
P6.6: 7D
P7.1: 2C
P7.2: 8H
P7.3: 8C
P7.4: 4D
P7.5: 7H
P7.6: KS
P7.7: TS";
const PYRAMID_CLASSIC_PLAYER: &str = "\
S: XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX TC
W:
F1:
P1.1: 7C
P2.1: 3H
P2.2: KC
P3.1: AS
P3.2: 2S
P3.3: AC
P4.1: AH
P4.2: KD
P4.3: TD
P4.4: 5C
P5.1: 8S
P5.2: JH
P5.3: 2H
P5.4: 4S
P5.5: 6H
P6.1: 5D
P6.2: 2D
P6.3: 5S
P6.4: 6D
P6.5: AD
P6.6: 7D
P7.1: 2C
P7.2: 8H
P7.3: 8C
P7.4: 4D
P7.5: 7H
P7.6: KS
P7.7: TS";

#[test]
fn klondike_draw_one_deal_is_pinned() {
    assert_golden(
        Variant::Klondike(DrawCount::One),
        KLONDIKE_DRAW_ONE,
        KLONDIKE_DRAW_ONE_PLAYER,
    );
}

#[test]
fn klondike_draw_three_deal_is_pinned() {
    assert_golden(
        Variant::Klondike(DrawCount::Three),
        KLONDIKE_DRAW_THREE,
        KLONDIKE_DRAW_THREE_PLAYER,
    );
}

#[test]
fn spider_one_suit_deal_is_pinned() {
    assert_golden(
        Variant::Spider(SuitCount::One),
        SPIDER_ONE_SUIT,
        SPIDER_ONE_SUIT_PLAYER,
    );
}

#[test]
fn spider_two_suits_deal_is_pinned() {
    assert_golden(
        Variant::Spider(SuitCount::Two),
        SPIDER_TWO_SUITS,
        SPIDER_TWO_SUITS_PLAYER,
    );
}

#[test]
fn spider_four_suits_deal_is_pinned() {
    assert_golden(
        Variant::Spider(SuitCount::Four),
        SPIDER_FOUR_SUITS,
        SPIDER_FOUR_SUITS_PLAYER,
    );
}

#[test]
fn freecell_deal_is_pinned() {
    assert_golden(
        Variant::FreeCell(FreeCellRules::Classic),
        FREECELL,
        FREECELL_PLAYER,
    );
    assert_golden(
        Variant::FreeCell(FreeCellRules::BakersGame),
        FREECELL,
        FREECELL_PLAYER,
    );
}

#[test]
fn pyramid_relaxed_deal_is_pinned() {
    assert_golden(
        Variant::Pyramid(PyramidRules::Relaxed),
        PYRAMID_RELAXED,
        PYRAMID_RELAXED_PLAYER,
    );
}

#[test]
fn pyramid_classic_deal_is_pinned() {
    assert_golden(
        Variant::Pyramid(PyramidRules::Classic),
        PYRAMID_CLASSIC,
        PYRAMID_CLASSIC_PLAYER,
    );
}

const YUKON_CLASSIC: &str = "\
F1:
F2:
F3:
F4:
T1: 7C
T2: 3H KC AS 2S AC AH
T3: KD TD 5C 8S JH 2H 4S
T4: 6H 5D 2D 5S 6D AD 7D 2C
T5: 8H 8C 4D 7H KS TS 4H 3D TH
T6: JS 4C 6S 7S 3S 8D QD 9S KH 5H
T7: 6C QS 9D JD QC 3C 9H QH 9C JC TC";
const YUKON_CLASSIC_PLAYER: &str = "\
F1:
F2:
F3:
F4:
T1: 7C
T2: XX KC AS 2S AC AH
T3: XX XX 5C 8S JH 2H 4S
T4: XX XX XX 5S 6D AD 7D 2C
T5: XX XX XX XX KS TS 4H 3D TH
T6: XX XX XX XX XX 8D QD 9S KH 5H
T7: XX XX XX XX XX XX 9H QH 9C JC TC";

#[test]
fn yukon_classic_deal_is_pinned() {
    assert_golden(
        Variant::Yukon(YukonRules::Classic),
        YUKON_CLASSIC,
        YUKON_CLASSIC_PLAYER,
    );
}

const GOLF: &str = "S: 8D QD 9S KH 5H 6C QS 9D JD QC 3C 9H QH 9C JC TC
W: 3S
T1: 7C 3H KC AS 2S
T2: AC AH KD TD 5C
T3: 8S JH 2H 4S 6H
T4: 5D 2D 5S 6D AD
T5: 7D 2C 8H 8C 4D
T6: 7H KS TS 4H 3D
T7: TH JS 4C 6S 7S";
const GOLF_PLAYER: &str = "\
S: XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX
W: 3S
T1: 7C 3H KC AS 2S
T2: AC AH KD TD 5C
T3: 8S JH 2H 4S 6H
T4: 5D 2D 5S 6D AD
T5: 7D 2C 8H 8C 4D
T6: 7H KS TS 4H 3D
T7: TH JS 4C 6S 7S";

#[test]
fn golf_deal_is_pinned() {
    assert_golden(Variant::Golf, GOLF, GOLF_PLAYER);
}

const TRIPEAKS: &str = "S: 3D TH JS 4C 6S 7S 3S 8D QD 9S KH 5H 6C QS 9D JD QC 3C 9H QH 9C JC TC
W: 4H
P1.1: 7C
P1.2: 3H
P1.3: KC
P2.1: AS
P2.2: 2S
P2.3: AC
P2.4: AH
P2.5: KD
P2.6: TD
P3.1: 5C
P3.2: 8S
P3.3: JH
P3.4: 2H
P3.5: 4S
P3.6: 6H
P3.7: 5D
P3.8: 2D
P3.9: 5S
P4.1: 6D
P4.2: AD
P4.3: 7D
P4.4: 2C
P4.5: 8H
P4.6: 8C
P4.7: 4D
P4.8: 7H
P4.9: KS
P4.10: TS";
const TRIPEAKS_PLAYER: &str = "\
S: XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX XX
W: 4H
P1.1: XX
P1.2: XX
P1.3: XX
P2.1: XX
P2.2: XX
P2.3: XX
P2.4: XX
P2.5: XX
P2.6: XX
P3.1: XX
P3.2: XX
P3.3: XX
P3.4: XX
P3.5: XX
P3.6: XX
P3.7: XX
P3.8: XX
P3.9: XX
P4.1: 6D
P4.2: AD
P4.3: 7D
P4.4: 2C
P4.5: 8H
P4.6: 8C
P4.7: 4D
P4.8: 7H
P4.9: KS
P4.10: TS";

#[test]
fn tripeaks_deal_is_pinned() {
    assert_golden(Variant::TriPeaks, TRIPEAKS, TRIPEAKS_PLAYER);
}
