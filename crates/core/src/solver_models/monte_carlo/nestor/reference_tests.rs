//! Plain reference search for Nestor, written directly from the game rules (eight columns of
//! ranks and four single open reserve slots, with no pruning, no move ordering tricks and no
//! solver model). Every Nestor solver idea is compared against it.

use super::super::reference_tests::{RefBoard, search_reference};
use crate::game::{Game, Variant, deal};
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::tests::{Table, can_win, check_table_rules};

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

/// Literal table state of Nestor (default rules): eight columns of ranks bottom to top and four
/// single open reserve slots.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) struct NestorTable {
    columns: [Vec<u8>; COLUMNS],
    free: [Option<u8>; FREE_CARDS],
}

impl NestorTable {
    pub(super) fn from_piles(piles: &[PileSnapshot]) -> Self {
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
        Self { columns, free }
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
        for (slot, &card) in self.free.iter().enumerate() {
            if let Some(rank) = card {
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

struct ExactEngineTable(Box<dyn Game>);

impl Table for ExactEngineTable {
    type Key = NestorTable;

    fn is_won(&self) -> bool {
        self.0.is_won()
    }

    fn successors(&self) -> impl Iterator<Item = Self> {
        let moves = self.0.legal_moves();
        moves.into_iter().map(|mv| {
            let mut next = self.0.fork();
            next.apply(mv).unwrap();
            Self(next)
        })
    }

    fn key_and_cards_left(&self) -> (NestorTable, usize) {
        let key = NestorTable::from_piles(&self.0.piles());
        let left = key.cards_left();
        (key, left)
    }
}

#[test]
fn nestor_reference_table_matches_engine_rules() {
    check_table_rules(NESTOR, NestorTable::from_piles);
}

#[test]
fn nestor_pinned_verdicts_match_plain_reference_search() {
    let mut won = 0usize;
    let mut lost = 0usize;
    for (seed, &expected) in NESTOR_VERDICTS.iter().enumerate() {
        let seed = u64::try_from(seed).unwrap();
        let game = deal(NESTOR, seed);
        let (result, _nodes) = search_reference(NestorTable::from_piles(&game.piles()), 10_000);
        match result.unwrap_or_else(|| panic!("Nestor seed {seed} exceeded reference limit")) {
            Ok(moves) => {
                assert!(expected, "Nestor seed {seed}: expected unwinnable, got win");
                let mut replay = deal(NESTOR, seed);
                for mv in moves {
                    replay.apply(mv).unwrap();
                }
                assert!(replay.is_won(), "Nestor seed {seed}: replay did not win");
                won += 1;
            }
            Err(()) => {
                assert!(!expected, "Nestor seed {seed}: expected winnable, got lost");
                lost += 1;
            }
        }
    }
    assert_eq!((won, lost), (148, 52));
}

#[test]
fn small_unwinnable_nestor_seeds_are_exhausted_directly_on_real_engine() {
    for seed in [19u64, 27, 39, 90, 111, 113, 142, 164] {
        assert!(!NESTOR_VERDICTS[usize::try_from(seed).unwrap()]);
        assert_eq!(
            can_win(ExactEngineTable(deal(NESTOR, seed)), 2_000),
            Some(false),
            "Nestor seed {seed}: real engine search disagreed"
        );
    }
}

#[test]
#[ignore = "exhaustive real-engine cross-check of all 52 unwinnable Nestor pinned seeds"]
fn all_unwinnable_nestor_pinned_seeds_are_exhausted_directly_on_real_engine() {
    for (seed, &expected) in NESTOR_VERDICTS.iter().enumerate() {
        if expected {
            continue;
        }
        let seed = u64::try_from(seed).unwrap();
        assert_eq!(
            can_win(ExactEngineTable(deal(NESTOR, seed)), 10_000),
            Some(false),
            "Nestor seed {seed}: real engine search disagreed"
        );
    }
}
