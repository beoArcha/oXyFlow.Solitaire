mod damage;

use super::*;
use crate::game::{DrawCount, GameOptions, StockPasses, Variant, deal, deal_with};
use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::face::KING;
use crate::solver_models::klondike;
use crate::solver_models::search::{Model, Outcome, Searched};
use crate::solver_models::tests::{CodecContract, NO_HOOKS, Picks, pile, run_of};
use std::collections::HashSet;
use std::mem::discriminant;

const DRAWS: [DrawCount; 2] = [DrawCount::One, DrawCount::Three];
const SEEDS: u64 = 100;
/// Picked among few of the best steps, or a walk would hardly ever clear a column.
const PICKS: Picks = Picks {
    steps: 120,
    choices: 3,
};
const BUDGET: u64 = 100_000;
/// A draw-1 deal whose whole space is exhausted.
const UNWINNABLE_SEED: u64 = 20;
const COMPARED_SEEDS: u64 = 8;
const COMPARED_BUDGET: u64 = 20_000;

fn settled(draw: DrawCount, piles: &[PileSnapshot]) -> Position {
    let mut position = Position::from_piles(draw, piles).unwrap();
    position.settle(&mut Vec::new());
    position
}

fn dealt(draw: DrawCount, seed: u64) -> Position {
    settled(draw, &deal(Variant::Klondike(draw), seed).piles())
}

fn settled_with(
    draw: DrawCount,
    piles: &[PileSnapshot],
    options: GameOptions,
    recycles_left: Option<u32>,
) -> Position {
    let mut position = Position::from_piles_with(draw, piles, options, recycles_left).unwrap();
    position.settle(&mut Vec::new());
    position
}

fn dealt_with(draw: DrawCount, seed: u64, options: GameOptions) -> Position {
    let game = deal_with(Variant::Klondike(draw), seed, options);
    let recycles = game.stock_status().and_then(|status| status.recycles_left);
    settled_with(draw, &game.piles(), options, recycles)
}

type LayoutOf<W> = fn(&Position) -> Option<Layout<W>>;

const CONTRACT: CodecContract<Position, LayoutOf<Word>> = CodecContract {
    codec_of: Layout::<Word>::of,
    same: Position::same,
};

const CONTRACT_192: CodecContract<Position, LayoutOf<Word192>> = CodecContract {
    codec_of: Layout::<Word192>::of,
    same: Position::same,
};

#[track_caller]
fn assert_comes_back(layout: &Layout, position: &Position) {
    CONTRACT.assert_comes_back(layout, position);
}

/// What the random positions have shown, so that a walk too tame to test a field is noticed.
#[derive(Default)]
struct Shown {
    empty_column: bool,
    king_on_an_emptied_column: bool,
    two_on_a_three: bool,
    card_back_from_a_foundation: bool,
}

impl Shown {
    fn add(&mut self, root: &Position, position: &Position) {
        for column in 0..COLUMNS {
            let cards = position.columns.cards(column);
            let hidden = usize::from(position.columns.hidden(column));
            self.empty_column |= cards.is_empty();
            self.king_on_an_emptied_column |= cards.first().is_some_and(|&first| {
                rank(first) == KING && first != root.columns.raw(column)[0] && hidden == 0
            });
            self.two_on_a_three |= cards
                .windows(2)
                .skip(hidden)
                .any(|pair| rank(pair[1]) == LOWEST_CHILD);
        }
    }

    fn all(&self) -> bool {
        self.empty_column
            && self.king_on_an_emptied_column
            && self.two_on_a_three
            && self.card_back_from_a_foundation
    }
}

#[test]
fn random_reachable_positions_come_back_from_a_dealt_and_a_mid_game_root() {
    for draw in DRAWS {
        let mut shown = Shown::default();
        for seed in 0..SEEDS {
            let root = dealt(draw, seed);
            CONTRACT.check_walk(&root, seed, PICKS, |before, after| {
                shown.card_back_from_a_foundation |= (0..SUITS).any(|suit| {
                    after.foundations.heights()[suit] < before.foundations.heights()[suit]
                });
                shown.add(&root, after);
            });
        }
        assert!(shown.all(), "{draw:?}");
    }
}

#[test]
fn every_position_of_a_random_game_is_a_root_and_so_are_its_children() {
    for draw in DRAWS {
        CONTRACT.check_random_games(Variant::Klondike(draw), |game| settled(draw, &game.piles()));
    }
}

/// The king of `king` with a run down to the two in the suits `king` and `other` in turn.
fn run_from_king(king: char, other: char) -> String {
    let (own, other) = (run_of(king, 2), run_of(other, 2));
    let (own, other): (Vec<&str>, Vec<&str>) =
        (own.split(' ').collect(), other.split(' ').collect());
    (0..own.len())
        .rev()
        .map(|at| if at % 2 == 1 { own[at] } else { other[at] })
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn the_largest_and_smallest_value_of_every_field_come_back() {
    for draw in DRAWS {
        let root = dealt(draw, 1);
        let layout = Layout::of(&root).unwrap();
        let mut drawn = root.clone();
        while drawn.talon.in_order().1 < TALON_CAPACITY {
            drawn.talon.draw_redeal(root.draw);
        }
        assert_eq!(root.columns.hidden(COLUMNS - 1), 6);
        assert_comes_back(&layout, &root);
        assert_comes_back(&layout, &drawn);

        let won: Vec<PileSnapshot> = (0..4_u8)
            .zip("CDHS".chars())
            .map(|(i, suit)| pile(PileRef::Foundation(i), "", &run_of(suit, 1)))
            .collect();
        assert_comes_back(&layout, &Position::from_piles(draw, &won).unwrap());

        for kings in [["CD", "DC", "HS", "SH"], ["CH", "HC", "DS", "SD"]] {
            let mut piles: Vec<PileSnapshot> = (0..4_u8)
                .zip(["AC", "AD", "AH", "AS"])
                .map(|(i, ace)| pile(PileRef::Foundation(i), "", ace))
                .collect();
            for (column, suits) in (3..).zip(kings) {
                let (king, other) = suits.split_at(1);
                let run = run_from_king(king.parse().unwrap(), other.parse().unwrap());
                piles.push(pile(PileRef::Tableau(column), "", &run));
            }
            assert_comes_back(&layout, &Position::from_piles(draw, &piles).unwrap());
        }
    }
}

fn search(position: &Position) -> Searched {
    klondike::search(position, BUDGET, NO_HOOKS)
}

#[test]
fn a_root_that_cannot_be_packed_is_still_solved() {
    let home = vec![
        pile(PileRef::Foundation(0), "", &run_of('C', 1)),
        pile(PileRef::Foundation(1), "", &run_of('D', 1)),
        pile(PileRef::Foundation(2), "", &run_of('H', 1)),
        pile(
            PileRef::Foundation(3),
            "",
            "AS 2S 3S 4S 5S 6S 7S 8S 9S 10S JS",
        ),
    ];
    for draw in DRAWS {
        let mut no_run = home.clone();
        no_run.push(pile(PileRef::Tableau(0), "", "QS KS"));
        let position = settled(draw, &no_run);
        assert!(Layout::<Word>::of(&position).is_none());
        assert!(matches!(search(&position).outcome, Outcome::Won(_)));

        let mut card_missing = home.clone();
        card_missing.push(pile(PileRef::Tableau(0), "", "KS"));
        let position = settled(draw, &card_missing);
        assert!(Layout::<Word>::of(&position).is_none());
        assert!(matches!(search(&position).outcome, Outcome::Exhausted(_)));
    }
}

#[test]
fn the_packed_and_the_whole_search_are_the_same_search() {
    let mut ends = HashSet::new();
    for draw in DRAWS {
        for seed in (0..COMPARED_SEEDS).chain([UNWINNABLE_SEED]) {
            let root = dealt(draw, seed);
            let context = format!("{draw:?} seed {seed}");
            let searched = CONTRACT.assert_same_best_first(&root, COMPARED_BUDGET, &context);
            ends.insert(discriminant(&searched.outcome));
        }
    }
    assert_eq!(ends.len(), 3, "a win, a proof and a spent budget");
}

#[test]
fn limited_passes_pack_into_128_bits_and_any_empty_uses_192_bits() {
    let passes_only = GameOptions {
        klondike_passes: StockPasses::Three,
        ..GameOptions::DEFAULT
    };
    let one_pass = GameOptions {
        klondike_passes: StockPasses::One,
        ..GameOptions::DEFAULT
    };
    let any_empty = GameOptions {
        klondike_any_empty: true,
        ..GameOptions::DEFAULT
    };
    let both = GameOptions {
        klondike_passes: StockPasses::Three,
        klondike_any_empty: true,
        ..GameOptions::DEFAULT
    };

    assert_eq!(
        Layout::<Word>::of(&dealt(DrawCount::One, 1))
            .unwrap()
            .payload_bits(),
        117
    );
    assert_eq!(
        Layout::<Word>::of(&dealt_with(DrawCount::One, 1, passes_only))
            .unwrap()
            .payload_bits(),
        119
    );
    assert_eq!(
        Layout::<Word>::of(&dealt_with(DrawCount::Three, 1, one_pass))
            .unwrap()
            .payload_bits(),
        119
    );
    assert!(Layout::<Word>::of(&dealt_with(DrawCount::One, 1, any_empty)).is_none());

    assert_eq!(
        Layout::<Word192>::of(&dealt_with(DrawCount::One, 1, any_empty))
            .unwrap()
            .payload_bits(),
        131
    );
    assert_eq!(
        Layout::<Word192>::of(&dealt_with(DrawCount::Three, 1, both))
            .unwrap()
            .payload_bits(),
        133
    );
    assert!(Layout::<Word192>::of(&dealt(DrawCount::One, 1)).is_none());

    for seed in 0..8_u64 {
        let context = format!("passes seed {seed}");
        let pos = dealt_with(DrawCount::Three, seed, passes_only);
        CONTRACT.assert_same_best_first(&pos, COMPARED_BUDGET, &context);
        let pos_192 = dealt_with(DrawCount::One, seed, both);
        CONTRACT_192.assert_same_best_first(&pos_192, COMPARED_BUDGET, &context);
    }
}

fn has_non_king_base(root: &Position, position: &Position) -> bool {
    (0..COLUMNS).any(|col| {
        let cards = position.columns.cards(col);
        cards.first().is_some_and(|&first| {
            position.columns.hidden(col) == 0
                && rank(first) != KING
                && cards.first() != root.columns.raw(col).first()
        })
    })
}

#[test]
fn non_king_on_an_emptied_column_round_trips_in_192_bits() {
    let options = GameOptions {
        klondike_any_empty: true,
        ..GameOptions::DEFAULT
    };
    let mut non_king_on_empty = false;
    for draw in DRAWS {
        for seed in 0..30 {
            let root = dealt_with(draw, seed, options);
            CONTRACT_192.check_walk(&root, seed, PICKS, |_, after| {
                non_king_on_empty |= has_non_king_base(&root, after);
            });
        }
    }
    assert!(
        non_king_on_empty,
        "walk never put a non-King onto an emptied column"
    );
}

#[test]
fn code_sizes_match_word_layout_contract() {
    assert_eq!(size_of::<Code>(), 16);
    assert_eq!(align_of::<Code>(), 8);
    assert_eq!(size_of::<Code192>(), 24);
    assert_eq!(align_of::<Code192>(), 8);
}

#[test]
#[ignore = "heavy: compares packed and whole searches on Klondike seeds 0-199 at full budget"]
fn seeds_0_to_199_match_whole_search_and_round_trip_every_position() {
    for draw in DRAWS {
        for seed in 0..200 {
            let context = format!("{draw:?} seed {seed}");
            CONTRACT.assert_same_best_first(&dealt(draw, seed), BUDGET, &context);
        }
    }
}
