//! Words and stores that are damaged on purpose: none may turn into a position or a proof.

use super::*;
use crate::rng::SplitMix64;
use crate::solver_models::packed::Word as PackedWord;
use crate::solver_models::search::run_stored;
use crate::solver_models::tests::Faults;

#[test]
fn a_flipped_bit_anywhere_is_never_taken_for_a_position() {
    let root = dealt(3);
    let layout = ClassicLayout::of(&root).unwrap();
    CONTRACT.refuses_flipped_bits(&layout, &root, Word::BITS, Code::with_flipped_bit);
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
        too_high.foundations.set_height(suit, RANKS + 1);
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
            u64::try_from(root.columns.len(0) + 1).unwrap()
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

#[test]
fn a_damaged_or_lost_position_ends_the_search_without_a_proof() {
    let root = dead_end();
    assert!(matches!(
        run(Strategy::BestFirst, &root, 1_000, NO_HOOKS).outcome,
        Outcome::Exhausted(_)
    ));
    let faults = Faults {
        damage: |code: &Code| code.with_flipped_bit(0),
        restores: &[0],
        keeps: &[0],
    };
    CONTRACT.check_faults(&root, &faults, |faulty| {
        run_stored(&root, |_| Some(faulty), 1_000, NO_HOOKS)
    });
}
