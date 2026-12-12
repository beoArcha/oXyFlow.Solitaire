//! Words and stores that are damaged on purpose: none may turn into a position or a proof.

use super::*;
use crate::solver::packed::Word as PackedWord;
use crate::solver::search::run_stored;
use std::cell::Cell;

const NEVER: u32 = u32::MAX;

#[test]
fn a_flipped_bit_anywhere_is_never_taken_for_a_position() {
    let root = dealt(3);
    let layout = ClassicLayout::of(&root).unwrap();
    let packed = layout.encode(&root).unwrap();
    for bit in 0..Word::BITS {
        assert!(
            layout.decode(packed.with_flipped_bit(bit)).is_none(),
            "{bit}"
        );
    }
}

#[test]
fn a_damaged_payload_with_a_right_check_is_refused_or_read_without_a_panic() {
    let mut rng = SplitMix64::new(4);
    let layout = ClassicLayout::of(&dealt(4)).unwrap();
    let payload = ClassicLayout::PAYLOAD_BITS;
    for _ in 0..100_000 {
        let mut writer = Writer::<Word>::default();
        writer.put(64, rng.next_u64());
        writer.put(64, rng.next_u64());
        let rest = payload - 128;
        writer.put(rest, rng.next_u64() >> (64 - rest));
        assert!(layout.decode(writer.seal(payload).unwrap()).is_none());
    }
}

fn refuses(layout: &ClassicLayout, position: &Position) -> bool {
    layout.decode(layout.encode(position).unwrap()).is_none()
}

#[test]
fn a_foundation_higher_than_its_suit_is_refused_though_every_card_has_a_place() {
    let won: Vec<PileSnapshot> = (0..4_u8)
        .zip("CDHS".chars())
        .map(|(i, suit)| pile(PileRef::Foundation(i), "", &run_of(suit, 1)))
        .collect();
    let layout = ClassicLayout::of(&dealt(1)).unwrap();
    let won =
        Position::from_piles(FreeCellRules::Classic, FreeCellCells::Four.count(), &won).unwrap();
    assert_comes_back(&layout, &won);
    for suit in 0..SUITS {
        let mut too_high = won.clone();
        too_high.found[suit] = RANKS + 1;
        assert!(refuses(&layout, &too_high), "suit {suit}");
    }
}

#[test]
fn a_column_prefix_longer_than_the_root_and_a_cell_past_deck_are_refused() {
    let root = dealt(1);
    let layout = ClassicLayout::of(&root).unwrap();
    let payload = ClassicLayout::PAYLOAD_BITS;

    let mut bad_prefix = Writer::<Word>::default();
    for _ in 0..SUITS {
        bad_prefix.put(FOUNDATION_BITS, 0);
    }
    for column in 0..8 {
        let state = if column == 0 {
            u64::try_from(root.len[0] + 1).unwrap()
        } else {
            EMPTY_COLUMN
        };
        bad_prefix.put(COLUMN_BITS, state);
    }
    for _ in 0..4 {
        bad_prefix.put(CELL_BITS, EMPTY_CELL);
    }
    bad_prefix.put(ALTERNATING_PARENT_BITS, 0);
    assert!(layout.decode(bad_prefix.seal(payload).unwrap()).is_none());

    let mut bad_cell = Writer::<Word>::default();
    for _ in 0..SUITS {
        bad_cell.put(FOUNDATION_BITS, 0);
    }
    for _ in 0..8 {
        bad_cell.put(COLUMN_BITS, EMPTY_COLUMN);
    }
    bad_cell.put(CELL_BITS, EMPTY_CELL + 1);
    for _ in 1..4 {
        bad_cell.put(CELL_BITS, EMPTY_CELL);
    }
    bad_cell.put(ALTERNATING_PARENT_BITS, 0);
    assert!(layout.decode(bad_cell.seal(payload).unwrap()).is_none());
}

struct Faulty {
    layout: ClassicLayout,
    keeps_left: Cell<u32>,
    restores_left: Cell<u32>,
}

fn is_the_last(left: &Cell<u32>) -> bool {
    let before = left.get();
    left.set(before.wrapping_sub(1));
    before == 0
}

impl StateCodec<Position> for Faulty {
    type Code = Code;

    fn encode(&self, position: &Position) -> Option<Code> {
        if is_the_last(&self.keeps_left) {
            return None;
        }
        StateCodec::encode(&self.layout, position)
    }

    fn decode(&self, code: &Code) -> Option<Position> {
        if is_the_last(&self.restores_left) {
            return StateCodec::decode(&self.layout, &code.with_flipped_bit(0));
        }
        StateCodec::decode(&self.layout, code)
    }
}

fn search_with_fault(root: &Position, keeps_left: u32, restores_left: u32) -> Searched {
    let faulty = |root: &Position| {
        Some(Faulty {
            layout: ClassicLayout::of(root)?,
            keeps_left: Cell::new(keeps_left),
            restores_left: Cell::new(restores_left),
        })
    };
    run_stored(root, faulty, 1_000, NO_FINISH)
}

#[test]
fn a_damaged_position_ends_the_search_without_a_proof() {
    let root = dead_end();
    assert!(matches!(
        run(Strategy::BestFirst, &root, 1_000, NO_FINISH).outcome,
        Outcome::Exhausted(_)
    ));
    let searched = search_with_fault(&root, NEVER, 0);
    assert!(matches!(searched.outcome, Outcome::OutOfBudget));
    assert!(searched.nodes < 1_000);
}

#[test]
fn a_position_that_cannot_be_kept_ends_the_search_without_a_proof() {
    let root = dead_end();
    assert!(matches!(
        run(Strategy::BestFirst, &root, 1_000, NO_FINISH).outcome,
        Outcome::Exhausted(_)
    ));
    let searched = search_with_fault(&root, 0, NEVER);
    assert!(matches!(searched.outcome, Outcome::OutOfBudget));
    assert_eq!(searched.nodes, 0);
}
