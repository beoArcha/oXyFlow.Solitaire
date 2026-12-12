//! Words and stores that are damaged on purpose: none may turn into a position or a proof.

use super::*;
use crate::solver::packed::Word as PackedWord;
use crate::solver::search::run_stored;
use std::cell::Cell;

/// More calls than any search here makes.
const NEVER: u32 = u32::MAX;

#[test]
fn a_flipped_bit_anywhere_is_never_taken_for_a_position() {
    for draw in DRAWS {
        let root = dealt(draw, 3);
        let layout = Layout::of(&root).unwrap();
        let packed = layout.encode(&root).unwrap();
        for bit in 0..Word::BITS {
            assert!(
                layout.decode(packed.with_flipped_bit(bit)).is_none(),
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
        let mut writer = Writer::<Word>::default();
        writer.put(64, rng.next_u64());
        let rest = PAYLOAD_BITS - 64;
        writer.put(rest, rng.next_u64() >> (64 - rest));
        assert!(layout.decode(writer.seal(PAYLOAD_BITS).unwrap()).is_none());
    }
}

/// Packs `position`, which no game can reach, with a right check: only its fields can give it away.
fn refuses(layout: &Layout, position: &Position) -> bool {
    layout.decode(layout.encode(position).unwrap()).is_none()
}

#[test]
fn a_foundation_higher_than_its_suit_is_refused_though_every_card_has_a_place() {
    let won: Vec<PileSnapshot> = (0..4_u8)
        .zip("CDHS".chars())
        .map(|(i, suit)| pile(PileRef::Foundation(i), "", &run_of(suit, 1)))
        .collect();
    for draw in DRAWS {
        let layout = Layout::of(&dealt(draw, 1)).unwrap();
        let won = Position::from_piles(draw, &won).unwrap();
        assert_comes_back(&layout, &won);
        for suit in 0..SUITS {
            let mut too_high = won.clone();
            too_high.found[suit] = RANKS + 1;
            assert!(refuses(&layout, &too_high), "{draw:?} suit {suit}");
        }
    }
}

/// A column whose first face-up card could be taken for one more face-down card.
fn column_with_a_run(position: &Position) -> Option<usize> {
    (0..COLUMNS).find(|&column| {
        let hidden = position.hidden[column];
        (1..COLUMNS - 1).contains(&hidden) && position.len[column] - hidden > 1
    })
}

#[test]
fn a_column_with_more_face_down_cards_than_the_root_is_refused() {
    for draw in DRAWS {
        let mut root = dealt(draw, 1);
        while column_with_a_run(&root).is_none() {
            let mut steps = crate::solver::search::StepBuf::new();
            root.steps(&mut steps);
            root.apply(steps.get(0).unwrap());
        }
        let layout = Layout::of(&root).unwrap();
        assert_comes_back(&layout, &root);
        let mut turned_down = root.clone();
        turned_down.hidden[column_with_a_run(&root).unwrap()] += 1;
        assert!(refuses(&layout, &turned_down), "{draw:?}");
    }
}

/// Loses one position when it is kept and damages the word of one when it is restored, each after
/// so many that go well.
struct Faulty {
    layout: Layout,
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
            layout: Layout::of(root)?,
            keeps_left: Cell::new(keeps_left),
            restores_left: Cell::new(restores_left),
        })
    };
    run_stored(root, faulty, BUDGET, NO_FINISH)
}

#[test]
fn a_damaged_position_ends_the_search_without_a_proof() {
    let root = dealt(DrawCount::One, UNWINNABLE_SEED);
    assert!(matches!(search(&root).outcome, Outcome::Exhausted(_)));
    for restores_left in [0, 1, 50] {
        let searched = search_with_fault(&root, NEVER, restores_left);
        assert!(matches!(searched.outcome, Outcome::OutOfBudget));
        assert!(searched.nodes < BUDGET);
    }
}

/// The first position kept is the root, so every later one is a child.
#[test]
fn a_position_that_cannot_be_kept_ends_the_search_without_a_proof() {
    let root = dealt(DrawCount::One, UNWINNABLE_SEED);
    assert!(matches!(search(&root).outcome, Outcome::Exhausted(_)));
    for keeps_left in [0, 1, 2, 50, 1_000] {
        let searched = search_with_fault(&root, keeps_left, NEVER);
        assert!(
            matches!(searched.outcome, Outcome::OutOfBudget),
            "{keeps_left}"
        );
        assert_eq!(searched.nodes, u64::from(keeps_left));
    }
}
