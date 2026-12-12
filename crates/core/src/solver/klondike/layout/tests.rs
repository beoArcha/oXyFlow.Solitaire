mod damage;

use super::*;
use crate::game::{DrawCount, Variant, deal};
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot};
use crate::rng::SplitMix64;
use crate::solver::klondike;
use crate::solver::search::{Model, Outcome, Searched, run_best_first_whole, run_stored};
use crate::solver::tests::{NO_FINISH, pile, run_of, walk};
use std::collections::HashSet;
use std::mem::discriminant;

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

#[track_caller]
fn assert_comes_back(layout: &Layout, position: &Position) {
    let packed = layout.encode(position).unwrap();
    assert!(layout.decode(packed).unwrap().same(position));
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
                let mut steps = crate::solver::search::StepBuf::new();
                position.steps(&mut steps);
                let choices = steps.len().min(STEPS_TO_PICK_FROM);
                let pick = usize::try_from(rng.below(u64::try_from(choices).unwrap())).unwrap();
                let Some(step) = steps.get(pick) else {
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
            let mut steps = crate::solver::search::StepBuf::new();
            root.steps(&mut steps);
            for step in steps.iter() {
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

fn won_moves(outcome: &Outcome) -> Option<&[Move]> {
    match outcome {
        Outcome::Won(moves) => Some(moves),
        Outcome::Exhausted(_) | Outcome::OutOfBudget | Outcome::Stopped => None,
    }
}

fn search(position: &Position) -> Searched {
    klondike::search(position, BUDGET, NO_FINISH)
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
        assert!(matches!(search(&position).outcome, Outcome::Exhausted(_)));
    }
}

struct CheckingStore(Layout);

impl CheckingStore {
    fn of(root: &Position) -> Option<Self> {
        Layout::of(root).map(Self)
    }
}

impl Store<Position> for CheckingStore {
    type Kept = Code;

    fn keep(&self, position: Position) -> Option<Code> {
        let code = self.0.encode(&position)?;
        let restored = self.0.decode(code)?;
        assert!(restored.same(&position));
        Some(code)
    }

    fn restore(&self, kept: &Code) -> Option<Position> {
        self.0.decode(*kept)
    }
}

#[test]
fn the_packed_and_the_whole_search_are_the_same_search() {
    let mut ends = HashSet::new();
    for draw in DRAWS {
        for seed in (0..COMPARED_SEEDS).chain([UNWINNABLE_SEED]) {
            let root = dealt(draw, seed);
            assert!(Layout::of(&root).is_some(), "{draw:?} seed {seed}");
            let whole = run_best_first_whole(&root, COMPARED_BUDGET, NO_FINISH);
            let packed = run_stored(&root, CheckingStore::of, COMPARED_BUDGET, NO_FINISH);
            assert_eq!(packed.nodes, whole.nodes, "{draw:?} seed {seed}");
            assert_eq!(
                won_moves(&packed.outcome),
                won_moves(&whole.outcome),
                "{draw:?} seed {seed}"
            );
            let end = discriminant(&packed.outcome);
            assert_eq!(end, discriminant(&whole.outcome), "{draw:?} seed {seed}");
            ends.insert(end);
        }
    }
    assert_eq!(ends.len(), 3, "a win, a proof and a spent budget");
}

#[test]
#[ignore = "heavy: compares packed and whole searches on Klondike seeds 0-199 at full budget"]
fn seeds_0_to_199_match_whole_search_and_round_trip_every_position() {
    for draw in DRAWS {
        for seed in 0..200 {
            let root = dealt(draw, seed);
            assert!(Layout::of(&root).is_some(), "{draw:?} seed {seed}");
            let whole = run_best_first_whole(&root, BUDGET, NO_FINISH);
            let packed = run_stored(&root, CheckingStore::of, BUDGET, NO_FINISH);
            assert_eq!(packed.nodes, whole.nodes, "{draw:?} seed {seed}");
            assert_eq!(
                won_moves(&packed.outcome),
                won_moves(&whole.outcome),
                "{draw:?} seed {seed}"
            );
            assert_eq!(
                discriminant(&packed.outcome),
                discriminant(&whole.outcome),
                "{draw:?} seed {seed}"
            );
        }
    }
}
