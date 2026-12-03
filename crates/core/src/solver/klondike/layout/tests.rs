use super::*;
use crate::game::{DrawCount, Variant, deal};
use crate::pile::{PileRef, PileSnapshot};
use crate::rng::SplitMix64;
use crate::solver::klondike;
use crate::solver::search::{Model, Outcome, Searched, run_stored};
use crate::solver::tests::{no_finish, pile, run_of, walk};
use std::cell::Cell;

const DRAWS: [DrawCount; 2] = [DrawCount::One, DrawCount::Three];
const SEEDS: u64 = 100;
const STEPS: usize = 120;
/// How often a walk takes the position it is in as the root of a new layout.
const STEPS_PER_ROOT: usize = 20;
/// A walk picks among this many of the best steps, or it would hardly ever clear a column.
const STEPS_TO_PICK_FROM: usize = 3;
const BUDGET: u64 = 100_000;
/// A draw-1 deal whose whole space is exhausted.
const UNWINNABLE_SEED: u64 = 20;

fn settled(draw: DrawCount, piles: &[PileSnapshot]) -> Position {
    let mut position = Position::from_piles(draw, piles).unwrap();
    position.settle(&mut Vec::new());
    position
}

fn dealt(draw: DrawCount, seed: u64) -> Position {
    settled(draw, &deal(Variant::Klondike(draw), seed).piles())
}

#[track_caller]
fn assert_comes_back(layout: &Layout, position: &Position) {
    let packed = layout.pack(position).unwrap();
    assert!(layout.unpack(packed).unwrap().same(position));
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
            let cards = &position.cols[column][..position.len[column]];
            self.empty_column |= cards.is_empty();
            self.king_on_an_emptied_column |= cards.first().is_some_and(|&first| {
                rank(first) == KING && first != root.cols[column][0] && position.hidden[column] == 0
            });
            self.two_on_a_three |= cards
                .windows(2)
                .skip(position.hidden[column])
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
            let mut rng = SplitMix64::new(seed);
            let root = dealt(draw, seed);
            let from_deal = Layout::of(&root).unwrap();
            let mut from_middle = Layout::of(&root).unwrap();
            let mut position = root.clone();
            for played in 1..=STEPS {
                let mut steps = Vec::new();
                position.steps(&mut steps);
                let choices = steps.len().min(STEPS_TO_PICK_FROM);
                let pick = usize::try_from(rng.below(u64::try_from(choices).unwrap())).unwrap();
                let Some(&step) = steps.get(pick) else {
                    break;
                };
                let before = position.found;
                position.apply(step, &mut Vec::new());
                shown.card_back_from_a_foundation |=
                    (0..SUITS).any(|suit| position.found[suit] < before[suit]);
                shown.add(&root, &position);
                assert_comes_back(&from_deal, &position);
                assert_comes_back(&from_middle, &position);
                if played % STEPS_PER_ROOT == 0 {
                    from_middle = Layout::of(&position).unwrap();
                }
            }
        }
        assert!(shown.all(), "{draw:?}");
    }
}

#[test]
fn every_position_of_a_random_game_is_a_root_and_so_are_its_children() {
    for draw in DRAWS {
        walk(Variant::Klondike(draw), |game, _, _| {
            let root = settled(draw, &game.piles());
            let layout = Layout::of(&root).unwrap();
            let mut steps = Vec::new();
            root.steps(&mut steps);
            for step in steps {
                let mut child = root.clone();
                child.apply(step, &mut Vec::new());
                assert_comes_back(&layout, &child);
            }
        });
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
            drawn.talon.draw(root.draw);
        }
        assert_eq!(root.hidden[COLUMNS - 1], 6);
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

#[test]
fn a_flipped_bit_anywhere_is_never_taken_for_a_position() {
    for draw in DRAWS {
        let root = dealt(draw, 3);
        let layout = Layout::of(&root).unwrap();
        let packed = layout.pack(&root).unwrap();
        for bit in 0..u128::BITS {
            assert!(
                layout.unpack(packed.with_flipped_bit(bit)).is_none(),
                "{bit}"
            );
        }
    }
}

#[test]
fn a_damaged_payload_with_a_right_check_is_refused_or_read_without_a_panic() {
    let mut rng = SplitMix64::new(4);
    let layout = Layout::of(&dealt(DrawCount::Three, 4)).unwrap();
    for _ in 0..100_000 {
        let mut writer = Writer::default();
        writer.put(64, rng.next_u64());
        let rest = PAYLOAD_BITS - 64;
        writer.put(rest, rng.next_u64() >> (64 - rest));
        assert!(layout.unpack(writer.seal(PAYLOAD_BITS).unwrap()).is_none());
    }
}

fn search(position: &Position) -> Searched {
    klondike::search(position, BUDGET, &no_finish)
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
        assert!(Layout::of(&position).is_none());
        assert!(matches!(search(&position).outcome, Outcome::Won(_)));

        let mut card_missing = home.clone();
        card_missing.push(pile(PileRef::Tableau(0), "", "KS"));
        let position = settled(draw, &card_missing);
        assert!(Layout::of(&position).is_none());
        assert!(matches!(search(&position).outcome, Outcome::Exhausted));
    }
}

/// Damages the word of one restored position.
struct Damaging {
    layout: Layout,
    restores_left: Cell<u32>,
}

impl Store<Position> for Damaging {
    type Kept = Packed;

    fn keep(&self, position: Position) -> Option<Packed> {
        self.layout.keep(position)
    }

    fn restore(&self, kept: &Packed) -> Option<Position> {
        let left = self.restores_left.get();
        self.restores_left.set(left.wrapping_sub(1));
        let kept = if left == 0 {
            kept.with_flipped_bit(0)
        } else {
            *kept
        };
        self.layout.restore(&kept)
    }
}

#[test]
fn a_damaged_position_ends_the_search_without_a_proof() {
    let root = dealt(DrawCount::One, UNWINNABLE_SEED);
    assert!(matches!(search(&root).outcome, Outcome::Exhausted));
    for restores_left in [0, 1, 50] {
        let damaging = |root: &Position| {
            Some(Damaging {
                layout: Layout::of(root)?,
                restores_left: Cell::new(restores_left),
            })
        };
        let searched = run_stored(&root, damaging, BUDGET, &no_finish);
        assert!(matches!(searched.outcome, Outcome::OutOfBudget));
        assert!(searched.nodes < BUDGET);
    }
}
