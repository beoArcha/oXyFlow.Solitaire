use super::play::is_safe;
use super::*;
use crate::game::{Variant, YukonRules};
use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::board::{Foundations, SUITS};
use crate::solver_models::face::{KING, RANKS, rank, suit};
use crate::solver_models::search::{
    HashSetVisited, Outcome, Strategy, run, run_probe_then_best_first,
};
use crate::solver_models::tests::{NO_HOOKS, foundations, pile, run_of, same_moves, walk};
use crate::test_support::normalized;

pub(super) const DECK: u8 = 52;
pub(super) const FAMILY: [YukonRules; 5] = [
    YukonRules::Classic,
    YukonRules::Russian,
    YukonRules::Alaska,
    YukonRules::Moosehide,
    YukonRules::Australian,
];

#[test]
fn direct_steps_are_the_engine_moves() {
    for rules in FAMILY {
        walk(Variant::Yukon(rules), |game, seed, history| {
            let position = Position::from_piles(rules, &game.piles()).unwrap();
            let lens: [usize; COLUMNS] = std::array::from_fn(|i| position.columns.cards(i).len());
            let mut steps = StepBuf::new();
            position.direct(&mut steps);
            let model = steps
                .iter()
                .filter_map(|step| position.engine_move(step))
                .map(|mv| normalized(mv, &lens, None))
                .collect();
            let engine = game
                .legal_moves()
                .into_iter()
                .filter(|&mv| mv != Move::Stock)
                .map(|mv| normalized(mv, &lens, None))
                .collect();
            same_moves(
                model,
                engine,
                &format!("{rules:?} seed {seed} after {}", history.len()),
            );
        });
    }
}

fn other_suits_home() -> Vec<PileSnapshot> {
    vec![
        pile(PileRef::Foundation(0), "", &run_of('C', 1)),
        pile(PileRef::Foundation(1), "", &run_of('D', 1)),
        pile(PileRef::Foundation(2), "", &run_of('H', 1)),
    ]
}

/// Every card but the spades home; the ace lies under the two, and the three under a group whose
/// bottom fits on no spade.
fn buried_ace() -> Vec<PileSnapshot> {
    let mut piles = other_suits_home();
    piles.push(pile(PileRef::Tableau(0), "", "AS 2S"));
    piles.push(pile(
        PileRef::Tableau(1),
        "",
        "KS 3S QS JS 10S 9S 8S 7S 6S 5S 4S",
    ));
    piles
}

#[test]
fn a_position_with_no_way_out_is_exhausted() {
    for rules in [YukonRules::Russian, YukonRules::Australian] {
        let position = Position::from_piles(rules, &buried_ace()).unwrap();
        for strategy in [Strategy::DepthFirst, Strategy::BestFirst] {
            let searched = run(strategy, &position, 1_000, NO_HOOKS);
            assert!(
                matches!(searched.outcome, Outcome::Exhausted(_)),
                "{rules:?}"
            );
        }
    }
}

#[test]
fn kings_and_queens_back_from_their_foundations_free_the_buried_ace() {
    for rules in [YukonRules::Classic, YukonRules::Moosehide] {
        let position = Position::from_piles(rules, &buried_ace()).unwrap();
        let dfs = run(Strategy::DepthFirst, &position, 1_000, NO_HOOKS);
        assert!(matches!(dfs.outcome, Outcome::Won(_)), "{rules:?} dfs");
        let probed = run_probe_then_best_first(&position, 5_000, HashSetVisited, 1_000, NO_HOOKS);
        assert!(
            matches!(probed.outcome, Outcome::Won(_)),
            "{rules:?} probed"
        );
    }
}

/// Every column taken, no spade onto a spade in Moosehide or Yukon, and the ace under the two.
fn spades_in_every_column() -> Vec<PileSnapshot> {
    let mut piles = other_suits_home();
    let columns = ["AS 2S", "3S 4S", "5S 6S", "7S 8S", "9S 10S", "JS QS", "KS"];
    for (column, cards) in columns.iter().enumerate() {
        let column = PileRef::Tableau(u8::try_from(column).unwrap());
        piles.push(pile(column, "", cards));
    }
    piles
}

#[test]
fn a_moosehide_position_with_no_way_out_is_exhausted() {
    for rules in [YukonRules::Moosehide, YukonRules::Classic] {
        let position = Position::from_piles(rules, &spades_in_every_column()).unwrap();
        let searched = run(Strategy::DepthFirst, &position, 1_000, NO_HOOKS);
        assert!(
            matches!(searched.outcome, Outcome::Exhausted(_)),
            "{rules:?}"
        );
    }
}

#[test]
fn an_empty_column_frees_the_ace_and_wins() {
    let mut piles = other_suits_home();
    piles.push(pile(PileRef::Tableau(0), "AS", "KS"));
    piles.push(pile(
        PileRef::Tableau(1),
        "",
        "QS JS 10S 9S 8S 7S 6S 5S 4S 3S 2S",
    ));
    for rules in FAMILY {
        let position = Position::from_piles(rules, &piles).unwrap();
        let searched = run(Strategy::DepthFirst, &position, 1_000, NO_HOOKS);
        assert!(matches!(searched.outcome, Outcome::Won(_)), "{rules:?}");
    }
}

#[test]
fn safety_follows_the_building_rule() {
    let piles = vec![
        pile(PileRef::Foundation(0), "", "AD 2D"),
        pile(PileRef::Tableau(0), "", "3S"),
        pile(PileRef::Tableau(1), "", "3D"),
    ];
    let safe = |rules: YukonRules, column: usize| {
        let position = Position::from_piles(rules, &piles).unwrap();
        is_safe(
            rules.build(),
            &position.foundations,
            position.columns.cards(column)[0],
        )
    };
    assert!(!safe(YukonRules::Classic, 0), "2H can still go onto 3S");
    assert!(safe(YukonRules::Russian, 1), "only 2D goes onto 3D");
    assert!(!safe(YukonRules::Alaska, 1), "4D can still go onto 3D");
    assert!(!safe(YukonRules::Moosehide, 1), "2S can still go onto 3D");
}

#[test]
fn column_order_does_not_change_the_key() {
    let a = vec![
        pile(PileRef::Tableau(0), "9C", "KS QH"),
        pile(PileRef::Tableau(1), "", "5D"),
    ];
    let b = vec![
        pile(PileRef::Tableau(3), "9C", "KS QH"),
        pile(PileRef::Tableau(6), "", "5D"),
    ];
    let key = |piles: &[PileSnapshot]| {
        Position::from_piles(YukonRules::Classic, piles)
            .unwrap()
            .key()
    };
    assert_eq!(key(&a), key(&b));
    let c = vec![
        pile(PileRef::Tableau(0), "9C", "KS QH"),
        pile(PileRef::Tableau(1), "", "5C"),
    ];
    assert_ne!(key(&a), key(&c));
}

/// The lowest foundations that make the next card of suit `own` safe. `None` when none do.
fn lowest_safe_foundations(rules: YukonRules, own: usize, next: u8) -> Option<[u8; SUITS]> {
    if rules == YukonRules::Alaska && next != KING {
        return None;
    }
    let same_color = SUITS - 1 - own;
    Some(std::array::from_fn(|suit| match rules {
        _ if suit == own => next,
        YukonRules::Classic if suit == same_color => next.saturating_sub(1),
        YukonRules::Classic | YukonRules::Moosehide => next,
        YukonRules::Russian | YukonRules::Australian | YukonRules::Alaska => 0,
    }))
}

#[test]
fn down_steps_are_omitted_for_same_suit_down_and_safe_foundation_cards() {
    let has_down = |rules: YukonRules, piles: &[PileSnapshot]| {
        let position = Position::from_piles(rules, piles).unwrap();
        let mut steps = StepBuf::new();
        position.steps(&mut steps);
        steps.iter().any(|step| matches!(step, Step::Down { .. }))
    };

    let same_suit_retreat = vec![
        pile(PileRef::Foundation(0), "", "AS 2S 3S"),
        pile(PileRef::Tableau(0), "", "4S"),
    ];
    assert!(!has_down(YukonRules::Russian, &same_suit_retreat));
    assert!(!has_down(YukonRules::Australian, &same_suit_retreat));
    assert!(has_down(YukonRules::Alaska, &same_suit_retreat));

    let unsafe_retreat = vec![
        pile(PileRef::Foundation(0), "", "AS 2S 3S"),
        pile(PileRef::Tableau(0), "", "4H"),
    ];
    assert!(has_down(YukonRules::Classic, &unsafe_retreat));
    assert!(has_down(YukonRules::Moosehide, &unsafe_retreat));

    let safe_retreat = vec![
        pile(PileRef::Foundation(0), "", "AC 2C"),
        pile(PileRef::Foundation(1), "", "AD 2D"),
        pile(PileRef::Foundation(2), "", "AH 2H"),
        pile(PileRef::Foundation(3), "", "AS 2S 3S"),
        pile(PileRef::Tableau(0), "", "4H"),
    ];
    assert!(!has_down(YukonRules::Classic, &safe_retreat));
    assert!(!has_down(YukonRules::Moosehide, &safe_retreat));

    let safe_alaska_king = vec![
        pile(PileRef::Foundation(0), "", &run_of('S', 1)),
        pile(PileRef::Tableau(0), "", "2C"),
    ];
    assert!(!has_down(YukonRules::Alaska, &safe_alaska_king));
}

#[test]
fn a_card_is_safe_exactly_when_the_other_foundations_are_high_enough() {
    for rules in FAMILY {
        let safe = |heights: [u8; SUITS], card| {
            let home = Foundations::from_piles(&foundations(heights)).unwrap();
            is_safe(rules.build(), &home, card)
        };
        for card in 0..DECK {
            let own = usize::from(suit(card));
            let Some(lowest) = lowest_safe_foundations(rules, own, rank(card)) else {
                let mut heights = [RANKS; SUITS];
                heights[own] = rank(card);
                assert!(!safe(heights, card), "{rules:?} {card}");
                continue;
            };
            assert!(safe(lowest, card), "{rules:?} {card} {lowest:?}");
            for other in (0..SUITS).filter(|&s| s != own && lowest[s] > 0) {
                let mut heights = lowest;
                heights[other] -= 1;
                assert!(!safe(heights, card), "{rules:?} {card} {heights:?}");
            }
        }
    }
}
