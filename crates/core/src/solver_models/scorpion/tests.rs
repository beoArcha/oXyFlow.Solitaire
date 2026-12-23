use super::*;
use crate::game::{ScorpionRules, Variant, deal};
use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::search::{Outcome, Strategy, run};
use crate::solver_models::tests::{NO_HOOKS, pile};

pub(super) const FAMILY: [ScorpionRules; 3] = [
    ScorpionRules::Classic,
    ScorpionRules::Wasp,
    ScorpionRules::ThreeBlindMice,
];

fn king_down(suit: char) -> String {
    let ranks = [
        "K", "Q", "J", "10", "9", "8", "7", "6", "5", "4", "3", "2", "A",
    ];
    ranks
        .into_iter()
        .map(|r| format!("{r}{suit}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn three_completed_suits() -> Vec<PileSnapshot> {
    vec![
        pile(PileRef::Foundation(0), "", &king_down('C')),
        pile(PileRef::Foundation(1), "", &king_down('D')),
        pile(PileRef::Foundation(2), "", &king_down('H')),
    ]
}

#[test]
fn won_position_has_zero_work_left() {
    let mut piles = three_completed_suits();
    piles.push(pile(PileRef::Foundation(3), "", &king_down('S')));
    for rules in FAMILY {
        let pos = Position::from_piles(rules, &piles).unwrap();
        assert!(pos.is_won(), "{rules:?}");
        assert_eq!(pos.work_left(), 0, "{rules:?}");
    }
}

#[test]
fn complete_run_collects_and_flips_exposed_card() {
    let mut piles = three_completed_suits();
    piles.push(pile(PileRef::Tableau(0), "", "KS QS JS 10S 9S 8S 7S"));
    piles.push(pile(PileRef::Tableau(1), "", "6S 5S 4S 3S 2S AS"));
    for rules in FAMILY {
        let pos = Position::from_piles(rules, &piles).unwrap();
        let searched = run(Strategy::BestFirst, &pos, 100, NO_HOOKS);
        assert!(matches!(searched.outcome, Outcome::Won(_)), "{rules:?}");
    }
}

#[test]
fn stock_deal_can_happen_onto_empty_columns_and_completes_runs() {
    let mut piles = three_completed_suits();
    piles.push(pile(
        PileRef::Tableau(0),
        "",
        "KS QS JS 10S 9S 8S 7S 6S 5S 4S 3S 2S",
    ));
    piles.push(pile(PileRef::Stock, "AS", ""));
    for rules in [ScorpionRules::Classic, ScorpionRules::Wasp] {
        let pos = Position::from_piles(rules, &piles).unwrap();
        let searched = run(Strategy::BestFirst, &pos, 100, NO_HOOKS);
        assert!(matches!(searched.outcome, Outcome::Won(_)), "{rules:?}");
    }
}

#[test]
fn deadlocked_classic_is_exhausted_while_wasp_can_untangle_into_empty_column() {
    let mut piles = three_completed_suits();
    piles.push(pile(
        PileRef::Tableau(0),
        "",
        "QS JS 10S 9S 8S 7S 6S 5S 4S 3S 2S AS KS",
    ));
    let classic = Position::from_piles(ScorpionRules::Classic, &piles).unwrap();
    let classic_won = run(Strategy::BestFirst, &classic, 1_000, NO_HOOKS);
    assert!(matches!(classic_won.outcome, Outcome::Won(_)));

    let mut blocked = three_completed_suits();
    blocked.push(pile(
        PileRef::Tableau(0),
        "",
        "KS 2S AS QS JS 10S 9S 8S 7S 6S 5S 4S 3S",
    ));
    let classic_dead = Position::from_piles(ScorpionRules::Classic, &blocked).unwrap();
    let searched = run(Strategy::BestFirst, &classic_dead, 1_000, NO_HOOKS);
    assert!(matches!(searched.outcome, Outcome::Exhausted(_)));

    let wasp_alive = Position::from_piles(ScorpionRules::Wasp, &blocked).unwrap();
    let searched = run(Strategy::BestFirst, &wasp_alive, 1_000, NO_HOOKS);
    assert!(matches!(searched.outcome, Outcome::Won(_)));
}

#[test]
fn column_symmetry_depends_on_whether_stock_is_still_present() {
    let a = vec![
        pile(PileRef::Tableau(0), "", "KS"),
        pile(PileRef::Tableau(3), "", "QH"),
    ];
    let b = vec![
        pile(PileRef::Tableau(3), "", "KS"),
        pile(PileRef::Tableau(0), "", "QH"),
    ];
    let key = |piles: &[PileSnapshot]| {
        Position::from_piles(ScorpionRules::Classic, piles)
            .unwrap()
            .key()
    };
    assert_eq!(key(&a), key(&b), "without stock all columns are symmetric");

    let mut a_stock = a;
    a_stock.push(pile(PileRef::Stock, "AS 2S 3S", ""));
    let mut b_stock = b;
    b_stock.push(pile(PileRef::Stock, "AS 2S 3S", ""));
    assert_ne!(
        key(&a_stock),
        key(&b_stock),
        "with stock column 0 and column 3 are not interchangeable"
    );

    let sym_a = vec![
        pile(PileRef::Stock, "AS 2S 3S", ""),
        pile(PileRef::Tableau(3), "", "KS"),
        pile(PileRef::Tableau(5), "", "QH"),
    ];
    let sym_b = vec![
        pile(PileRef::Stock, "AS 2S 3S", ""),
        pile(PileRef::Tableau(5), "", "KS"),
        pile(PileRef::Tableau(3), "", "QH"),
    ];
    assert_eq!(
        key(&sym_a),
        key(&sym_b),
        "columns 3..7 stay symmetric even with stock"
    );
}

#[test]
fn three_blind_mice_reserves_are_symmetric_in_key_and_playable() {
    let mut a = three_completed_suits();
    a.push(pile(
        PileRef::Tableau(0),
        "",
        "KS QS JS 10S 9S 8S 7S 6S 5S 4S 3S",
    ));
    a.push(pile(PileRef::Cell(0), "", "2S"));
    a.push(pile(PileRef::Cell(1), "", "AS"));

    let mut b = three_completed_suits();
    b.push(pile(
        PileRef::Tableau(0),
        "",
        "KS QS JS 10S 9S 8S 7S 6S 5S 4S 3S",
    ));
    b.push(pile(PileRef::Cell(0), "", "AS"));
    b.push(pile(PileRef::Cell(1), "", "2S"));

    let pos_a = Position::from_piles(ScorpionRules::ThreeBlindMice, &a).unwrap();
    let pos_b = Position::from_piles(ScorpionRules::ThreeBlindMice, &b).unwrap();
    assert_eq!(pos_a.key(), pos_b.key());

    let searched = run(Strategy::BestFirst, &pos_a, 100, NO_HOOKS);
    assert!(matches!(searched.outcome, Outcome::Won(_)));
}

#[test]
fn from_piles_rejects_mismatched_piles_and_accepts_every_deal() {
    for rules in FAMILY {
        for seed in 0..10 {
            let game = deal(Variant::Scorpion(rules), seed);
            assert!(
                Position::from_piles(rules, &game.piles()).is_some(),
                "{rules:?} seed {seed}"
            );
        }
    }
    let with_stock = vec![pile(PileRef::Stock, "AS", "")];
    assert!(Position::from_piles(ScorpionRules::ThreeBlindMice, &with_stock).is_none());

    let with_reserve = vec![pile(PileRef::Cell(0), "", "AS")];
    assert!(Position::from_piles(ScorpionRules::Classic, &with_reserve).is_none());
    assert!(Position::from_piles(ScorpionRules::Wasp, &with_reserve).is_none());

    let extra_column = vec![pile(PileRef::Tableau(7), "", "AS")];
    assert!(Position::from_piles(ScorpionRules::Classic, &extra_column).is_none());

    let partial_foundation = vec![pile(PileRef::Foundation(0), "", "KS QS")];
    assert!(Position::from_piles(ScorpionRules::Classic, &partial_foundation).is_none());
}
