mod damage;

use super::*;
use crate::game::{FreeCellCells, FreeCellRules, GameOptions, Variant, deal_with};
use crate::pile::{PileRef, PileSnapshot};
use crate::solver::SolveBudget;
use crate::solver_models::face::rank;
use crate::solver_models::freecell::layout::tables::{LOWEST_CHILD, fits_tail};
use crate::solver_models::search::{Model, Outcome, Strategy, run};
use crate::solver_models::tests::{CodecContract, NO_HOOKS, Picks, pile, run_of};
use std::collections::HashSet;
use std::mem::{align_of, discriminant, size_of};

const SEEDS: u64 = 100;
const PICKS: Picks = Picks {
    steps: 120,
    choices: 4,
};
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

const CONTRACT: CodecContract<Position, fn(&Position) -> Option<ClassicLayout>> = CodecContract {
    codec_of: ClassicLayout::of,
    same: Position::same,
};

#[track_caller]
fn assert_comes_back(layout: &ClassicLayout, position: &Position) {
    CONTRACT.assert_comes_back(layout, position);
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
            let cards = position.columns.cards(column);
            self.empty_column |= cards.is_empty();
            self.non_ace_base_on_emptied_column |= cards
                .first()
                .is_some_and(|&first| first != root.columns.cards(column)[0]);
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
fn code_is_twenty_four_bytes_with_eight_byte_alignment() {
    assert_eq!(size_of::<Code>(), 24);
    assert_eq!(align_of::<Code>(), 8);
}

#[test]
fn random_reachable_positions_come_back_from_a_dealt_and_a_mid_game_root() {
    let mut shown = Shown::default();
    for seed in 0..SEEDS {
        let root = dealt(seed);
        CONTRACT.check_walk(&root, seed, PICKS, |_, after| shown.add(&root, after));
    }
    assert!(shown.all());
}

#[test]
fn every_position_of_a_random_game_is_a_root_and_so_are_its_children() {
    let (rules, cells) = (FreeCellRules::Classic, FreeCellCells::Four.count());
    CONTRACT.check_random_games(Variant::FreeCell(rules), |game| {
        settled(rules, cells, &game.piles())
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
    let contract = CodecContract {
        codec_of: Layout::<ACTIVE_COLUMNS, ACTIVE_CELLS, PARENT_BITS>::of,
        same: Position::same,
    };
    let picks = Picks {
        steps: 30,
        choices: usize::MAX,
    };
    for seed in 0..8 {
        let root = dealt_with(rules, cells, seed);
        contract.check_walk(&root, seed + 100, picks, |_, _| {});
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
    assert!(mid.columns.len(0) > MAX_PREFIX);
    let mid_layout = ClassicLayout::of(&mid).unwrap();
    assert_comes_back(&mid_layout, &mid);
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
    let searched = run(Strategy::BestFirst, &position, 1_000, NO_HOOKS);
    assert!(matches!(searched.outcome, Outcome::Exhausted(_)));
}

#[test]
fn the_packed_and_the_whole_search_are_the_same_search() {
    let mut ends = HashSet::new();
    let mut compare = |root: &Position, budget, context: &str| {
        let searched = CONTRACT.assert_same_best_first(root, budget, context);
        ends.insert(discriminant(&searched.outcome));
    };
    for seed in 0..COMPARED_SEEDS {
        compare(&dealt(seed), COMPARED_BUDGET, &format!("seed {seed}"));
    }
    compare(&dealt(128), SHORT_BUDGET, "a spent budget");
    compare(&dead_end(), 1_000, "a dead end");
    assert_eq!(ends.len(), 3, "a win, a proof and a spent budget");
}

#[test]
#[ignore = "heavy: compares packed and whole searches on FreeCell seeds 0-199 at full budget"]
fn seeds_0_to_199_match_whole_search_and_round_trip_every_position() {
    for seed in 0..FULL_SEEDS {
        let context = format!("seed {seed}");
        let budget = SolveBudget::default_for(Variant::FreeCell(FreeCellRules::Classic)).nodes;
        CONTRACT.assert_same_best_first(&dealt(seed), budget, &context);
    }
}

#[test]
fn packed_and_whole_searches_match_for_eight_off_and_seahaven() {
    let eight_off = CodecContract {
        codec_of: Layout::<8, 8, 0>::of,
        same: Position::same,
    };
    let root = dealt_with(FreeCellRules::EightOff, 8, 0);
    eight_off.assert_same_best_first(&root, COMPARED_BUDGET, "Eight Off");
    let seahaven = CodecContract {
        codec_of: Layout::<10, 4, 0>::of,
        same: Position::same,
    };
    let root = dealt_with(FreeCellRules::SeahavenTowers, 4, 0);
    seahaven.assert_same_best_first(&root, COMPARED_BUDGET, "Seahaven Towers");
}
