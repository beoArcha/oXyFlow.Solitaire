mod damage;

use super::*;
use crate::game::{SuitCount, Variant, deal};
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot};
use crate::rng::SplitMix64;
use crate::solver::face::NONE;
use crate::solver::search::{Model, PrunedOutcome, PrunedSearched};
use crate::solver::spider::multi::search_with;
use crate::solver::tests::{NO_FINISH, pile, run_of, walk};
use crate::solver::{DEFAULT_SPIDER_MULTI_NODES, DEFAULT_SPIDER_NODES, SolveBudget, solve_report};
use std::cell::RefCell;
use std::mem::{align_of, discriminant};

const SUITS: [SuitCount; 3] = [SuitCount::One, SuitCount::Two, SuitCount::Four];
const RANDOM_SEEDS: u64 = 12;
const RANDOM_STEPS: usize = 80;
const STEPS_PER_ROOT: usize = 20;
const STEPS_TO_PICK_FROM: usize = 4;
const COMPARED_BUDGET: u64 = 20_000;
const FULL_SEEDS: u64 = 50;

fn dealt(suits: SuitCount, seed: u64) -> Position {
    Position::from_piles(&deal(Variant::Spider(suits), seed).piles()).unwrap()
}

#[track_caller]
fn assert_comes_back(layout: &Layout, position: &Position) {
    let code = layout.encode(position).unwrap();
    let restored = layout.decode(code).unwrap();
    assert!(restored.same(position));
}

struct WholeRecorder {
    expanded: RefCell<Vec<u128>>,
}

impl WholeRecorder {
    fn new() -> Self {
        Self {
            expanded: RefCell::new(Vec::new()),
        }
    }
}

impl Store<Position> for WholeRecorder {
    type Kept = Position;

    fn keep(&self, position: Position) -> Option<Position> {
        Some(position)
    }

    fn restore(&self, kept: &Position) -> Option<Position> {
        self.expanded.borrow_mut().push(kept.key());
        Some(kept.clone())
    }
}

struct CheckingRecorder {
    layout: Layout,
    expanded: RefCell<Vec<u128>>,
    kept: RefCell<u64>,
}

impl CheckingRecorder {
    fn of(root: &Position) -> Option<Self> {
        Some(Self {
            layout: Layout::of(root)?,
            expanded: RefCell::new(Vec::new()),
            kept: RefCell::new(0),
        })
    }
}

impl Store<Position> for CheckingRecorder {
    type Kept = Code;

    fn keep(&self, position: Position) -> Option<Code> {
        let code = self.layout.encode(&position)?;
        let restored = self.layout.decode(code)?;
        assert!(restored.same(&position));
        *self.kept.borrow_mut() += 1;
        Some(code)
    }

    fn restore(&self, kept: &Code) -> Option<Position> {
        let restored = self.layout.decode(*kept)?;
        self.expanded.borrow_mut().push(restored.key());
        Some(restored)
    }
}

fn won_moves(outcome: &PrunedOutcome) -> Option<&[Move]> {
    match outcome {
        PrunedOutcome::Won(moves) => Some(moves),
        PrunedOutcome::OutOfBudget | PrunedOutcome::Stopped => None,
    }
}

#[track_caller]
fn assert_same_search(root: &Position, budget: u64, label: &str) -> PrunedSearched {
    let whole_store = WholeRecorder::new();
    let packed_store = CheckingRecorder::of(root).unwrap();
    let whole = search_with(root, &[], Some(&whole_store), budget, NO_FINISH);
    let packed = search_with(root, &[], Some(&packed_store), budget, NO_FINISH);
    assert_eq!(packed.nodes, whole.nodes, "{label}");
    assert_eq!(
        won_moves(&packed.outcome),
        won_moves(&whole.outcome),
        "{label}"
    );
    assert_eq!(
        discriminant(&packed.outcome),
        discriminant(&whole.outcome),
        "{label}"
    );
    assert_eq!(
        *packed_store.expanded.borrow(),
        *whole_store.expanded.borrow(),
        "{label}: expansion order changed"
    );
    assert!(*packed_store.kept.borrow() > 0, "{label}: kept zero nodes");
    packed
}

#[derive(Default)]
struct Shown {
    empty_column: bool,
    stock_dealt: bool,
    stock_empty: bool,
    hidden_flipped: bool,
    run_removed: bool,
}

impl Shown {
    fn add(&mut self, root: &Position, position: &Position) {
        self.empty_column |= position.len.contains(&0);
        self.stock_dealt |= position.stock_len < root.stock_len;
        self.stock_empty |= position.stock_len == 0;
        self.hidden_flipped |= position
            .hidden
            .iter()
            .zip(root.hidden)
            .any(|(&now, start)| now < start);
        self.run_removed |= position.removed > root.removed;
    }

    fn all(&self) -> bool {
        self.empty_column
            && self.stock_dealt
            && self.stock_empty
            && self.hidden_flipped
            && self.run_removed
    }
}

#[test]
fn code_is_ninety_six_bytes_with_byte_alignment() {
    assert_eq!(size_of::<Code>(), 96);
    assert_eq!(align_of::<Code>(), 1);
}

#[test]
fn random_reachable_positions_round_trip_from_dealt_and_mid_game_roots() {
    let mut shown = Shown::default();
    for suits in SUITS {
        for seed in 0..RANDOM_SEEDS {
            let mut rng = SplitMix64::new(seed);
            let root = dealt(suits, seed);
            let from_deal = Layout::of(&root).unwrap();
            let mut from_middle = Layout::of(&root).unwrap();
            let mut position = root.clone();
            for played in 1..=RANDOM_STEPS {
                let mut steps = crate::solver::search::StepBuf::new();
                position.steps(&mut steps);
                let choices = steps.len().min(STEPS_TO_PICK_FROM);
                if choices == 0 {
                    break;
                }
                let pick = usize::try_from(rng.below(u64::try_from(choices).unwrap())).unwrap();
                position.apply(steps.get(pick).unwrap(), &mut Vec::new());
                shown.add(&root, &position);
                assert_comes_back(&from_deal, &position);
                assert_comes_back(&from_middle, &position);
                if played % STEPS_PER_ROOT == 0 {
                    from_middle = Layout::of(&position).unwrap();
                }
            }
        }
    }
    assert!(shown.all());
}

#[test]
fn every_position_of_a_random_game_is_a_root_and_so_are_its_children() {
    for suits in SUITS {
        walk(Variant::Spider(suits), |game, _, _| {
            let root = Position::from_piles(&game.piles()).unwrap();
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

#[test]
fn boundary_values_round_trip_unchanged() {
    let root = dealt(SuitCount::Four, 0);
    let layout = Layout::of(&root).unwrap();
    assert_comes_back(&layout, &root);

    let won_piles: Vec<PileSnapshot> = (0..RUNS_TO_WIN)
        .map(|i| pile(PileRef::Foundation(i), "", &run_of('S', 1)))
        .collect();
    let won = Position::from_piles(&won_piles).unwrap();
    assert_comes_back(&layout, &won);

    let mut all_up = Position {
        cols: [[NONE; COLUMN_CAPACITY]; COLUMNS],
        len: [0; COLUMNS],
        hidden: [0; COLUMNS],
        stock: [NONE; STOCK_CAPACITY],
        stock_len: 0,
        removed: 0,
    };
    for slot in 0..MAX_FACE_UP {
        all_up.cols[0][slot] = u8::try_from(slot % usize::from(DECK_FACES)).unwrap();
    }
    all_up.len[0] = MAX_FACE_UP;
    let all_up_layout = Layout::of(&all_up).unwrap();
    assert_comes_back(&all_up_layout, &all_up);

    let mut seven_hidden = all_up.clone();
    seven_hidden.hidden[0] = MAX_HIDDEN;
    seven_hidden.hidden[COLUMNS - 1] = 0;
    let seven_layout = Layout::of(&seven_hidden).unwrap();
    assert_comes_back(&seven_layout, &seven_hidden);
}

#[test]
fn a_root_above_max_hidden_falls_back_to_whole_positions() {
    let mut deep = dealt(SuitCount::Four, 1);
    deep.len[0] = MAX_HIDDEN + 2;
    deep.hidden[0] = MAX_HIDDEN + 1;
    assert!(Layout::of(&deep).is_none());
    let searched = super::super::search_multi(&deep, &[], 500, NO_FINISH);
    assert!(matches!(searched.outcome, PrunedOutcome::OutOfBudget));
    assert!(searched.nodes > 1);
}

#[test]
fn packed_and_whole_searches_keep_the_same_order_verdict_and_nodes() {
    let win_two = assert_same_search(&dealt(SuitCount::Two, 286), 5_000, "2-suit seed 286");
    assert!(matches!(win_two.outcome, PrunedOutcome::Won(_)));
    let win_four = assert_same_search(&dealt(SuitCount::Four, 45), 15_000, "4-suit seed 45");
    assert!(matches!(win_four.outcome, PrunedOutcome::Won(_)));
    for seed in [0_u64, 1, 2] {
        assert_same_search(
            &dealt(SuitCount::Four, seed),
            COMPARED_BUDGET,
            &format!("4-suit seed {seed}"),
        );
    }
}

#[test]
#[ignore = "heavy: verifies Spider 1/2/4-suit seeds 0-49 at full budget against whole positions"]
fn seeds_0_to_49_match_whole_search_order_and_round_trip_every_position() {
    for seed in 0..FULL_SEEDS {
        let one = dealt(SuitCount::One, seed);
        let one_layout = Layout::of(&one).unwrap();
        assert_comes_back(&one_layout, &one);
        let report = solve_report(
            Variant::Spider(SuitCount::One),
            seed,
            SolveBudget::nodes(DEFAULT_SPIDER_NODES),
        );
        assert!(report.nodes > 0, "1-suit seed {seed}");
        assert_same_search(
            &dealt(SuitCount::Two, seed),
            DEFAULT_SPIDER_MULTI_NODES,
            &format!("2-suit seed {seed}"),
        );
        assert_same_search(
            &dealt(SuitCount::Four, seed),
            DEFAULT_SPIDER_MULTI_NODES,
            &format!("4-suit seed {seed}"),
        );
    }
}
