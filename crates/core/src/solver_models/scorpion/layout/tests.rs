use super::*;
use crate::game::{ScorpionRules, Variant, deal};
use crate::pile::PileRef;
use crate::solver_models::face::{KING, NONE, rank};
use crate::solver_models::search::{Outcome, Strategy, run, run_stored};
use crate::solver_models::tests::{CodecContract, Faults, NO_HOOKS, Picks, pile};
use std::mem::{align_of, size_of};

const SEEDS: u64 = 40;
const PICKS: Picks = Picks {
    steps: 80,
    choices: 3,
};
const COMPARED_SEEDS: u64 = 4;
const COMPARED_BUDGET: u64 = 4_000;

const CONTRACT_CLASSIC: CodecContract<Position, fn(&Position) -> Option<ClassicLayout>> =
    CodecContract {
        codec_of: ClassicLayout::of,
        same: Position::same,
    };

const CONTRACT_WASP: CodecContract<Position, fn(&Position) -> Option<WaspLayout>> = CodecContract {
    codec_of: WaspLayout::of,
    same: Position::same,
};

const CONTRACT_MICE: CodecContract<Position, fn(&Position) -> Option<MiceLayout>> = CodecContract {
    codec_of: MiceLayout::of,
    same: Position::same,
};

fn dealt(rules: ScorpionRules, seed: u64) -> Position {
    Position::from_piles(rules, &deal(Variant::Scorpion(rules), seed).piles()).unwrap()
}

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

#[derive(Default)]
struct Shown {
    empty_column: bool,
    king_on_emptied: bool,
    stock_dealt: bool,
    reserve_played: bool,
    non_king_empty_wasp: bool,
}

impl Shown {
    fn observe(&mut self, root: &Position, before: &Position, after: &Position) {
        for column in 0..after.active_columns {
            let cards = after.columns.cards(column);
            self.empty_column |= cards.is_empty();
            if let Some(&first) = cards.first()
                && after.columns.hidden(column) == 0
                && root.columns.cards(column).first() != Some(&first)
            {
                self.king_on_emptied |= rank(first) == KING;
                self.non_king_empty_wasp |=
                    after.rules() == ScorpionRules::Wasp && rank(first) != KING;
            }
        }
        self.stock_dealt |= before.stock_len > 0 && after.stock_len == 0;
        self.reserve_played |= (0..after.reserve_count)
            .any(|slot| before.reserves[slot] != NONE && after.reserves[slot] == NONE);
    }
}

#[test]
fn word_and_node_sizes_match_128_bit_budget() {
    #[allow(dead_code, reason = "layout proof for 24-byte packed nodes")]
    struct Node<C>(C, u32, u16, u16);

    assert_eq!([size_of::<Code>(), align_of::<Code>()], [16, 8]);
    assert_eq!(size_of::<Node<Code>>(), 24);
    assert_eq!(ClassicLayout::PAYLOAD_BITS, 99);
    assert_eq!(WaspLayout::PAYLOAD_BITS, 113);
    assert_eq!(MiceLayout::PAYLOAD_BITS, 94);
}

#[test]
fn random_reachable_positions_come_back_from_dealt_and_mid_game_roots() {
    let mut shown = Shown::default();
    for seed in 0..SEEDS {
        let classic = dealt(ScorpionRules::Classic, seed);
        CONTRACT_CLASSIC.check_walk(&classic, seed, PICKS, |before, after| {
            shown.observe(&classic, before, after);
        });
        let wasp = dealt(ScorpionRules::Wasp, seed);
        CONTRACT_WASP.check_walk(&wasp, seed, PICKS, |before, after| {
            shown.observe(&wasp, before, after);
        });
        let mice = dealt(ScorpionRules::ThreeBlindMice, seed);
        CONTRACT_MICE.check_walk(&mice, seed, PICKS, |before, after| {
            shown.observe(&mice, before, after);
        });
    }
    assert!(shown.empty_column);
    assert!(shown.king_on_emptied);
    assert!(shown.stock_dealt);
    assert!(shown.reserve_played);
    assert!(shown.non_king_empty_wasp);
}

#[test]
fn every_position_of_a_random_game_is_a_root_and_so_are_its_children() {
    CONTRACT_CLASSIC.check_random_games(Variant::Scorpion(ScorpionRules::Classic), |game| {
        Position::from_piles(ScorpionRules::Classic, &game.piles()).unwrap()
    });
    CONTRACT_WASP.check_random_games(Variant::Scorpion(ScorpionRules::Wasp), |game| {
        Position::from_piles(ScorpionRules::Wasp, &game.piles()).unwrap()
    });
    CONTRACT_MICE.check_random_games(Variant::Scorpion(ScorpionRules::ThreeBlindMice), |game| {
        Position::from_piles(ScorpionRules::ThreeBlindMice, &game.piles()).unwrap()
    });
}

#[test]
fn stock_card_dealt_onto_empty_column_round_trips_in_classic() {
    let won_three = vec![
        pile(PileRef::Foundation(0), "", &king_down('C')),
        pile(PileRef::Foundation(1), "", &king_down('D')),
        pile(PileRef::Foundation(2), "", &king_down('H')),
    ];
    let mut piles = won_three;
    piles.push(pile(PileRef::Tableau(0), "", ""));
    piles.push(pile(PileRef::Tableau(1), "", "KS QS JS 10S 9S"));
    piles.push(pile(PileRef::Tableau(2), "", "8S 7S 6S 5S 4S"));
    piles.push(pile(PileRef::Stock, "AS 2S 3S", ""));
    let root = Position::from_piles(ScorpionRules::Classic, &piles).unwrap();
    let layout = ClassicLayout::of(&root).unwrap();
    let mut after_deal = root.clone();
    after_deal.apply_with(
        crate::solver_models::scorpion::Step::Deal,
        &mut crate::solver_models::search::NoMoves,
    );
    CONTRACT_CLASSIC.assert_comes_back(&layout, &after_deal);
}

#[test]
fn every_single_flipped_bit_is_rejected() {
    let classic = dealt(ScorpionRules::Classic, 3);
    CONTRACT_CLASSIC.refuses_flipped_bits(
        &ClassicLayout::of(&classic).unwrap(),
        &classic,
        128,
        Code::with_flipped_bit,
    );
    let wasp = dealt(ScorpionRules::Wasp, 3);
    CONTRACT_WASP.refuses_flipped_bits(
        &WaspLayout::of(&wasp).unwrap(),
        &wasp,
        128,
        Code::with_flipped_bit,
    );
    let mice = dealt(ScorpionRules::ThreeBlindMice, 3);
    CONTRACT_MICE.refuses_flipped_bits(
        &MiceLayout::of(&mice).unwrap(),
        &mice,
        128,
        Code::with_flipped_bit,
    );
}

#[test]
fn codec_faults_end_the_search_as_unknown_never_as_a_proof() {
    let faults = Faults {
        damage: |code: &Code| code.with_flipped_bit(0),
        restores: &[0, 1, 4],
        keeps: &[0, 1, 4],
    };
    let classic = dealt(ScorpionRules::Classic, 0);
    CONTRACT_CLASSIC.check_faults(&classic, &faults, |faulty| {
        run_stored(&classic, |_| Some(faulty), 100_000, NO_HOOKS)
    });
    let mice = dealt(ScorpionRules::ThreeBlindMice, 3);
    CONTRACT_MICE.check_faults(&mice, &faults, |faulty| {
        run_stored(&mice, |_| Some(faulty), 100_000, NO_HOOKS)
    });
}

#[test]
fn unpacked_roots_fall_back_to_whole_positions_cleanly() {
    let partial = vec![
        pile(PileRef::Tableau(0), "", "AS 2S"),
        pile(PileRef::Tableau(1), "", "KS"),
    ];
    for rules in [
        ScorpionRules::Classic,
        ScorpionRules::Wasp,
        ScorpionRules::ThreeBlindMice,
    ] {
        let root = Position::from_piles(rules, &partial).unwrap();
        assert!(ClassicLayout::of(&root).is_none());
        assert!(WaspLayout::of(&root).is_none());
        assert!(MiceLayout::of(&root).is_none());
        let searched = run(Strategy::BestFirst, &root, 500, NO_HOOKS);
        assert!(
            matches!(searched.outcome, Outcome::Exhausted(_)),
            "{rules:?}"
        );
    }
}

#[test]
fn packed_best_first_matches_whole_positions() {
    for seed in 0..COMPARED_SEEDS {
        let classic = dealt(ScorpionRules::Classic, seed);
        CONTRACT_CLASSIC.assert_same_best_first(
            &classic,
            COMPARED_BUDGET,
            &format!("Classic seed {seed}"),
        );
        let wasp = dealt(ScorpionRules::Wasp, seed);
        CONTRACT_WASP.assert_same_best_first(&wasp, COMPARED_BUDGET, &format!("Wasp seed {seed}"));
        let mice = dealt(ScorpionRules::ThreeBlindMice, seed);
        CONTRACT_MICE.assert_same_best_first(&mice, COMPARED_BUDGET, &format!("Mice seed {seed}"));
    }
}
