//! Words and stores that are damaged on purpose: none may turn into a position or a proof.

use super::*;
use crate::rng::SplitMix64;
use crate::solver_models::packed::Word as PackedWord;
use crate::solver_models::search::run_stored;
use crate::solver_models::tests::Faults;

#[test]
fn a_flipped_bit_anywhere_is_never_taken_for_a_position() {
    for draw in DRAWS {
        let root = dealt(draw, 3);
        let layout = Layout::<Word>::of(&root).unwrap();
        CONTRACT.refuses_flipped_bits(&layout, &root, Word::BITS, Code::with_flipped_bit);

        let any_empty = GameOptions {
            klondike_passes: StockPasses::Three,
            klondike_any_empty: true,
            ..GameOptions::DEFAULT
        };
        let root_192 = dealt_with(draw, 3, any_empty);
        let layout_192 = Layout::<Word192>::of(&root_192).unwrap();
        CONTRACT_192.refuses_flipped_bits(
            &layout_192,
            &root_192,
            Word192::BITS,
            Code192::with_flipped_bit,
        );
    }
}

#[test]
fn a_damaged_payload_with_a_right_check_is_refused_or_read_without_a_panic() {
    let mut rng = SplitMix64::new(4);
    let layout = Layout::<Word>::of(&dealt(DrawCount::Three, 4)).unwrap();
    for _ in 0..100_000 {
        let mut writer = Writer::<Word>::default();
        writer.put(64, rng.next_u64());
        let rest = PAYLOAD_BITS - 64;
        writer.put(rest, rng.next_u64() >> (64 - rest));
        assert!(layout.decode(writer.seal(PAYLOAD_BITS).unwrap()).is_none());
    }

    let any_empty = GameOptions {
        klondike_any_empty: true,
        ..GameOptions::DEFAULT
    };
    let layout_192 = Layout::<Word192>::of(&dealt_with(DrawCount::Three, 4, any_empty)).unwrap();
    for _ in 0..100_000 {
        let mut writer = Writer::<Word192>::default();
        writer.put(64, rng.next_u64());
        writer.put(64, rng.next_u64());
        let rest = PAYLOAD_BITS_192 - 128;
        writer.put(rest, rng.next_u64() >> (64 - rest));
        assert!(
            layout_192
                .decode(writer.seal(PAYLOAD_BITS_192).unwrap())
                .is_none()
        );
    }
}

/// Packs `position`, which no game can reach, with a right check: only its fields can give it away.
fn refuses<W: KlondikeWord>(layout: &Layout<W>, position: &Position) -> bool {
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
            too_high.foundations.set_height(suit, RANKS + 1);
            assert!(refuses(&layout, &too_high), "{draw:?} suit {suit}");
        }
    }
}

/// A column whose first face-up card could be taken for one more face-down card.
fn column_with_a_run(position: &Position) -> Option<usize> {
    (0..COLUMNS).find(|&column| {
        let hidden = usize::from(position.columns.hidden(column));
        (1..COLUMNS - 1).contains(&hidden) && position.columns.len(column) - hidden > 1
    })
}

#[test]
fn a_column_with_more_face_down_cards_than_the_root_is_refused() {
    for draw in DRAWS {
        let mut root = dealt(draw, 1);
        while column_with_a_run(&root).is_none() {
            let mut steps = crate::solver_models::search::StepBuf::new();
            root.steps(&mut steps);
            root.apply(steps.get(0).unwrap());
        }
        let layout = Layout::of(&root).unwrap();
        assert_comes_back(&layout, &root);
        let mut turned_down = root.clone();
        let column = column_with_a_run(&root).unwrap();
        let hidden = turned_down.columns.hidden(column);
        turned_down.columns.set_hidden_for_test(column, hidden + 1);
        assert!(refuses(&layout, &turned_down), "{draw:?}");
    }
}

#[test]
fn a_damaged_or_lost_position_ends_the_search_without_a_proof() {
    let root = dealt(DrawCount::One, UNWINNABLE_SEED);
    assert!(matches!(search(&root).outcome, Outcome::Exhausted(_)));
    let faults = Faults {
        damage: |code: &Code| code.with_flipped_bit(0),
        restores: &[0, 1, 50],
        keeps: &[0, 1, 2, 50, 1_000],
    };
    CONTRACT.check_faults(&root, &faults, |faulty| {
        run_stored(&root, |_| Some(faulty), BUDGET, NO_HOOKS)
    });

    let any_empty_one = GameOptions {
        klondike_passes: StockPasses::One,
        klondike_any_empty: true,
        ..GameOptions::DEFAULT
    };
    let faults_192 = Faults {
        damage: |code: &Code192| code.with_flipped_bit(0),
        restores: &[0, 1, 50],
        keeps: &[0, 1, 2, 50, 1_000],
    };
    let root_192 = dealt_with(DrawCount::One, UNWINNABLE_SEED, any_empty_one);
    CONTRACT_192.check_faults(&root_192, &faults_192, |faulty| {
        run_stored(&root_192, |_| Some(faulty), BUDGET, NO_HOOKS)
    });
}
