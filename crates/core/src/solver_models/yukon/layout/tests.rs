use super::*;
use crate::game::{Variant, YukonRules, deal};
use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::board::SUITS;
use crate::solver_models::face::{self, KING, RANKS, rank};
use crate::solver_models::search::{
    Model, Outcome, Strategy, run, run_best_first_table, run_best_first_whole, run_stored,
};
use crate::solver_models::tests::{
    CodecContract, Faults, NO_HOOKS, Picks, assert_same_search, pile, run_of,
};
use std::mem::{align_of, size_of};

const SEEDS: u64 = 40;
const PICKS: Picks = Picks {
    steps: 100,
    choices: 3,
};
const COMPARED_SEEDS: u64 = 4;
const COMPARED_BUDGET: u64 = 5_000;

const CONTRACT_128_NO_TALON: CodecContract<Position, fn(&Position) -> Option<Layout128<false>>> =
    CodecContract {
        codec_of: Layout128::<false>::of,
        same: Position::same,
    };

const CONTRACT_128_TALON: CodecContract<Position, fn(&Position) -> Option<Layout128<true>>> =
    CodecContract {
        codec_of: Layout128::<true>::of,
        same: Position::same,
    };

const CONTRACT_192: CodecContract<Position, fn(&Position) -> Option<Layout192>> = CodecContract {
    codec_of: Layout192::of,
    same: Position::same,
};

fn settled(rules: YukonRules, piles: &[PileSnapshot]) -> Position {
    let mut position = Position::from_piles(rules, piles).unwrap();
    position.settle(&mut Vec::new());
    position
}

fn dealt(rules: YukonRules, seed: u64) -> Position {
    settled(rules, &deal(Variant::Yukon(rules), seed).piles())
}

#[derive(Default)]
struct Shown {
    empty_column: bool,
    king_on_emptied: bool,
    talon_drawn: bool,
    talon_waste_played: bool,
    king_on_queen_alaska: bool,
}

impl Shown {
    fn observe(&mut self, root: &Position, before: &Position, after: &Position) {
        for column in 0..COLUMNS {
            let cards = after.columns.cards(column);
            self.empty_column |= cards.is_empty();
            self.king_on_emptied |= cards.first().is_some_and(|&first| {
                after.columns.hidden(column) == 0
                    && rank(first) == KING
                    && root.columns.cards(column).first() != Some(&first)
            });
            if after.build() == BuildRule::UpOrDownSameSuit {
                self.king_on_queen_alaska |= cards
                    .windows(2)
                    .any(|pair| rank(pair[0]) == KING - 1 && rank(pair[1]) == KING);
            }
        }
        self.talon_drawn |= after.talon.stock().len() < before.talon.stock().len();
        self.talon_waste_played |= after.talon.waste().len() + after.talon.stock().len()
            < before.talon.waste().len() + before.talon.stock().len();
    }
}

#[test]
fn parent_and_child_tables_match_fits_for_every_build_rule() {
    let rules = [
        BuildRule::DownAlternating,
        BuildRule::DownSameSuit,
        BuildRule::UpOrDownSameSuit,
        BuildRule::DownOtherSuit,
    ];
    for build in rules {
        for upper in 0..52_u8 {
            let children = build_children(build, upper);
            for lower in 0..52_u8 {
                let fits = face::fits(build, upper, lower);
                assert_eq!(
                    build_parents(build, lower).contains(&upper),
                    fits,
                    "{build:?} parent {upper} for {lower}"
                );
                assert_eq!(
                    children.contains(&lower),
                    fits,
                    "{build:?} child {lower} for {upper}"
                );
            }
        }
    }
}

#[test]
fn word_and_node_sizes_match_t70_budget() {
    #[allow(dead_code, reason = "layout check for T-70 section 2 node sizes")]
    struct Node<C>(C, u32, u16, u16);

    assert_eq!([size_of::<Code128>(), align_of::<Code128>()], [16, 8]);
    assert_eq!(size_of::<Node<Code128>>(), 24);
    assert_eq!([size_of::<Code192>(), align_of::<Code192>()], [24, 8]);
    assert_eq!(size_of::<Node<Code192>>(), 32);
    assert_eq!(Layout128::<false>::PAYLOAD_BITS, 92);
    assert_eq!(Layout128::<true>::PAYLOAD_BITS, 121);
    assert_eq!(Layout192::PAYLOAD_BITS, 148);
}

#[test]
fn random_reachable_positions_come_back_from_dealt_and_mid_game_roots() {
    let mut shown = Shown::default();
    for seed in 0..SEEDS {
        let russian = dealt(YukonRules::Russian, seed);
        CONTRACT_128_NO_TALON.check_walk(&russian, seed, PICKS, |before, after| {
            shown.observe(&russian, before, after);
        });
        let australian = dealt(YukonRules::Australian, seed);
        CONTRACT_128_TALON.check_walk(&australian, seed, PICKS, |before, after| {
            shown.observe(&australian, before, after);
        });
        for rules in [
            YukonRules::Classic,
            YukonRules::Alaska,
            YukonRules::Moosehide,
        ] {
            let root = dealt(rules, seed);
            CONTRACT_192.check_walk(&root, seed, PICKS, |before, after| {
                shown.observe(&root, before, after);
            });
        }
    }
    assert!(shown.empty_column);
    assert!(shown.king_on_emptied);
    assert!(shown.talon_drawn);
    assert!(shown.talon_waste_played);
    assert!(shown.king_on_queen_alaska);
}

#[test]
fn every_position_of_a_random_game_is_a_root_and_so_are_its_children() {
    CONTRACT_128_NO_TALON.check_random_games(Variant::Yukon(YukonRules::Russian), |game| {
        settled(YukonRules::Russian, &game.piles())
    });
    CONTRACT_128_TALON.check_random_games(Variant::Yukon(YukonRules::Australian), |game| {
        settled(YukonRules::Australian, &game.piles())
    });
    for rules in [
        YukonRules::Classic,
        YukonRules::Alaska,
        YukonRules::Moosehide,
    ] {
        CONTRACT_192
            .check_random_games(Variant::Yukon(rules), |game| settled(rules, &game.piles()));
    }
}

#[test]
fn extreme_field_values_round_trip_for_every_layout() {
    let won: Vec<PileSnapshot> = (0..SUITS as u8)
        .zip("CDHS".chars())
        .map(|(slot, suit)| pile(PileRef::Foundation(slot), "", &run_of(suit, 1)))
        .collect();

    let russian_root = dealt(YukonRules::Russian, 1);
    let russian_layout = Layout128::<false>::of(&russian_root).unwrap();
    assert_eq!(russian_root.columns.hidden(COLUMNS - 1), 6);
    CONTRACT_128_NO_TALON.assert_comes_back(&russian_layout, &russian_root);
    CONTRACT_128_NO_TALON.assert_comes_back(
        &russian_layout,
        &Position::from_piles(YukonRules::Russian, &won).unwrap(),
    );

    let australian_root = dealt(YukonRules::Australian, 1);
    let australian_layout = Layout128::<true>::of(&australian_root).unwrap();
    let mut all_drawn = australian_root.clone();
    while !all_drawn.talon.stock().is_empty() {
        all_drawn.talon.draw();
    }
    CONTRACT_128_TALON.assert_comes_back(&australian_layout, &australian_root);
    CONTRACT_128_TALON.assert_comes_back(&australian_layout, &all_drawn);
    CONTRACT_128_TALON.assert_comes_back(
        &australian_layout,
        &Position::from_piles(YukonRules::Australian, &won).unwrap(),
    );

    for rules in [
        YukonRules::Classic,
        YukonRules::Alaska,
        YukonRules::Moosehide,
    ] {
        let root = dealt(rules, 1);
        let layout = Layout192::of(&root).unwrap();
        CONTRACT_192.assert_comes_back(&layout, &root);
        CONTRACT_192.assert_comes_back(&layout, &Position::from_piles(rules, &won).unwrap());
    }
}

#[test]
fn every_single_flipped_bit_is_rejected() {
    let russian = dealt(YukonRules::Russian, 3);
    CONTRACT_128_NO_TALON.refuses_flipped_bits(
        &Layout128::<false>::of(&russian).unwrap(),
        &russian,
        128,
        Code128::with_flipped_bit,
    );

    let australian = dealt(YukonRules::Australian, 3);
    CONTRACT_128_TALON.refuses_flipped_bits(
        &Layout128::<true>::of(&australian).unwrap(),
        &australian,
        128,
        Code128::with_flipped_bit,
    );

    for rules in [
        YukonRules::Classic,
        YukonRules::Alaska,
        YukonRules::Moosehide,
    ] {
        let root = dealt(rules, 3);
        CONTRACT_192.refuses_flipped_bits(
            &Layout192::of(&root).unwrap(),
            &root,
            192,
            Code192::with_flipped_bit,
        );
    }
}

#[test]
fn codec_faults_end_the_search_as_unknown_never_as_a_proof() {
    let faults_128 = Faults {
        damage: |code: &Code128| code.with_flipped_bit(0),
        restores: &[0, 1, 4],
        keeps: &[0, 1, 4],
    };
    let faults_192 = Faults {
        damage: |code: &Code192| code.with_flipped_bit(0),
        restores: &[0, 1, 4],
        keeps: &[0, 1, 4],
    };

    let russian = dealt(YukonRules::Russian, 12);
    CONTRACT_128_NO_TALON.check_faults(&russian, &faults_128, |faulty| {
        run_stored(&russian, |_| Some(faulty), 20_000, NO_HOOKS)
    });

    let australian = dealt(YukonRules::Australian, 42);
    CONTRACT_128_TALON.check_faults(&australian, &faults_128, |faulty| {
        run_stored(&australian, |_| Some(faulty), 20_000, NO_HOOKS)
    });

    let classic = dealt(YukonRules::Classic, 24);
    CONTRACT_192.check_faults(&classic, &faults_192, |faulty| {
        run_stored(&classic, |_| Some(faulty), 20_000, NO_HOOKS)
    });
}

#[test]
fn unpacked_roots_fall_back_to_whole_positions_cleanly() {
    let missing_card = vec![
        pile(PileRef::Tableau(0), "", "AS 2S"),
        pile(PileRef::Tableau(1), "", "KS"),
    ];
    for rules in [
        YukonRules::Classic,
        YukonRules::Russian,
        YukonRules::Alaska,
        YukonRules::Moosehide,
        YukonRules::Australian,
    ] {
        let root = Position::from_piles(rules, &missing_card).unwrap();
        assert!(Layout128::<false>::of(&root).is_none());
        assert!(Layout128::<true>::of(&root).is_none());
        assert!(Layout192::of(&root).is_none());
        let searched = run(Strategy::BestFirst, &root, 1_000, NO_HOOKS);
        assert!(
            matches!(searched.outcome, Outcome::Exhausted(_)),
            "{rules:?}"
        );
    }

    let deep_hidden = vec![
        pile(PileRef::Foundation(0), "", &run_of('C', 1)),
        pile(PileRef::Foundation(1), "", &run_of('D', 1)),
        pile(PileRef::Foundation(2), "", &run_of('H', 1)),
        pile(
            PileRef::Tableau(0),
            "AS 2S 3S 4S 5S 6S 7S",
            "8S 9S 10S JS QS KS",
        ),
    ];
    let root = Position::from_piles(YukonRules::Russian, &deep_hidden).unwrap();
    assert_eq!(root.columns.hidden(0), 7);
    assert!(Layout128::<false>::of(&root).is_none());
    let searched = run(Strategy::BestFirst, &root, 1_000, NO_HOOKS);
    assert!(matches!(searched.outcome, Outcome::Won(_)));
}

#[test]
fn packed_and_table_best_first_searches_match_whole_positions() {
    for seed in 0..COMPARED_SEEDS {
        let russian = dealt(YukonRules::Russian, seed);
        CONTRACT_128_NO_TALON.assert_same_best_first(
            &russian,
            COMPARED_BUDGET,
            &format!("Russian seed {seed}"),
        );

        let australian = dealt(YukonRules::Australian, seed);
        CONTRACT_128_TALON.assert_same_best_first(
            &australian,
            COMPARED_BUDGET,
            &format!("Australian seed {seed}"),
        );
        let whole = run_best_first_whole(&australian, COMPARED_BUDGET, NO_HOOKS);
        let tabled = run_best_first_table(&australian, COMPARED_BUDGET, NO_HOOKS);
        assert_same_search(&tabled, &whole, &format!("Australian table seed {seed}"));

        for rules in [
            YukonRules::Classic,
            YukonRules::Alaska,
            YukonRules::Moosehide,
        ] {
            let root = dealt(rules, seed);
            CONTRACT_192.assert_same_best_first(
                &root,
                COMPARED_BUDGET,
                &format!("{rules:?} seed {seed}"),
            );
        }
    }
}

#[test]
fn full_suit_ranks_constant_matches_deck() {
    assert_eq!(SUITS * usize::from(RANKS), root::DECK);
}
