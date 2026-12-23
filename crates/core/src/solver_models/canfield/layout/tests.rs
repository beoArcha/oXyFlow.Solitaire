use super::*;
use crate::game::{Variant, deal, deal_with};
use crate::solver_models::canfield::tests::{RULES, read};
use crate::solver_models::search::run_stored;
use crate::solver_models::tests::{CodecContract, Faults, NO_HOOKS, Picks};
use std::mem::{align_of, size_of};

const SEEDS: u64 = 40;
const PICKS: Picks = Picks {
    steps: 80,
    choices: 3,
};
const COMPARED_SEEDS: u64 = 4;
const COMPARED_BUDGET: u64 = 4_000;
/// A deal of the default rules that a short search proves lost.
const SHORT_LOST_DEAL: u64 = 17;

const CONTRACT: CodecContract<Position, fn(&Position) -> Option<Layout>> = CodecContract {
    codec_of: Layout::of,
    same: Position::same,
};

fn dealt(options: crate::game::GameOptions, seed: u64) -> Position {
    read(
        deal_with(Variant::Canfield, seed, options).as_ref(),
        options,
    )
}

/// What came up in the walks, so that they are known to reach the limits of the fields.
#[derive(Default)]
struct Shown {
    empty_column: bool,
    empty_reserve: bool,
    round_the_corner: bool,
    straight: bool,
    crosswise: bool,
}

impl Shown {
    fn observe(&mut self, position: &Position) {
        self.empty_reserve |= position.reserve_len == 0;
        for column in 0..COLUMNS {
            let cards = position.columns.cards(column);
            self.empty_column |= cards.is_empty();
            for pair in cards.windows(2) {
                self.round_the_corner |= rank(pair[0]) == 0;
                let crosswise = in_second_half(pair[0]) != in_second_half(pair[1]);
                self.crosswise |= crosswise;
                self.straight |= !crosswise;
            }
        }
    }
}

#[test]
fn a_node_takes_24_bytes_and_18_bits_are_left_for_the_check() {
    #[allow(dead_code, reason = "layout proof for 24-byte packed nodes")]
    struct Node<C>(C, u32, u16, u16);

    assert_eq!([size_of::<Code>(), align_of::<Code>()], [16, 8]);
    assert_eq!(size_of::<Node<Code>>(), 24);
    assert_eq!(PAYLOAD_BITS, 110);
}

#[test]
fn random_reachable_positions_come_back_from_dealt_and_mid_game_roots() {
    let mut shown = Shown::default();
    for options in RULES {
        for seed in 0..SEEDS {
            let root = dealt(options, seed);
            CONTRACT.check_walk(&root, seed, PICKS, |_, after| shown.observe(after));
        }
    }
    assert!(shown.empty_column && shown.empty_reserve);
    assert!(shown.round_the_corner && shown.straight && shown.crosswise);
}

#[test]
fn every_position_of_a_random_game_is_a_root_and_so_are_its_children() {
    CONTRACT.check_random_games(Variant::Canfield, |game| {
        read(game, crate::game::GameOptions::DEFAULT)
    });
}

#[test]
fn every_single_flipped_bit_is_rejected() {
    let root = dealt(RULES[0], 3);
    let layout = Layout::of(&root).unwrap();
    CONTRACT.refuses_flipped_bits(&layout, &root, 128, Code::with_flipped_bit);
}

#[test]
fn a_position_of_other_rules_or_another_deal_has_no_code() {
    let root = dealt(RULES[0], 3);
    let layout = Layout::of(&root).unwrap();
    assert!(layout.encode(&root).is_some());
    for options in &RULES[1..] {
        assert!(layout.encode(&dealt(*options, 3)).is_none());
    }
    assert!(layout.encode(&dealt(RULES[0], 4)).is_none());
}

#[test]
fn codec_faults_end_the_search_as_unknown_never_as_a_proof() {
    let faults = Faults {
        damage: |code: &Code| code.with_flipped_bit(0),
        restores: &[0, 1, 4],
        keeps: &[0, 1, 4],
    };
    let game = deal(Variant::Canfield, SHORT_LOST_DEAL);
    let root = read(game.as_ref(), RULES[0]);
    CONTRACT.check_faults(&root, &faults, |faulty| {
        run_stored(&root, |_| Some(faulty), 100_000, NO_HOOKS)
    });
}

#[test]
fn packed_best_first_matches_whole_positions() {
    for options in RULES {
        for seed in 0..COMPARED_SEEDS {
            let root = dealt(options, seed);
            let context = format!("{options:?} seed {seed}");
            CONTRACT.assert_same_best_first(&root, COMPARED_BUDGET, &context);
        }
    }
}
