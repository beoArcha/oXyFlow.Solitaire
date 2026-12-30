//! Plain reference search for Monte Carlo, written directly from the game rules (a 5x5 grid of
//! ranks and a stock stack, with no pruning, no pair ordering and no solver model). Every later
//! solver part is compared with it.

use super::position::Position;
use crate::game::{Game, GameOptions, MonteCarloRules, Variant, deal_with};
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::tests::{Table, can_win, check_table_rules_with};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};
use std::hash::Hash;

pub(super) trait RefBoard: Clone + Eq + Hash {
    fn is_won(&self) -> bool;
    fn cards_left(&self) -> usize;
    fn legal_transitions(&self) -> Vec<(Move, Self)>;
}

const ROWS: usize = 5;
const COLS: usize = 5;
const GRID_SIZE: usize = ROWS * COLS;
const KING_RANK: u8 = 12;
const THIRTEEN_RANK_SUM: u8 = 11;
pub(super) const CLASSIC: Variant = Variant::MonteCarlo(MonteCarloRules::Classic);
pub(super) const THIRTEENS: Variant = Variant::MonteCarlo(MonteCarloRules::Thirteens);
pub(super) const PINNED_SEEDS: usize = 200;

/// Proven winnability of Monte Carlo Classic (default options) for seeds `0..200`, established by
/// the unpruned [`ReferenceTable`] search (174 winnable, 26 unwinnable, 0 unknown; worst seed 98
/// at 58,747 visited states).
#[rustfmt::skip]
pub(super) const CLASSIC_VERDICTS: [bool; PINNED_SEEDS] = [
    true,  true,  false, true,  true,  true,  true,  true,  true,  false,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  false,
    true,  true,  true,  true,  true,  true,  true,  false, true,  true,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  true,
    true,  true,  true,  true,  true,  true,  true,  false, true,  true,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  true,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  true,
    true,  true,  true,  true,  true,  true,  false, true,  true,  true,
    true,  true,  true,  true,  false, true,  true,  true,  false, true,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  true,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  true,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  true,
    true,  true,  false, false, true,  true,  true,  false, true,  true,
    false, true,  true,  true,  false, true,  true,  true,  true,  true,
    true,  true,  true,  true,  true,  true,  false, true,  true,  true,
    true,  false, true,  true,  true,  true,  true,  false, false, true,
    true,  true,  false, true,  true,  true,  true,  false, false, true,
    true,  true,  false, false, true,  true,  true,  true,  true,  true,
    true,  true,  false, true,  true,  true,  false, true,  true,  true,
    true,  true,  false, true,  true,  true,  true,  true,  false, true,
];

/// Proven winnability of Monte Carlo Thirteens (default options) for seeds `0..200`, established
/// by the unpruned [`ReferenceTable`] search (200 winnable, 0 unwinnable, 0 unknown; worst seed
/// 120 at 14,871 visited states). Every winning line replays on the real engine.
pub(super) const THIRTEENS_VERDICTS: [bool; PINNED_SEEDS] = [true; PINNED_SEEDS];

/// Proven winnability of Monte Carlo Classic with `monte_carlo_auto_close = true` for seeds
/// `0..200`, established by the unpruned [`ReferenceTable`] search (172 winnable, 28 unwinnable,
/// 0 unknown; worst seed 98 at 29,709 visited states). Seeds 126 and 140 diverge from default.
#[rustfmt::skip]
pub(super) const CLASSIC_AUTO_CLOSE_VERDICTS: [bool; PINNED_SEEDS] = [
    true,  true,  false, true,  true,  true,  true,  true,  true,  false,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  false,
    true,  true,  true,  true,  true,  true,  true,  false, true,  true,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  true,
    true,  true,  true,  true,  true,  true,  true,  false, true,  true,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  true,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  true,
    true,  true,  true,  true,  true,  true,  false, true,  true,  true,
    true,  true,  true,  true,  false, true,  true,  true,  false, true,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  true,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  true,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  true,
    true,  true,  false, false, true,  true,  false, false, true,  true,
    false, true,  true,  true,  false, true,  true,  true,  true,  true,
    false, true,  true,  true,  true,  true,  false, true,  true,  true,
    true,  false, true,  true,  true,  true,  true,  false, false, true,
    true,  true,  false, true,  true,  true,  true,  false, false, true,
    true,  true,  false, false, true,  true,  true,  true,  true,  true,
    true,  true,  false, true,  true,  true,  false, true,  true,  true,
    true,  true,  false, true,  true,  true,  true,  true,  false, true,
];

/// Proven winnability of Monte Carlo Thirteens with `monte_carlo_auto_close = true` for seeds
/// `0..200`, established by the unpruned [`ReferenceTable`] search (200 winnable, 0 unwinnable,
/// 0 unknown; worst seed 120 at 8,230 visited states).
pub(super) const THIRTEENS_AUTO_CLOSE_VERDICTS: [bool; PINNED_SEEDS] = [true; PINNED_SEEDS];

/// One variant with one value of its option: every check of the model runs for each of them.
#[derive(Clone, Copy, Debug)]
pub(super) struct RuleSet {
    pub(super) rules: MonteCarloRules,
    pub(super) auto_close: bool,
}

pub(super) const CLASSIC_RULES: RuleSet = RuleSet {
    rules: MonteCarloRules::Classic,
    auto_close: false,
};
pub(super) const THIRTEENS_RULES: RuleSet = RuleSet {
    rules: MonteCarloRules::Thirteens,
    auto_close: false,
};
pub(super) const CLASSIC_AUTO_CLOSE: RuleSet = RuleSet {
    auto_close: true,
    ..CLASSIC_RULES
};
pub(super) const THIRTEENS_AUTO_CLOSE: RuleSet = RuleSet {
    auto_close: true,
    ..THIRTEENS_RULES
};

impl RuleSet {
    pub(super) fn variant(self) -> Variant {
        Variant::MonteCarlo(self.rules)
    }

    pub(super) fn options(self) -> GameOptions {
        GameOptions {
            monte_carlo_auto_close: self.auto_close,
            ..GameOptions::DEFAULT
        }
    }

    pub(super) fn deal(self, seed: u64) -> Box<dyn Game> {
        deal_with(self.variant(), seed, self.options())
    }

    pub(super) fn position(self, piles: &[PileSnapshot]) -> Position {
        Position::from_piles_with(self.rules, self.auto_close, piles).unwrap()
    }

    pub(super) fn table(self, piles: &[PileSnapshot]) -> ReferenceTable {
        ReferenceTable::from_piles_with(self.rules, self.auto_close, piles)
    }

    /// Whether the plain reference search wins `piles`, `None` above `limit` positions.
    pub(super) fn reference(self, piles: &[PileSnapshot], limit: usize) -> Option<bool> {
        let result = search_reference(self.table(piles), limit).0?;
        Some(result.is_ok())
    }
}

/// Literal table state of Monte Carlo (Classic or Thirteens): 25 grid slots (each holding a rank
/// `0..13` or empty), the face-down stock (bottom to top, drawn from the end), and whether gaps
/// close automatically after every removal.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) struct ReferenceTable {
    rules: MonteCarloRules,
    auto_close: bool,
    grid: [Option<u8>; GRID_SIZE],
    stock: Vec<u8>,
}

impl ReferenceTable {
    pub(super) fn from_piles(piles: &[PileSnapshot]) -> Self {
        Self::from_piles_with(MonteCarloRules::Classic, false, piles)
    }

    pub(super) fn from_piles_for(rules: MonteCarloRules, piles: &[PileSnapshot]) -> Self {
        Self::from_piles_with(rules, false, piles)
    }

    pub(super) fn from_piles_with(
        rules: MonteCarloRules,
        auto_close: bool,
        piles: &[PileSnapshot],
    ) -> Self {
        let mut grid = [None; GRID_SIZE];
        let mut stock = Vec::new();
        for snapshot in piles {
            match snapshot.pile {
                PileRef::Stock => {
                    stock = snapshot
                        .cards
                        .iter()
                        .map(|tc| tc.card.rank.index())
                        .collect();
                }
                PileRef::Tableau(slot) if usize::from(slot) < GRID_SIZE => {
                    grid[usize::from(slot)] = snapshot.cards.first().map(|tc| tc.card.rank.index());
                }
                _ => {}
            }
        }
        Self {
            rules,
            auto_close,
            grid,
            stock,
        }
    }

    fn cards_left(&self) -> usize {
        self.stock.len() + self.grid.iter().flatten().count()
    }

    fn can_consolidate(&self) -> bool {
        if self.auto_close {
            return false;
        }
        let mut saw_empty = false;
        let mut has_gap = false;
        for slot in self.grid {
            if slot.is_none() {
                saw_empty = true;
            } else if saw_empty {
                has_gap = true;
            }
        }
        has_gap || (!self.stock.is_empty() && saw_empty)
    }

    fn consolidated(&self) -> Self {
        let mut next_grid = [None; GRID_SIZE];
        let mut next_stock = self.stock.clone();
        let mut write = 0;
        for card in self.grid.into_iter().flatten() {
            next_grid[write] = Some(card);
            write += 1;
        }
        while write < GRID_SIZE {
            let Some(card) = next_stock.pop() else {
                break;
            };
            next_grid[write] = Some(card);
            write += 1;
        }
        Self {
            rules: self.rules,
            auto_close: self.auto_close,
            grid: next_grid,
            stock: next_stock,
        }
    }

    fn matches(&self, rank_a: u8, rank_b: u8) -> bool {
        match self.rules {
            MonteCarloRules::Classic => rank_a == rank_b,
            MonteCarloRules::Thirteens => rank_a + rank_b == THIRTEEN_RANK_SUM,
        }
    }

    fn legal_transitions(&self) -> Vec<(Move, Self)> {
        let mut out = Vec::new();
        if self.rules == MonteCarloRules::Thirteens {
            for slot in 0..GRID_SIZE {
                if self.grid[slot] == Some(KING_RANK) {
                    let mut next = self.clone();
                    next.grid[slot] = None;
                    if self.auto_close {
                        next = next.consolidated();
                    }
                    let mv = Move::Remove {
                        first: PileRef::Tableau(u8::try_from(slot).unwrap()),
                        second: None,
                    };
                    out.push((mv, next));
                }
            }
        }
        for first in 0..GRID_SIZE {
            let Some(rank_a) = self.grid[first] else {
                continue;
            };
            let (r1, c1) = (first / COLS, first % COLS);
            for second in (first + 1)..GRID_SIZE {
                let Some(rank_b) = self.grid[second] else {
                    continue;
                };
                let (r2, c2) = (second / COLS, second % COLS);
                if r1.abs_diff(r2) <= 1 && c1.abs_diff(c2) <= 1 && self.matches(rank_a, rank_b) {
                    let mut next = self.clone();
                    next.grid[first] = None;
                    next.grid[second] = None;
                    if self.auto_close {
                        next = next.consolidated();
                    }
                    let mv = Move::Remove {
                        first: PileRef::Tableau(u8::try_from(first).unwrap()),
                        second: Some(PileRef::Tableau(u8::try_from(second).unwrap())),
                    };
                    out.push((mv, next));
                }
            }
        }
        if self.can_consolidate() {
            out.push((Move::Stock, self.consolidated()));
        }
        out
    }
}

impl RefBoard for ReferenceTable {
    fn is_won(&self) -> bool {
        self.stock.is_empty() && self.grid.iter().all(Option::is_none)
    }

    fn cards_left(&self) -> usize {
        ReferenceTable::cards_left(self)
    }

    fn legal_transitions(&self) -> Vec<(Move, Self)> {
        ReferenceTable::legal_transitions(self)
    }
}

impl Table for ReferenceTable {
    type Key = Self;

    fn is_won(&self) -> bool {
        RefBoard::is_won(self)
    }

    fn successors(&self) -> impl Iterator<Item = Self> {
        self.legal_transitions().into_iter().map(|(_, next)| next)
    }

    fn key_and_cards_left(&self) -> (Self, usize) {
        (self.clone(), self.cards_left())
    }
}

/// Plain complete search with full visited keys. Returns `Some(Ok(moves))` if winnable,
/// `Some(Err(()))` if exhausted without a win, or `None` if `limit` is exceeded.
pub(super) fn search_reference<B: RefBoard>(
    start: B,
    limit: usize,
) -> (Option<Result<Vec<Move>, ()>>, usize) {
    if start.is_won() {
        return (Some(Ok(Vec::new())), 1);
    }
    let mut seen = HashSet::from([start.clone()]);
    let mut open = BinaryHeap::from([(Reverse(start.cards_left()), 0usize)]);
    let mut nodes: Vec<(B, Option<(usize, Move)>)> = vec![(start, None)];
    while let Some((_, at)) = open.pop() {
        let transitions = nodes[at].0.legal_transitions();
        for (mv, next) in transitions {
            if next.is_won() {
                let mut moves = vec![mv];
                let mut cur = at;
                while let Some((parent, step_mv)) = nodes[cur].1 {
                    moves.push(step_mv);
                    cur = parent;
                }
                moves.reverse();
                return (Some(Ok(moves)), seen.len());
            }
            let left = next.cards_left();
            if seen.insert(next.clone()) {
                let id = nodes.len();
                nodes.push((next, Some((at, mv))));
                open.push((Reverse(left), id));
            }
        }
        if seen.len() > limit {
            return (None, seen.len());
        }
    }
    (Some(Err(())), seen.len())
}

/// Wrapper around the real engine `Box<dyn Game>` with an exact slot-preserving key (unlike the
/// shared `Table for Box<dyn Game>`, which sorts interchangeable tableau columns).
struct ExactEngineTable(RuleSet, Box<dyn Game>);

impl Table for ExactEngineTable {
    type Key = ReferenceTable;

    fn is_won(&self) -> bool {
        self.1.is_won()
    }

    fn successors(&self) -> impl Iterator<Item = Self> {
        let set = self.0;
        let moves = self.1.legal_moves();
        moves.into_iter().map(move |mv| {
            let mut next = self.1.fork();
            next.apply(mv).unwrap();
            Self(set, next)
        })
    }

    fn key_and_cards_left(&self) -> (ReferenceTable, usize) {
        let key = self.0.table(&self.1.piles());
        let left = key.cards_left();
        (key, left)
    }
}

/// Whether a game in play can be won, judged by the moves of the engine alone. Unlike columns, the
/// places of the grid are not interchangeable, so the key keeps them in order.
pub(in crate::solver_models) fn can_win_on_engine(
    rules: MonteCarloRules,
    game: &dyn Game,
    limit: usize,
) -> Option<bool> {
    let set = RuleSet {
        rules,
        auto_close: false,
    };
    can_win(ExactEngineTable(set, game.fork()), limit)
}

#[test]
fn reference_table_matches_engine_rules() {
    for set in [
        CLASSIC_RULES,
        THIRTEENS_RULES,
        CLASSIC_AUTO_CLOSE,
        THIRTEENS_AUTO_CLOSE,
    ] {
        check_table_rules_with(set.variant(), set.options(), |piles| set.table(piles));
    }
}

fn check_pinned_reference(set: RuleSet, verdicts: &[bool; PINNED_SEEDS]) {
    for (seed, &expected) in (0u64..).zip(verdicts) {
        let mut game = set.deal(seed);
        let (result, _) = search_reference(set.table(&game.piles()), 100_000);
        let found =
            result.unwrap_or_else(|| panic!("{set:?} seed {seed} exceeded reference limit"));
        assert_eq!(found.is_ok(), expected, "{set:?} seed {seed}");
        if let Ok(moves) = found {
            for mv in moves {
                game.apply(mv).unwrap();
            }
            assert!(game.is_won(), "{set:?} seed {seed} replay failed");
        }
    }
}

#[test]
fn pinned_verdicts_match_plain_reference_search() {
    check_pinned_reference(CLASSIC_RULES, &CLASSIC_VERDICTS);
}

#[test]
fn thirteens_pinned_verdicts_match_plain_reference_search() {
    check_pinned_reference(THIRTEENS_RULES, &THIRTEENS_VERDICTS);
}

#[test]
fn auto_close_pinned_verdicts_match_plain_reference_search() {
    check_pinned_reference(CLASSIC_AUTO_CLOSE, &CLASSIC_AUTO_CLOSE_VERDICTS);
}

#[test]
fn thirteens_auto_close_pinned_verdicts_match_plain_reference_search() {
    check_pinned_reference(THIRTEENS_AUTO_CLOSE, &THIRTEENS_AUTO_CLOSE_VERDICTS);
}

fn assert_exhausted_on_engine(set: RuleSet, seed: u64, limit: usize) {
    let verdict = can_win(ExactEngineTable(set, set.deal(seed)), limit);
    assert_eq!(
        verdict,
        Some(false),
        "real engine disagreed on {set:?} seed {seed}"
    );
}

#[test]
fn small_unwinnable_seeds_are_exhausted_directly_on_real_engine() {
    let small_unwinnable = [
        2usize, 19, 27, 47, 84, 88, 122, 127, 146, 157, 158, 162, 167, 172, 182, 186, 198,
    ];
    for seed in small_unwinnable {
        assert!(!CLASSIC_VERDICTS[seed]);
        assert_exhausted_on_engine(CLASSIC_RULES, seed as u64, 1_000);
    }
    for seed in [126usize, 140] {
        assert!(CLASSIC_VERDICTS[seed]);
        assert!(!CLASSIC_AUTO_CLOSE_VERDICTS[seed]);
        assert_exhausted_on_engine(CLASSIC_AUTO_CLOSE, seed as u64, 1_000);
    }
}

#[test]
#[ignore = "exhaustive real-engine cross-check of all unwinnable pinned seeds of Classic"]
fn all_unwinnable_pinned_seeds_are_exhausted_directly_on_real_engine() {
    for (set, verdicts) in [
        (CLASSIC_RULES, &CLASSIC_VERDICTS),
        (CLASSIC_AUTO_CLOSE, &CLASSIC_AUTO_CLOSE_VERDICTS),
    ] {
        for (seed, _) in (0u64..).zip(verdicts).filter(|&(_, &expected)| !expected) {
            assert_exhausted_on_engine(set, seed, 50_000);
        }
    }
}
