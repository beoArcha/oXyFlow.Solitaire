//! Plain reference search for Nestor, written directly from the game rules (eight columns of
//! ranks and four reserve slots, either all open or only the last occupied one open under
//! `nestor_reserve_row`, with no pruning, no move ordering tricks and no solver model). Every
//! Nestor solver idea is compared against it.

use super::super::reference_tests::{RefBoard, search_reference};
use crate::game::{Game, GameOptions, Variant, deal_with};
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::tests::{Table, can_win, check_table_rules_with};

const COLUMNS: usize = 8;
const FREE_CARDS: usize = 4;
pub(super) const NESTOR: Variant = Variant::Nestor;

/// Pinned verdicts for Nestor (`Variant::Nestor`, default options) on seeds `0..200`: 148
/// winnable, 52 unwinnable. Proven by `search_reference` with every win replayed on the real
/// engine.
#[rustfmt::skip]
pub(super) const NESTOR_VERDICTS: [bool; 200] = [
    false, true,  false, false, true,  false, true,  true,  false, true,
    false, true,  true,  false, false, true,  false, false, true,  false,
    true,  true,  true,  true,  true,  false, true,  false, false, true,
    true,  true,  true,  true,  true,  true,  false, true,  false, false,
    true,  true,  true,  false, true,  true,  true,  true,  true,  true,
    true,  true,  true,  false, false, false, false, true,  true,  true,
    false, true,  true,  false, true,  false, true,  true,  false, true,
    true,  true,  false, true,  false, true,  true,  true,  true,  true,
    true,  true,  true,  true,  false, true,  true,  true,  false, true,
    false, true,  true,  true,  true,  true,  true,  true,  true,  true,
    true,  true,  true,  true,  true,  true,  true,  true,  true,  true,
    false, false, true,  false, true,  true,  true,  true,  true,  false,
    true,  true,  true,  true,  true,  true,  true,  false, true,  true,
    true,  false, true,  true,  true,  true,  false, true,  false, true,
    true,  true,  false, true,  false, true,  true,  true,  true,  true,
    true,  true,  true,  true,  false, true,  true,  true,  false, true,
    true,  true,  false, false, false, false, true,  true,  false, true,
    true,  true,  false, true,  true,  true,  true,  true,  false, true,
    true,  true,  true,  true,  true,  false, true,  true,  true,  true,
    false, true,  true,  true,  true,  true,  true,  true,  true,  true,
];

/// Pinned verdicts for Nestor with `nestor_reserve_row = true` on seeds `0..200`: 83 winnable,
/// 117 unwinnable, 0 unknown (max 1,683 visited states on seed 143). Proven by `search_reference`
/// with every win replayed on the real engine.
#[rustfmt::skip]
pub(super) const NESTOR_RESERVE_ROW_VERDICTS: [bool; 200] = [
    false, false, false, false, true,  false, true,  true,  false, true,
    false, true,  false, false, false, false, false, false, false, false,
    true,  true,  false, false, false, false, false, false, false, true,
    false, true,  false, false, false, true,  false, true,  false, false,
    true,  true,  false, false, true,  false, true,  true,  false, false,
    true,  false, false, false, false, false, false, true,  true,  true,
    false, false, false, false, true,  false, false, false, false, true,
    true,  false, false, true,  false, false, true,  false, true,  true,
    true,  true,  true,  true,  false, false, true,  false, false, false,
    false, false, true,  true,  false, false, true,  true,  false, false,
    true,  true,  false, true,  false, true,  false, true,  false, false,
    false, false, true,  false, false, false, true,  true,  true,  false,
    false, true,  true,  true,  true,  false, false, false, true,  false,
    false, false, true,  true,  true,  false, false, false, false, true,
    false, false, false, false, false, false, false, false, true,  true,
    true,  false, true,  true,  false, true,  true,  false, false, true,
    true,  true,  false, false, false, false, true,  true,  false, true,
    true,  false, false, true,  false, false, true,  true,  false, true,
    false, true,  true,  true,  false, false, true,  false, false, true,
    false, true,  true,  true,  true,  false, false, false, true,  true,
];

/// Literal table state of Nestor: eight columns of ranks bottom to top, four reserve slots, and
/// whether only the last occupied reserve slot is free (`reserve_row`).
#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) struct NestorTable {
    reserve_row: bool,
    columns: [Vec<u8>; COLUMNS],
    free: [Option<u8>; FREE_CARDS],
}

impl NestorTable {
    pub(super) fn from_piles(piles: &[PileSnapshot]) -> Self {
        Self::from_piles_with(false, piles)
    }

    pub(super) fn from_piles_with(reserve_row: bool, piles: &[PileSnapshot]) -> Self {
        let mut columns: [Vec<u8>; COLUMNS] = std::array::from_fn(|_| Vec::new());
        let mut free = [None; FREE_CARDS];
        for snapshot in piles {
            match snapshot.pile {
                PileRef::Tableau(col) if usize::from(col) < COLUMNS => {
                    columns[usize::from(col)] = snapshot
                        .cards
                        .iter()
                        .map(|tc| tc.card.rank.index())
                        .collect();
                }
                PileRef::Cell(slot) if usize::from(slot) < FREE_CARDS => {
                    free[usize::from(slot)] = snapshot.cards.first().map(|tc| tc.card.rank.index());
                }
                _ => {}
            }
        }
        Self {
            reserve_row,
            columns,
            free,
        }
    }

    fn cards_left(&self) -> usize {
        self.columns.iter().map(Vec::len).sum::<usize>()
            + self.free.iter().filter(|slot| slot.is_some()).count()
    }

    fn available(&self) -> Vec<(PileRef, u8)> {
        let mut out = Vec::with_capacity(COLUMNS + FREE_CARDS);
        for (col, cards) in self.columns.iter().enumerate() {
            if let Some(&rank) = cards.last() {
                out.push((PileRef::Tableau(u8::try_from(col).unwrap()), rank));
            }
        }
        let active = self.free.iter().rposition(Option::is_some);
        for (slot, &card) in self.free.iter().enumerate() {
            if (!self.reserve_row || active == Some(slot))
                && let Some(rank) = card
            {
                out.push((PileRef::Cell(u8::try_from(slot).unwrap()), rank));
            }
        }
        out
    }

    fn take(&mut self, pile: PileRef) {
        match pile {
            PileRef::Tableau(col) => {
                self.columns[usize::from(col)].pop();
            }
            PileRef::Cell(slot) => {
                self.free[usize::from(slot)] = None;
            }
            _ => {}
        }
    }

    fn legal_transitions(&self) -> Vec<(Move, Self)> {
        let available = self.available();
        let mut out = Vec::new();
        for (i, &(first, rank_a)) in available.iter().enumerate() {
            for &(second, rank_b) in &available[i + 1..] {
                if rank_a == rank_b {
                    let mut next = self.clone();
                    next.take(first);
                    next.take(second);
                    out.push((
                        Move::Remove {
                            first,
                            second: Some(second),
                        },
                        next,
                    ));
                }
            }
        }
        out
    }
}

impl RefBoard for NestorTable {
    fn is_won(&self) -> bool {
        self.columns.iter().all(Vec::is_empty) && self.free.iter().all(Option::is_none)
    }

    fn cards_left(&self) -> usize {
        NestorTable::cards_left(self)
    }

    fn legal_transitions(&self) -> Vec<(Move, Self)> {
        NestorTable::legal_transitions(self)
    }
}

impl Table for NestorTable {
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

pub(super) fn options(reserve_row: bool) -> GameOptions {
    GameOptions {
        nestor_reserve_row: reserve_row,
        ..GameOptions::DEFAULT
    }
}

pub(super) fn deal_nestor(reserve_row: bool, seed: u64) -> Box<dyn Game> {
    deal_with(NESTOR, seed, options(reserve_row))
}

/// Whether the plain reference search wins `piles`, `None` above `limit` positions.
pub(super) fn reference(reserve_row: bool, piles: &[PileSnapshot], limit: usize) -> Option<bool> {
    let result = search_reference(NestorTable::from_piles_with(reserve_row, piles), limit).0?;
    Some(result.is_ok())
}

struct ExactEngineTable(bool, Box<dyn Game>);

impl Table for ExactEngineTable {
    type Key = NestorTable;

    fn is_won(&self) -> bool {
        self.1.is_won()
    }

    fn successors(&self) -> impl Iterator<Item = Self> {
        let reserve_row = self.0;
        let moves = self.1.legal_moves();
        moves.into_iter().map(move |mv| {
            let mut next = self.1.fork();
            next.apply(mv).unwrap();
            Self(reserve_row, next)
        })
    }

    fn key_and_cards_left(&self) -> (NestorTable, usize) {
        let key = NestorTable::from_piles_with(self.0, &self.1.piles());
        let left = key.cards_left();
        (key, left)
    }
}

fn check_pinned_reference(reserve_row: bool, verdicts: &[bool; 200], won: usize) {
    for (seed, &expected) in (0u64..).zip(verdicts) {
        let mut game = deal_nestor(reserve_row, seed);
        let table = NestorTable::from_piles_with(reserve_row, &game.piles());
        let found = search_reference(table, 10_000).0.unwrap();
        assert_eq!(found.is_ok(), expected, "row {reserve_row} seed {seed}");
        if let Ok(moves) = found {
            for mv in moves {
                game.apply(mv).unwrap();
            }
            assert!(game.is_won(), "row {reserve_row} seed {seed}: no win");
        }
    }
    assert_eq!(verdicts.iter().filter(|&&winnable| winnable).count(), won);
}

#[test]
fn nestor_reference_table_matches_engine_rules() {
    for reserve_row in [false, true] {
        check_table_rules_with(NESTOR, options(reserve_row), |piles| {
            NestorTable::from_piles_with(reserve_row, piles)
        });
    }
}

#[test]
fn nestor_pinned_verdicts_match_plain_reference_search() {
    check_pinned_reference(false, &NESTOR_VERDICTS, 148);
}

#[test]
fn nestor_reserve_row_pinned_verdicts_match_plain_reference_search() {
    check_pinned_reference(true, &NESTOR_RESERVE_ROW_VERDICTS, 83);
}

fn assert_exhausted_on_engine(reserve_row: bool, seed: u64, limit: usize) {
    let start = ExactEngineTable(reserve_row, deal_nestor(reserve_row, seed));
    let verdict = can_win(start, limit);
    assert_eq!(verdict, Some(false), "row {reserve_row} seed {seed}");
}

#[test]
fn small_unwinnable_nestor_seeds_are_exhausted_directly_on_real_engine() {
    for seed in [19usize, 27, 39, 90, 111, 113, 142, 164] {
        assert!(!NESTOR_VERDICTS[seed]);
        assert_exhausted_on_engine(false, seed as u64, 2_000);
    }
    for seed in [18usize, 23, 45, 94, 120, 174] {
        assert!(NESTOR_VERDICTS[seed]);
        assert!(!NESTOR_RESERVE_ROW_VERDICTS[seed]);
        assert_exhausted_on_engine(true, seed as u64, 2_000);
    }
}

#[test]
#[ignore = "exhaustive real-engine cross-check of all unwinnable Nestor pinned seeds"]
fn all_unwinnable_nestor_pinned_seeds_are_exhausted_directly_on_real_engine() {
    for (reserve_row, verdicts) in [
        (false, &NESTOR_VERDICTS),
        (true, &NESTOR_RESERVE_ROW_VERDICTS),
    ] {
        for (seed, _) in (0u64..).zip(verdicts).filter(|&(_, &expected)| !expected) {
            assert_exhausted_on_engine(reserve_row, seed, 10_000);
        }
    }
}
