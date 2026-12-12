//! Codes and stores that are damaged on purpose: none may turn into a position or a win.

use super::*;
use crate::solver::search::{PrunedOutcome, WeightedConfig, weighted_best_first_search};
use std::cell::Cell;

const NEVER: u32 = u32::MAX;
const RANDOM_TRIALS: usize = 100_000;

fn payload_of(code: Code) -> [u8; PAYLOAD_BYTES] {
    let mut payload = [0_u8; PAYLOAD_BYTES];
    payload.copy_from_slice(&code.0[..PAYLOAD_BYTES]);
    payload
}

fn write_meta(payload: &mut [u8; PAYLOAD_BYTES], hidden: [usize; COLUMNS], stock: usize, rem: u8) {
    let mut meta = 0_u64;
    for (column, &down) in hidden.iter().enumerate() {
        meta |= (down as u64) << (column as u32 * HIDDEN_BITS);
    }
    meta |= (stock as u64) << STOCK_SHIFT;
    meta |= u64::from(rem) << REMOVED_SHIFT;
    payload[META_OFFSET..META_OFFSET + META_BYTES]
        .copy_from_slice(&meta.to_le_bytes()[..META_BYTES]);
}

#[test]
fn a_flipped_bit_anywhere_is_never_taken_for_a_position() {
    let root = dealt(SuitCount::Four, 3);
    let layout = Layout::of(&root).unwrap();
    let code = layout.encode(&root).unwrap();
    for bit in 0..Code::BITS {
        assert!(
            layout.decode(code.with_flipped_bit(bit)).is_none(),
            "root bit {bit}"
        );
    }
    let mut dealt_twice = root.clone();
    dealt_twice.deal_row();
    dealt_twice.deal_row();
    let mid_code = layout.encode(&dealt_twice).unwrap();
    for bit in 0..Code::BITS {
        assert!(
            layout.decode(mid_code.with_flipped_bit(bit)).is_none(),
            "mid bit {bit}"
        );
    }
}

#[test]
fn an_all_zero_code_is_refused() {
    let layout = Layout::of(&dealt(SuitCount::Four, 0)).unwrap();
    assert!(layout.decode(Code([0; CODE_BYTES])).is_none());
}

#[test]
fn a_damaged_payload_with_a_right_check_is_refused_without_a_panic() {
    let mut rng = SplitMix64::new(4);
    let layout = Layout::of(&dealt(SuitCount::Four, 4)).unwrap();
    for _ in 0..RANDOM_TRIALS {
        let mut payload = [0_u8; PAYLOAD_BYTES];
        for chunk in payload.chunks_mut(size_of::<u64>()) {
            let word = rng.next_u64().to_le_bytes();
            chunk.copy_from_slice(&word[..chunk.len()]);
        }
        assert!(layout.decode(Code::from_payload(payload)).is_none());
    }
}

#[test]
fn invalid_fields_with_a_right_check_are_refused() {
    let root = dealt(SuitCount::Four, 2);
    let layout = Layout::of(&root).unwrap();
    let base = payload_of(layout.encode(&root).unwrap());

    let mut bad_stock = base;
    write_meta(
        &mut bad_stock,
        root.hidden,
        root.stock_len + 1,
        root.removed,
    );
    assert!(layout.decode(Code::from_payload(bad_stock)).is_none());

    let mut bad_removed = base;
    write_meta(
        &mut bad_removed,
        root.hidden,
        root.stock_len,
        RUNS_TO_WIN + 1,
    );
    assert!(layout.decode(Code::from_payload(bad_removed)).is_none());

    let mut with_removed = root.clone();
    with_removed.removed = 1;
    let rem_layout = Layout::of(&with_removed).unwrap();
    let mut lowered_removed = payload_of(rem_layout.encode(&with_removed).unwrap());
    write_meta(
        &mut lowered_removed,
        with_removed.hidden,
        with_removed.stock_len,
        0,
    );
    assert!(
        rem_layout
            .decode(Code::from_payload(lowered_removed))
            .is_none()
    );

    let mut bad_hidden = base;
    let mut higher_hidden = root.hidden;
    higher_hidden[0] += 1;
    write_meta(&mut bad_hidden, higher_hidden, root.stock_len, root.removed);
    assert!(layout.decode(Code::from_payload(bad_hidden)).is_none());

    let mut bad_total = base;
    bad_total[FACE_UP_LEN_OFFSET] += 1;
    assert!(layout.decode(Code::from_payload(bad_total)).is_none());

    let mut bad_card = base;
    bad_card[0] = (bad_card[0] & !CARD_MASK) | DECK_FACES;
    assert!(layout.decode(Code::from_payload(bad_card)).is_none());

    let mut trailing_slot = base;
    let last_group = (COLUMNS / CARDS_PER_GROUP) * BYTES_PER_GROUP;
    trailing_slot[last_group + 1] |= 1 << FOUR_BIT_SHIFT;
    assert!(layout.decode(Code::from_payload(trailing_slot)).is_none());

    let mut trailing_byte = base;
    trailing_byte[CARD_BYTES - 1] = 1;
    assert!(layout.decode(Code::from_payload(trailing_byte)).is_none());
}

#[test]
fn positions_with_changed_hidden_cards_or_stock_are_not_encoded() {
    let root = dealt(SuitCount::Four, 5);
    let layout = Layout::of(&root).unwrap();

    let mut changed_hidden = root.clone();
    changed_hidden.cols[0][0] = (changed_hidden.cols[0][0] + 1) % DECK_FACES;
    assert!(layout.encode(&changed_hidden).is_none());

    let mut changed_stock = root.clone();
    changed_stock.stock[0] = (changed_stock.stock[0] + 1) % DECK_FACES;
    assert!(layout.encode(&changed_stock).is_none());

    let other_deal = dealt(SuitCount::Four, 6);
    assert!(layout.encode(&other_deal).is_none());
}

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

#[test]
fn a_damaged_code_or_failed_keep_ends_weighted_search_as_out_of_budget() {
    let root = dealt(SuitCount::Two, 286);
    let config = WeightedConfig {
        g_weight: 4,
        children: 8,
    };

    let faulty_restore = Faulty {
        layout: Layout::of(&root).unwrap(),
        keeps_left: Cell::new(NEVER),
        restores_left: Cell::new(0),
    };
    let on_restore = weighted_best_first_search(
        &root,
        &[],
        Some(&faulty_restore),
        1,
        5_000,
        config,
        NO_FINISH,
    );
    assert!(matches!(on_restore.outcome, PrunedOutcome::OutOfBudget));
    assert_eq!(on_restore.nodes, 1);

    let faulty_keep = Faulty {
        layout: Layout::of(&root).unwrap(),
        keeps_left: Cell::new(0),
        restores_left: Cell::new(NEVER),
    };
    let on_keep =
        weighted_best_first_search(&root, &[], Some(&faulty_keep), 1, 5_000, config, NO_FINISH);
    assert!(matches!(on_keep.outcome, PrunedOutcome::OutOfBudget));
    assert_eq!(on_keep.nodes, 1);
}
