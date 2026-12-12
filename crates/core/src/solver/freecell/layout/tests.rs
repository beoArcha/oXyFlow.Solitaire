mod damage;

use super::*;
use crate::game::{FreeCellCells, FreeCellRules, GameOptions, Variant, deal_with};
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot};
use crate::rng::SplitMix64;
use crate::solver::DEFAULT_FREECELL_NODES;
use crate::solver::face::rank;
use crate::solver::freecell::layout::tables::{LOWEST_CHILD, fits_tail};
use crate::solver::search::{
    Model, Outcome, Searched, Strategy, run, run_best_first_whole, run_stored,
};
use crate::solver::tests::{NO_FINISH, pile, run_of, walk};
use std::collections::HashSet;
use std::mem::discriminant;

const SEEDS: u64 = 100;
const STEPS: usize = 120;
/// How often a walk takes the position it is in as the root of a new layout.
const STEPS_PER_ROOT: usize = 20;
const STEPS_TO_PICK_FROM: usize = 4;
const COMPARED_SEEDS: u64 = 10;
const COMPARED_BUDGET: u64 = 20_000;
const SHORT_BUDGET: u64 = 100;
const FULL_SEEDS: u64 = 200;

fn settled(rules: FreeCellRules, cells: usize, piles: &[PileSnapshot]) -> Position {
    let mut position = Position::from_piles(rules, cells, piles).unwrap();
    position.settle(&mut Vec::new());
    position
}

fn dealt(seed: u64) -> Position {
    dealt_with(FreeCellRules::Classic, FreeCellCells::Four.count(), seed)
}

fn dealt_with(rules: FreeCellRules, cells: usize, seed: u64) -> Position {
    let options = match FreeCellCells::from_count(cells) {
        Some(freecell_cells) => GameOptions {
            freecell_cells,
            ..GameOptions::DEFAULT
        },
        None => GameOptions::DEFAULT,
    };
    settled(
        rules,
        cells,
        &deal_with(Variant::FreeCell(rules), seed, options).piles(),
    )
}

#[track_caller]
fn assert_comes_back<
    const ACTIVE_COLUMNS: usize,
    const ACTIVE_CELLS: usize,
    const PARENT_BITS: u32,
>(
    layout: &Layout<ACTIVE_COLUMNS, ACTIVE_CELLS, PARENT_BITS>,
    position: &Position,
) {
    let packed = layout.encode(position).unwrap();
    assert!(layout.decode(packed).unwrap().same(position));
}

/// Wraps [`ClassicLayout`] to assert that every kept position round-trips unchanged during search.
struct CheckingStore(ClassicLayout);

impl CheckingStore {
    fn of(root: &Position) -> Option<Self> {
        ClassicLayout::of(root).map(Self)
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

/// What the random positions have shown, so a walk too tame to test a field is noticed.
#[derive(Default)]
struct Shown {
    empty_column: bool,
    non_ace_base_on_emptied_column: bool,
    full_cell: bool,
    all_four_cells_full: bool,
    two_on_a_three: bool,
}

impl Shown {
    fn add(&mut self, root: &Position, position: &Position) {
        let filled = position.cells.iter().filter(|&&c| c != NONE).count();
        self.full_cell |= filled > 0;
        self.all_four_cells_full |= filled == 4;
        for column in 0..position.column_count {
            let cards = &position.cols[column][..position.len[column]];
            self.empty_column |= cards.is_empty();
            self.non_ace_base_on_emptied_column |= cards
                .first()
                .is_some_and(|&first| first != root.cols[column][0]);
            self.two_on_a_three |= cards
                .windows(2)
                .any(|pair| fits_tail(pair[0], pair[1]) && rank(pair[1]) == LOWEST_CHILD);
        }
    }

    fn all(&self) -> bool {
        self.empty_column
            && self.non_ace_base_on_emptied_column
            && self.full_cell
            && self.all_four_cells_full
            && self.two_on_a_three
    }
}

#[test]
fn random_reachable_positions_come_back_from_a_dealt_and_a_mid_game_root() {
    let mut shown = Shown::default();
    for seed in 0..SEEDS {
        let mut rng = SplitMix64::new(seed);
        let root = dealt(seed);
        let from_deal = ClassicLayout::of(&root).unwrap();
        let mut from_middle = ClassicLayout::of(&root).unwrap();
        let mut position = root.clone();
        for played in 1..=STEPS {
            let mut steps = crate::solver::search::StepBuf::new();
            position.steps(&mut steps);
            let choices = steps.len().min(STEPS_TO_PICK_FROM);
            let pick = usize::try_from(rng.below(u64::try_from(choices).unwrap())).unwrap();
            let Some(step) = steps.get(pick) else {
                break;
            };
            position.apply(step, &mut Vec::new());
            shown.add(&root, &position);
            assert_comes_back(&from_deal, &position);
            assert_comes_back(&from_middle, &position);
            if played % STEPS_PER_ROOT == 0 {
                from_middle = ClassicLayout::of(&position).unwrap();
            }
        }
    }
    assert!(shown.all());
}

#[test]
fn every_position_of_a_random_game_is_a_root_and_so_are_its_children() {
    walk(Variant::FreeCell(FreeCellRules::Classic), |game, _, _| {
        let root = settled(
            FreeCellRules::Classic,
            FreeCellCells::Four.count(),
            &game.piles(),
        );
        let layout = ClassicLayout::of(&root).unwrap();
        let mut steps = crate::solver::search::StepBuf::new();
        root.steps(&mut steps);
        for step in steps.iter() {
            let mut child = root.clone();
            child.apply(step, &mut Vec::new());
            assert_comes_back(&layout, &child);
        }
    });
}

fn check_variant_round_trips<
    const ACTIVE_COLUMNS: usize,
    const ACTIVE_CELLS: usize,
    const PARENT_BITS: u32,
>(
    rules: FreeCellRules,
    cells: usize,
) {
    for seed in 0..8 {
        let root = dealt_with(rules, cells, seed);
        let layout = Layout::<ACTIVE_COLUMNS, ACTIVE_CELLS, PARENT_BITS>::of(&root).unwrap();
        let mut position = root.clone();
        let mut rng = SplitMix64::new(seed + 100);
        for _ in 0..30 {
            let mut steps = crate::solver::search::StepBuf::new();
            position.steps(&mut steps);
            if steps.is_empty() {
                break;
            }
            let pick = usize::try_from(rng.below(u64::try_from(steps.len()).unwrap())).unwrap();
            position.apply(steps.get(pick).unwrap(), &mut Vec::new());
            assert_comes_back(&layout, &position);
        }
    }
}

#[test]
fn positions_round_trip_for_one_to_four_cells_and_both_rules() {
    check_variant_round_trips::<8, 1, 44>(FreeCellRules::Classic, 1);
    check_variant_round_trips::<8, 2, 44>(FreeCellRules::Classic, 2);
    check_variant_round_trips::<8, 3, 44>(FreeCellRules::Classic, 3);
    check_variant_round_trips::<8, 4, 44>(FreeCellRules::Classic, 4);
    check_variant_round_trips::<8, 1, 0>(FreeCellRules::BakersGame, 1);
    check_variant_round_trips::<8, 2, 0>(FreeCellRules::BakersGame, 2);
    check_variant_round_trips::<8, 3, 0>(FreeCellRules::BakersGame, 3);
    check_variant_round_trips::<8, 4, 0>(FreeCellRules::BakersGame, 4);
    check_variant_round_trips::<8, 8, 0>(FreeCellRules::EightOff, 8);
    check_variant_round_trips::<10, 4, 0>(FreeCellRules::SeahavenTowers, 4);
    assert_eq!(Layout::<8, 8, 0>::PAYLOAD_BITS, 112);
    assert_eq!(Layout::<10, 4, 0>::PAYLOAD_BITS, 100);
}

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
    let root = dealt(1);
    let layout = ClassicLayout::of(&root).unwrap();
    assert_eq!(ClassicLayout::PAYLOAD_BITS, 132);
    assert_comes_back(&layout, &root);

    let won: Vec<PileSnapshot> = (0..4_u8)
        .zip("CDHS".chars())
        .map(|(i, suit)| pile(PileRef::Foundation(i), "", &run_of(suit, 1)))
        .collect();
    assert_comes_back(
        &layout,
        &Position::from_piles(FreeCellRules::Classic, FreeCellCells::Four.count(), &won).unwrap(),
    );

    for kings in [["CD", "DC", "HS", "SH"], ["CH", "HC", "DS", "SD"]] {
        let mut piles: Vec<PileSnapshot> = (0..4_u8)
            .zip(["AC", "AD", "AH", "AS"])
            .map(|(i, ace)| pile(PileRef::Foundation(i), "", ace))
            .collect();
        for (column, suits) in (4..).zip(kings) {
            let (king, other) = suits.split_at(1);
            let run = run_from_king(king.parse().unwrap(), other.parse().unwrap());
            piles.push(pile(PileRef::Tableau(column), "", &run));
        }
        assert_comes_back(
            &layout,
            &Position::from_piles(FreeCellRules::Classic, FreeCellCells::Four.count(), &piles)
                .unwrap(),
        );
    }

    let long_tail = format!("5C 9C 4C 8C {}", run_from_king('S', 'H'));
    let long_piles = vec![
        pile(PileRef::Foundation(0), "", "AC 2C 3C"),
        pile(PileRef::Foundation(1), "", &run_of('D', 1)),
        pile(PileRef::Foundation(2), "", "AH"),
        pile(PileRef::Foundation(3), "", "AS"),
        pile(PileRef::Tableau(0), "", &long_tail),
        pile(PileRef::Tableau(1), "", "6C 7C 10C JC QC KC"),
        pile(PileRef::Tableau(2), "", "4S 2S KH JH 9H 7H 5H 3H"),
        pile(PileRef::Cell(0), "", "QS"),
        pile(PileRef::Cell(1), "", "10S"),
        pile(PileRef::Cell(2), "", "8S"),
        pile(PileRef::Cell(3), "", "6S"),
    ];
    let mid = Position::from_piles(
        FreeCellRules::Classic,
        FreeCellCells::Four.count(),
        &long_piles,
    )
    .unwrap();
    assert!(mid.len[0] > MAX_PREFIX);
    let mid_layout = ClassicLayout::of(&mid).unwrap();
    assert_comes_back(&mid_layout, &mid);
}

fn won_moves(outcome: &Outcome) -> Option<&[Move]> {
    match outcome {
        Outcome::Won(moves) => Some(moves),
        Outcome::Exhausted(_) | Outcome::OutOfBudget | Outcome::Stopped => None,
    }
}

fn dead_end() -> Position {
    let mut piles = vec![
        pile(PileRef::Foundation(0), "", &run_of('C', 1)),
        pile(PileRef::Foundation(1), "", &run_of('D', 1)),
        pile(PileRef::Foundation(2), "", &run_of('H', 1)),
        pile(PileRef::Tableau(0), "", "AS 2S"),
    ];
    for (i, card) in ["7S", "8S", "9S", "10S", "JS", "QS", "KS"]
        .iter()
        .enumerate()
    {
        piles.push(pile(
            PileRef::Tableau(u8::try_from(i + 1).unwrap()),
            "",
            card,
        ));
    }
    for (i, card) in ["3S", "4S", "5S", "6S"].iter().enumerate() {
        piles.push(pile(PileRef::Cell(u8::try_from(i).unwrap()), "", card));
    }
    settled(FreeCellRules::Classic, FreeCellCells::Four.count(), &piles)
}

#[test]
fn a_root_that_cannot_be_packed_is_still_solved() {
    let mut missing = vec![
        pile(PileRef::Foundation(0), "", &run_of('C', 1)),
        pile(PileRef::Foundation(1), "", &run_of('D', 1)),
        pile(PileRef::Foundation(2), "", &run_of('H', 1)),
        pile(
            PileRef::Foundation(3),
            "",
            "AS 2S 3S 4S 5S 6S 7S 8S 9S 10S JS",
        ),
    ];
    missing.push(pile(PileRef::Tableau(0), "", "KS"));
    let position = settled(
        FreeCellRules::Classic,
        FreeCellCells::Four.count(),
        &missing,
    );
    assert!(ClassicLayout::of(&position).is_none());
    let searched = run(Strategy::BestFirst, &position, 1_000, NO_FINISH);
    assert!(matches!(searched.outcome, Outcome::Exhausted(_)));
}

#[test]
fn the_packed_and_the_whole_search_are_the_same_search() {
    let mut ends = HashSet::new();
    for seed in 0..COMPARED_SEEDS {
        let root = dealt(seed);
        assert!(ClassicLayout::of(&root).is_some(), "seed {seed}");
        let whole = run_best_first_whole(&root, COMPARED_BUDGET, NO_FINISH);
        let packed = run_stored(&root, CheckingStore::of, COMPARED_BUDGET, NO_FINISH);
        assert_eq!(packed.nodes, whole.nodes, "seed {seed}");
        assert_eq!(
            won_moves(&packed.outcome),
            won_moves(&whole.outcome),
            "seed {seed}"
        );
        let end = discriminant(&packed.outcome);
        assert_eq!(end, discriminant(&whole.outcome), "seed {seed}");
        ends.insert(end);
    }
    let capped_root = dealt(128);
    let whole_capped = run_best_first_whole(&capped_root, SHORT_BUDGET, NO_FINISH);
    let packed_capped = run_stored(&capped_root, CheckingStore::of, SHORT_BUDGET, NO_FINISH);
    assert_eq!(packed_capped.nodes, whole_capped.nodes);
    assert_eq!(
        discriminant(&packed_capped.outcome),
        discriminant(&whole_capped.outcome)
    );
    ends.insert(discriminant(&packed_capped.outcome));
    let dead = dead_end();
    assert!(ClassicLayout::of(&dead).is_some());
    let whole_dead = run_best_first_whole(&dead, 1_000, NO_FINISH);
    let packed_dead = run_stored(&dead, CheckingStore::of, 1_000, NO_FINISH);
    assert_eq!(packed_dead.nodes, whole_dead.nodes);
    assert_eq!(
        discriminant(&packed_dead.outcome),
        discriminant(&whole_dead.outcome)
    );
    ends.insert(discriminant(&packed_dead.outcome));
    assert_eq!(ends.len(), 3, "a win, a proof and a spent budget");
}

#[test]
#[ignore = "heavy: compares packed and whole searches on FreeCell seeds 0-199 at full budget"]
fn seeds_0_to_199_match_whole_search_and_round_trip_every_position() {
    for seed in 0..FULL_SEEDS {
        let root = dealt(seed);
        assert!(ClassicLayout::of(&root).is_some(), "seed {seed}");
        let whole = run_best_first_whole(&root, DEFAULT_FREECELL_NODES, NO_FINISH);
        let packed = run_stored(&root, CheckingStore::of, DEFAULT_FREECELL_NODES, NO_FINISH);
        assert_eq!(packed.nodes, whole.nodes, "seed {seed}");
        assert_eq!(
            won_moves(&packed.outcome),
            won_moves(&whole.outcome),
            "seed {seed}"
        );
        assert_eq!(
            discriminant(&packed.outcome),
            discriminant(&whole.outcome),
            "seed {seed}"
        );
    }
}

#[test]
fn packed_and_whole_searches_match_for_eight_off_and_seahaven() {
    for (rules, cells, seed) in [
        (FreeCellRules::EightOff, 8, 0),
        (FreeCellRules::SeahavenTowers, 4, 0),
    ] {
        let root = dealt_with(rules, cells, seed);
        let whole = run_best_first_whole(&root, COMPARED_BUDGET, NO_FINISH);
        let packed = match rules {
            FreeCellRules::EightOff => {
                run_stored(&root, Layout::<8, 8, 0>::of, COMPARED_BUDGET, NO_FINISH)
            }
            FreeCellRules::SeahavenTowers => {
                run_stored(&root, Layout::<10, 4, 0>::of, COMPARED_BUDGET, NO_FINISH)
            }
            _ => unreachable!(),
        };
        assert_eq!(packed.nodes, whole.nodes, "{rules:?} seed {seed}");
        assert_eq!(
            won_moves(&packed.outcome),
            won_moves(&whole.outcome),
            "{rules:?} seed {seed}"
        );
    }
}
