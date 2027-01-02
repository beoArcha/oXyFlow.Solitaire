mod damage;

use super::*;
use crate::game::{GameOptions, SuitCount, Variant, deal, deal_with};
use crate::pile::{PileRef, PileSnapshot};
use crate::solver::{SolveBudget, solve_report};
use crate::solver_models::face::NONE;
use crate::solver_models::search::{Outcome, PrunedOutcome, Searched};
use crate::solver_models::spider::multi::search_with;
use crate::solver_models::tests::{
    Checking, CodecContract, NO_HOOKS, Picks, assert_same_search, pile, run_of,
};
use std::cell::RefCell;
use std::mem::align_of;

const SUITS: [SuitCount; 3] = [SuitCount::One, SuitCount::Two, SuitCount::Four];
const RANDOM_SEEDS: u64 = 12;
const PICKS: Picks = Picks {
    steps: 80,
    choices: 4,
};
const COMPARED_BUDGET: u64 = 20_000;
const FULL_SEEDS: u64 = 50;

/// The deal as the pruned search takes it, the only one that packs positions.
fn dealt(suits: SuitCount, seed: u64) -> Position {
    let position = Position::from_piles(&deal(Variant::Spider(suits), seed).piles()).unwrap();
    position.with_columns_alike()
}

const CONTRACT: CodecContract<Position, fn(&Position) -> Option<Layout>> = CodecContract {
    codec_of: Layout::of,
    same: Position::same,
};

#[track_caller]
fn assert_comes_back(layout: &Layout, position: &Position) {
    CONTRACT.assert_comes_back(layout, position);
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

impl StateCodec<Position> for WholeRecorder {
    type Code = Position;

    fn encode(&self, position: &Position) -> Option<Position> {
        Some(position.clone())
    }

    fn decode(&self, code: &Position) -> Option<Position> {
        self.expanded.borrow_mut().push(code.key());
        Some(code.clone())
    }
}

struct CheckingRecorder {
    checking: Checking<Position, Layout>,
    expanded: RefCell<Vec<u128>>,
    kept: RefCell<u64>,
}

impl CheckingRecorder {
    fn of(root: &Position) -> Option<Self> {
        Some(Self {
            checking: Checking::of(Layout::of(root), Position::same)?,
            expanded: RefCell::new(Vec::new()),
            kept: RefCell::new(0),
        })
    }
}

impl StateCodec<Position> for CheckingRecorder {
    type Code = Code;

    fn encode(&self, position: &Position) -> Option<Code> {
        let code = self.checking.encode(position)?;
        *self.kept.borrow_mut() += 1;
        Some(code)
    }

    fn decode(&self, code: &Code) -> Option<Position> {
        let restored = self.checking.decode(code)?;
        self.expanded.borrow_mut().push(restored.key());
        Some(restored)
    }
}

#[track_caller]
fn assert_same_order(root: &Position, budget: u64, label: &str) -> Searched {
    let whole_store = WholeRecorder::new();
    let packed_store = CheckingRecorder::of(root).unwrap();
    let whole = search_with(root, &[], Some(&whole_store), budget, NO_HOOKS).into_searched();
    let packed = search_with(root, &[], Some(&packed_store), budget, NO_HOOKS).into_searched();
    assert_same_search(&packed, &whole, label);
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
        self.empty_column |= position.columns.first_empty().is_some();
        self.stock_dealt |= position.stock_len < root.stock_len;
        self.stock_empty |= position.stock_len == 0;
        self.hidden_flipped |=
            (0..COLUMNS).any(|c| position.columns.hidden(c) < root.columns.hidden(c));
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
            let root = dealt(suits, seed);
            CONTRACT.check_walk(&root, seed, PICKS, |_, after| shown.add(&root, after));
        }
    }
    assert!(shown.all());
}

#[test]
fn every_position_of_a_random_game_is_a_root_and_so_are_its_children() {
    for suits in SUITS {
        CONTRACT.check_random_games(Variant::Spider(suits), |game| {
            Position::from_piles(&game.piles()).unwrap()
        });
    }
}

#[test]
fn deal_empty_positions_round_trip_and_mismatch_is_rejected() {
    let options = GameOptions {
        spider_deal_empty: true,
        ..GameOptions::DEFAULT
    };
    let root = Position::from_piles_with(
        &deal_with(Variant::Spider(SuitCount::Four), 0, options).piles(),
        options,
    )
    .unwrap();
    let layout = Layout::of(&root).unwrap();
    CONTRACT.check_walk(&root, 0, PICKS, |_, _| {});

    let mut wrong_option = root.clone();
    wrong_option.deal_empty = false;
    assert!(layout.encode(&wrong_option).is_none());

    let mut empty_col = root.clone();
    empty_col.columns.reset_with_hidden(0, 0);
    let empty_layout = Layout::of(&empty_col).unwrap();
    assert!(empty_col.columns.is_empty(0));
    assert!(empty_col.can_deal());
    empty_col.deal_row();
    assert_comes_back(&empty_layout, &empty_col);
}

#[test]
fn a_position_of_the_other_search_is_refused() {
    let complete = Position::from_piles(&deal(Variant::Spider(SuitCount::One), 0).piles()).unwrap();
    let alike = complete.with_columns_alike();
    assert!(!alike.same(&complete));
    assert!(Layout::of(&alike).unwrap().encode(&complete).is_none());
    assert!(Layout::of(&complete).unwrap().encode(&alike).is_none());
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
    assert_comes_back(&layout, &won.with_columns_alike());

    let mut all_up = Position {
        deal_empty: false,
        columns_alike: false,
        columns: crate::solver_models::board::Columns::empty(),
        stock: [NONE; STOCK_CAPACITY],
        stock_len: 0,
        removed: 0,
    };
    for slot in 0..MAX_FACE_UP {
        all_up
            .columns
            .push(0, u8::try_from(slot % usize::from(DECK_FACES)).unwrap());
    }
    let all_up_layout = Layout::of(&all_up).unwrap();
    assert_comes_back(&all_up_layout, &all_up);

    let mut seven_hidden = all_up.clone();
    seven_hidden
        .columns
        .set_hidden_for_test(0, u8::try_from(MAX_HIDDEN).unwrap());
    seven_hidden.columns.set_hidden_for_test(COLUMNS - 1, 0);
    let seven_layout = Layout::of(&seven_hidden).unwrap();
    assert_comes_back(&seven_layout, &seven_hidden);
}

#[test]
fn a_root_above_max_hidden_falls_back_to_whole_positions() {
    let mut deep = dealt(SuitCount::Four, 1);
    deep.columns
        .reset_with_hidden(0, u8::try_from(MAX_HIDDEN + 1).unwrap());
    deep.columns.push(0, 0);
    assert!(Layout::of(&deep).is_none());
    let searched = super::super::search_multi(&deep, &[], 500, NO_HOOKS);
    assert!(matches!(searched.outcome, PrunedOutcome::OutOfBudget));
    assert!(searched.nodes > 1);
}

#[test]
fn packed_and_whole_searches_keep_the_same_order_verdict_and_nodes() {
    let win_two = assert_same_order(&dealt(SuitCount::Two, 286), 5_000, "2-suit seed 286");
    assert!(matches!(win_two.outcome, Outcome::Won(_)));
    let win_four = assert_same_order(&dealt(SuitCount::Four, 45), 15_000, "4-suit seed 45");
    assert!(matches!(win_four.outcome, Outcome::Won(_)));
    for seed in [0_u64, 1, 2] {
        assert_same_order(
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
            SolveBudget::default_for(Variant::Spider(SuitCount::One)),
        );
        assert!(report.nodes > 0, "1-suit seed {seed}");
        assert_same_order(
            &dealt(SuitCount::Two, seed),
            SolveBudget::default_for(Variant::Spider(SuitCount::Two)).nodes,
            &format!("2-suit seed {seed}"),
        );
        assert_same_order(
            &dealt(SuitCount::Four, seed),
            SolveBudget::default_for(Variant::Spider(SuitCount::Four)).nodes,
            &format!("4-suit seed {seed}"),
        );
    }
}
