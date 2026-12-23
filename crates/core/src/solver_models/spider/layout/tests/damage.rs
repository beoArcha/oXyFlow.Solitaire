//! Codes and stores that are damaged on purpose: none may turn into a position or a win.

use super::*;
use crate::rng::SplitMix64;
use crate::solver_models::search::{WeightedConfig, weighted_best_first_search};
use crate::solver_models::tests::Faults;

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
    let mut dealt_twice = root.clone();
    dealt_twice.deal_row();
    dealt_twice.deal_row();
    for position in [root, dealt_twice] {
        CONTRACT.refuses_flipped_bits(&layout, &position, Code::BITS, Code::with_flipped_bit);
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

    let root_hidden: [usize; COLUMNS] =
        std::array::from_fn(|c| usize::from(root.columns.hidden(c)));

    let mut bad_stock = base;
    write_meta(
        &mut bad_stock,
        root_hidden,
        root.stock_len + 1,
        root.removed,
    );
    assert!(layout.decode(Code::from_payload(bad_stock)).is_none());

    let mut bad_removed = base;
    write_meta(
        &mut bad_removed,
        root_hidden,
        root.stock_len,
        RUNS_TO_WIN + 1,
    );
    assert!(layout.decode(Code::from_payload(bad_removed)).is_none());

    let mut with_removed = root.clone();
    with_removed.removed = 1;
    let with_removed_hidden: [usize; COLUMNS] =
        std::array::from_fn(|c| usize::from(with_removed.columns.hidden(c)));
    let rem_layout = Layout::of(&with_removed).unwrap();
    let mut lowered_removed = payload_of(rem_layout.encode(&with_removed).unwrap());
    write_meta(
        &mut lowered_removed,
        with_removed_hidden,
        with_removed.stock_len,
        0,
    );
    assert!(
        rem_layout
            .decode(Code::from_payload(lowered_removed))
            .is_none()
    );

    let mut bad_hidden = base;
    let mut higher_hidden = root_hidden;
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
    let slot = changed_hidden.columns.mut_card_for_test(0, 0);
    *slot = (*slot + 1) % DECK_FACES;
    assert!(layout.encode(&changed_hidden).is_none());

    let mut changed_stock = root.clone();
    changed_stock.stock[0] = (changed_stock.stock[0] + 1) % DECK_FACES;
    assert!(layout.encode(&changed_stock).is_none());

    let other_deal = dealt(SuitCount::Four, 6);
    assert!(layout.encode(&other_deal).is_none());
}

#[test]
fn a_damaged_or_lost_position_ends_the_search_without_a_win() {
    let root = dealt(SuitCount::Two, 286);
    let config = WeightedConfig {
        g_weight: 4,
        children: 8,
    };
    let faults = Faults {
        damage: |code: &Code| code.with_flipped_bit(0),
        restores: &[0],
        keeps: &[0],
    };
    CONTRACT.check_faults(&root, &faults, |faulty| {
        weighted_best_first_search(&root, &[], Some(&faulty), 1, 5_000, config, NO_HOOKS)
            .into_searched()
    });
}
