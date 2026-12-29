//! Golden deals: the initial layout of every variant for seed 42, bottom to top, with a face-down
//! card in brackets, as in `T2: [3H] KC`. A change to the shuffle, the deck order or the dealing
//! breaks this test and with it every saved game (T-03, R-18). Piles and cards use the snapshot
//! codes (P8-34); variants whose deal is identical share one text.

use crate::common::{SEED, layout};
use oxysol_core::{
    DrawCount, FreeCellRules, MonteCarloRules, PyramidRules, ScorpionRules, SuitCount, Variant,
    YukonRules, deal,
};

const KLONDIKE: &str = "\
S: [4H] [3D] [TH] [JS] [4C] [6S] [7S] [3S] [8D] [QD] [9S] [KH] [5H] [6C] [QS] [9D] [JD] [QC] [3C] [9H] [QH] [9C] [JC] [TC]
W:
F1:
F2:
F3:
F4:
T1: 7C
T2: [3H] KC
T3: [AS] [2S] AC
T4: [AH] [KD] [TD] 5C
T5: [8S] [JH] [2H] [4S] 6H
T6: [5D] [2D] [5S] [6D] [AD] 7D
T7: [2C] [8H] [8C] [4D] [7H] [KS] TS";

const SPIDER_ONE_SUIT: &str = "\
S: [9S] [KS] [AS] [QS] [5S] [JS] [4S] [6S] [8S] [3S] [9S] [2S] [3S] [TS] [5S] [KS] [8S] [5S] [2S] [2S] [JS] [AS] [5S] [4S] [6S] [7S] [KS] [9S] [JS] [TS] [6S] [TS] [AS] [7S] [4S] [6S] [9S] [AS] [3S] [QS] [QS] [8S] [AS] [KS] [4S] [QS] [6S] [7S] [7S] [TS]
F1:
F2:
F3:
F4:
F5:
F6:
F7:
F8:
T1: [QS] [6S] [9S] [5S] [AS] TS
T2: [8S] [4S] [5S] [8S] [3S] JS
T3: [8S] [QS] [AS] [QS] [5S] 7S
T4: [JS] [KS] [9S] [3S] [TS] AS
T5: [9S] [5S] [4S] [4S] JS
T6: [8S] [6S] [JS] [9S] QS
T7: [3S] [7S] [TS] [2S] JS
T8: [3S] [8S] [TS] [3S] KS
T9: [7S] [KS] [2S] [2S] KS
T10: [2S] [7S] [4S] [6S] 2S";

const SPIDER_TWO_SUITS: &str = "\
S: [9H] [KS] [AS] [QH] [5S] [JH] [4S] [6H] [8S] [3S] [9S] [2H] [3S] [TS] [5H] [KH] [8H] [5H] [2S] [2S] [JS] [AH] [5S] [4S] [6S] [7S] [KS] [9H] [JS] [TH] [6S] [TH] [AS] [7H] [4H] [6H] [9S] [AS] [3H] [QH] [QS] [8S] [AH] [KH] [4H] [QH] [6S] [7S] [7H] [TS]
F1:
F2:
F3:
F4:
F5:
F6:
F7:
F8:
T1: [QH] [6S] [9S] [5S] [AH] TH
T2: [8H] [4S] [5S] [8S] [3S] JS
T3: [8S] [QS] [AS] [QS] [5H] 7S
T4: [JH] [KS] [9H] [3H] [TS] AH
T5: [9S] [5H] [4H] [4S] JH
T6: [8H] [6H] [JS] [9H] QS
T7: [3S] [7H] [TS] [2H] JH
T8: [3H] [8H] [TH] [3H] KH
T9: [7S] [KS] [2H] [2S] KH
T10: [2H] [7H] [4H] [6H] 2S";

const SPIDER_FOUR_SUITS: &str = "\
S: [9S] [KH] [AC] [QD] [5C] [JD] [4C] [6D] [8C] [3H] [9H] [2S] [3C] [TH] [5S] [KD] [8D] [5S] [2H] [2C] [JH] [AS] [5H] [4C] [6H] [7H] [KC] [9D] [JC] [TS] [6H] [TS] [AC] [7S] [4D] [6S] [9C] [AH] [3S] [QS] [QH] [8H] [AS] [KS] [4S] [QS] [6C] [7C] [7D] [TC]
F1:
F2:
F3:
F4:
F5:
F6:
F7:
F8:
T1: [QD] [6C] [9C] [5H] [AD] TD
T2: [8S] [4H] [5C] [8H] [3H] JC
T3: [8C] [QC] [AH] [QC] [5D] 7H
T4: [JD] [KH] [9D] [3D] [TC] AD
T5: [9H] [5D] [4S] [4H] JS
T6: [8D] [6S] [JH] [9S] QH
T7: [3C] [7D] [TH] [2D] JS
T8: [3S] [8S] [TD] [3D] KS
T9: [7C] [KC] [2D] [2C] KD
T10: [2S] [7S] [4D] [6D] 2H";

const FREECELL_CLASSIC: &str = "\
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

const FREECELL_EIGHT_OFF: &str = "\
F1:
F2:
F3:
F4:
C1: QH
C2: 9C
C3: JC
C4: TC
C5:
C6:
C7:
C8:
T1: 7C 3H KC AS 2S AC
T2: AH KD TD 5C 8S JH
T3: 2H 4S 6H 5D 2D 5S
T4: 6D AD 7D 2C 8H 8C
T5: 4D 7H KS TS 4H 3D
T6: TH JS 4C 6S 7S 3S
T7: 8D QD 9S KH 5H 6C
T8: QS 9D JD QC 3C 9H";

const FREECELL_SEAHAVEN: &str = "\
F1:
F2:
F3:
F4:
C1:
C2: JC
C3: TC
C4:
T1: 7C 3H KC AS 2S
T2: AC AH KD TD 5C
T3: 8S JH 2H 4S 6H
T4: 5D 2D 5S 6D AD
T5: 7D 2C 8H 8C 4D
T6: 7H KS TS 4H 3D
T7: TH JS 4C 6S 7S
T8: 3S 8D QD 9S KH
T9: 5H 6C QS 9D JD
T10: QC 3C 9H QH 9C";

const PYRAMID: &str = "\
S: [4H] [3D] [TH] [JS] [4C] [6S] [7S] [3S] [8D] [QD] [9S] [KH] [5H] [6C] [QS] [9D] [JD] [QC] [3C] [9H] [QH] [9C] [JC] TC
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

const YUKON_CLASSIC: &str = "\
F1:
F2:
F3:
F4:
T1: 7C
T2: [3H] KC AS 2S AC AH
T3: [KD] [TD] 5C 8S JH 2H 4S
T4: [6H] [5D] [2D] 5S 6D AD 7D 2C
T5: [8H] [8C] [4D] [7H] KS TS 4H 3D TH
T6: [JS] [4C] [6S] [7S] [3S] 8D QD 9S KH 5H
T7: [6C] [QS] [9D] [JD] [QC] [3C] 9H QH 9C JC TC";

const YUKON_AUSTRALIAN: &str = "\
S: [4H] [3D] [TH] [JS] [4C] [6S] [7S] [3S] [8D] [QD] [9S] [KH] [5H] [6C] [QS] [9D] [JD] [QC] [3C] [9H] [QH] [9C] [JC] [TC]
W:
F1:
F2:
F3:
F4:
T1: 7C 3H KC AS
T2: 2S AC AH KD
T3: TD 5C 8S JH
T4: 2H 4S 6H 5D
T5: 2D 5S 6D AD
T6: 7D 2C 8H 8C
T7: 4D 7H KS TS";

const SCORPION_CLASSIC: &str = "\
S: [9C] [JC] [TC]
F1:
F2:
F3:
F4:
T1: [7C] [3H] [KC] AS 2S AC AH
T2: [KD] [TD] [5C] 8S JH 2H 4S
T3: [6H] [5D] [2D] 5S 6D AD 7D
T4: [2C] [8H] [8C] 4D 7H KS TS
T5: 4H 3D TH JS 4C 6S 7S
T6: 3S 8D QD 9S KH 5H 6C
T7: QS 9D JD QC 3C 9H QH";

const SCORPION_THREE_BLIND_MICE: &str = "\
R1: JC
R2: TC
F1:
F2:
F3:
F4:
T1: 7C 3H KC AS 2S
T2: AC AH KD TD 5C
T3: 8S JH 2H 4S 6H
T4: 5D 2D 5S 6D AD
T5: 7D 2C 8H 8C 4D
T6: 7H KS TS 4H 3D
T7: TH JS 4C 6S 7S
T8: [3S] [8D] [QD] 9S KH
T9: [5H] [6C] [QS] 9D JD
T10: [QC] [3C] [9H] QH 9C";

const GOLF: &str = "\
S: [8D] [QD] [9S] [KH] [5H] [6C] [QS] [9D] [JD] [QC] [3C] [9H] [QH] [9C] [JC] [TC]
W: 3S
T1: 7C 3H KC AS 2S
T2: AC AH KD TD 5C
T3: 8S JH 2H 4S 6H
T4: 5D 2D 5S 6D AD
T5: 7D 2C 8H 8C 4D
T6: 7H KS TS 4H 3D
T7: TH JS 4C 6S 7S";

const TRIPEAKS: &str = "\
S: [3D] [TH] [JS] [4C] [6S] [7S] [3S] [8D] [QD] [9S] [KH] [5H] [6C] [QS] [9D] [JD] [QC] [3C] [9H] [QH] [9C] [JC] [TC]
W: 4H
P1.1: [7C]
P1.2: [3H]
P1.3: [KC]
P2.1: [AS]
P2.2: [2S]
P2.3: [AC]
P2.4: [AH]
P2.5: [KD]
P2.6: [TD]
P3.1: [5C]
P3.2: [8S]
P3.3: [JH]
P3.4: [2H]
P3.5: [4S]
P3.6: [6H]
P3.7: [5D]
P3.8: [2D]
P3.9: [5S]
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

const CANFIELD: &str = "\
S: [6D] [AD] [7D] [2C] [8H] [8C] [4D] [7H] [KS] [TS] [4H] [3D] [TH] [JS] [4C] [6S] [7S] [3S] [8D] [QD] [9S] [KH] [5H] [6C] [QS] [9D] [JD] [QC] [3C] [9H] [QH] [9C] [JC] [TC]
W:
R1: 7C 3H KC AS 2S AC AH KD TD 5C 8S JH 2H
F1: 4S
F2:
F3:
F4:
T1: 6H
T2: 5D
T3: 2D
T4: 5S";

const BELLE_LUCIE: &str = "\
F1:
F2:
F3:
F4:
T1: 7C 3H KC
T2: AS 2S AC
T3: AH KD TD
T4: 5C 8S JH
T5: 2H 4S 6H
T6: 5D 2D 5S
T7: 6D AD 7D
T8: 2C 8H 8C
T9: 4D 7H KS
T10: TS 4H 3D
T11: TH JS 4C
T12: 6S 7S 3S
T13: 8D QD 9S
T14: KH 5H 6C
T15: QS 9D JD
T16: QC 3C 9H
T17: QH 9C JC
T18: TC";

const MONTE_CARLO: &str = "\
S: [7H] [KS] [TS] [4H] [3D] [TH] [JS] [4C] [6S] [7S] [3S] [8D] [QD] [9S] [KH] [5H] [6C] [QS] [9D] [JD] [QC] [3C] [9H] [QH] [9C] [JC] [TC]
F1:
T1: 7C
T2: 3H
T3: KC
T4: AS
T5: 2S
T6: AC
T7: AH
T8: KD
T9: TD
T10: 5C
T11: 8S
T12: JH
T13: 2H
T14: 4S
T15: 6H
T16: 5D
T17: 2D
T18: 5S
T19: 6D
T20: AD
T21: 7D
T22: 2C
T23: 8H
T24: 8C
T25: 4D";

const NESTOR: &str = "\
F1:
T1: QC 3H KC AS 2S TD
T2: AC KD 5C 8S JH 2H
T3: AH 4S 6H 5D 2D 7D
T4: 5S 6D AD 2C 8H 4D
T5: 8C 7H KS TS 4H 3D
T6: TH JS 4C 6S 7S 3S
T7: 8D QD 9S KH 5H 6C
T8: QS 9D JD 3C TC 7C
R1: 9H
R2: QH
R3: 9C
R4: JC";

const fn golden(variant: Variant) -> &'static str {
    match variant {
        Variant::Klondike(DrawCount::One | DrawCount::Three) => KLONDIKE,
        Variant::Spider(SuitCount::One) => SPIDER_ONE_SUIT,
        Variant::Spider(SuitCount::Two) => SPIDER_TWO_SUITS,
        Variant::Spider(SuitCount::Four) => SPIDER_FOUR_SUITS,
        Variant::FreeCell(FreeCellRules::Classic | FreeCellRules::BakersGame) => FREECELL_CLASSIC,
        Variant::FreeCell(FreeCellRules::EightOff) => FREECELL_EIGHT_OFF,
        Variant::FreeCell(FreeCellRules::SeahavenTowers) => FREECELL_SEAHAVEN,
        Variant::Pyramid(PyramidRules::Relaxed | PyramidRules::Classic) => PYRAMID,
        Variant::Yukon(
            YukonRules::Classic | YukonRules::Russian | YukonRules::Alaska | YukonRules::Moosehide,
        ) => YUKON_CLASSIC,
        Variant::Yukon(YukonRules::Australian) => YUKON_AUSTRALIAN,
        Variant::Scorpion(ScorpionRules::Classic | ScorpionRules::Wasp) => SCORPION_CLASSIC,
        Variant::Scorpion(ScorpionRules::ThreeBlindMice) => SCORPION_THREE_BLIND_MICE,
        Variant::Golf => GOLF,
        Variant::TriPeaks => TRIPEAKS,
        Variant::Canfield => CANFIELD,
        Variant::BelleLucie => BELLE_LUCIE,
        Variant::MonteCarlo(MonteCarloRules::Classic | MonteCarloRules::Thirteens) => MONTE_CARLO,
        Variant::Nestor => NESTOR,
    }
}

#[test]
fn every_variant_deal_is_pinned() {
    let mut differing = Vec::new();
    for variant in Variant::DEFINED {
        let piles = deal(variant, SEED).piles();
        let actual = layout(variant, &piles);
        let expected = golden(variant);
        if actual != expected {
            differing.push(format!(
                "{variant:?}\n expected:\n{expected}\n actual:\n{actual}"
            ));
        }
    }
    assert!(
        differing.is_empty(),
        "{}/{} variants differ from their golden deal:\n{}",
        differing.len(),
        Variant::DEFINED.len(),
        differing.join("\n\n")
    );
}
