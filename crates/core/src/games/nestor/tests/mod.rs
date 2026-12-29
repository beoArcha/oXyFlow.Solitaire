//! Unit tests for every Nestor rule: provably terminating deal with no duplicate rank in any
//! column across 10,000 seeds and an adversarial sticking deck, golden deal, all three pair kinds,
//! refusals leaving state unchanged, undo/redo, save/restore, win, stuck, forced finish, hints and
//! hidden-variant status.

use std::collections::HashSet;

use super::setup::deal_from_deck;
use super::{COLUMN_HEIGHT, COLUMNS, FREE_CARDS, Nestor};
use crate::card::{Card, CardId, Rank, Suit};
use crate::deck;
use crate::game::{Catalog, Game, GameFamily, GameOptions, HintKnowledge, Variant};
use crate::moves::{Move, MoveError};
use crate::notation::{card_code, move_code};
use crate::pile::PileRef;
use crate::session::Session;

fn card(id: u16, suit: Suit, rank: Rank) -> Card {
    Card {
        id: CardId(id),
        suit,
        rank,
    }
}

fn col(index: u8) -> PileRef {
    PileRef::Tableau(index)
}

fn free(index: u8) -> PileRef {
    PileRef::Cell(index)
}

fn pair(first: PileRef, second: PileRef) -> Move {
    Move::Remove {
        first,
        second: Some(second),
    }
}

fn empty_columns() -> [Vec<Card>; COLUMNS] {
    std::array::from_fn(|_| Vec::new())
}

fn assert_valid_deal(game: &Nestor, context: &str) {
    let mut seen_ids = HashSet::new();
    for (col_idx, column) in game.columns.iter().enumerate() {
        assert_eq!(column.len(), COLUMN_HEIGHT, "{context}: col {col_idx}");
        let mut ranks = HashSet::new();
        for card in column {
            assert!(
                ranks.insert(card.rank),
                "{context}: duplicate rank {:?} in col {col_idx}",
                card.rank
            );
            assert!(seen_ids.insert(card.id.0), "{context}: duplicate card id");
        }
    }
    for (slot_idx, slot) in game.free.iter().enumerate() {
        let card = slot.expect("every free card slot is dealt");
        assert!(
            seen_ids.insert(card.id.0),
            "{context}: duplicate id in free {slot_idx}"
        );
    }
    assert_eq!(seen_ids.len(), 52, "{context}: expected 52 unique cards");
    assert!(game.foundation.is_empty(), "{context}: foundation empty");
}

fn format_deal(game: &Nestor) -> String {
    let mut lines = Vec::new();
    for (index, column) in game.columns.iter().enumerate() {
        let cards: Vec<String> = column.iter().copied().map(card_code).collect();
        lines.push(format!("T{}: {}", index + 1, cards.join(" ")));
    }
    let frees: Vec<String> = game
        .free
        .iter()
        .enumerate()
        .map(|(index, slot)| format!("R{}: {}", index + 1, card_code(slot.unwrap())))
        .collect();
    lines.extend(frees);
    lines.join("\n")
}

#[test]
fn ten_thousand_seeds_deal_valid_boards_without_duplicate_ranks() {
    for seed in 0..10_000_u64 {
        let game = Nestor::deal(seed, GameOptions::DEFAULT);
        assert_valid_deal(&game, &format!("seed {seed}"));
    }
}

#[test]
fn adversarial_deck_that_sticks_the_naive_method_still_deals_cleanly() {
    let full_deck = deck::standard();
    let pick = |rank: Rank, suit: Suit| -> Card {
        full_deck
            .iter()
            .copied()
            .find(|card| card.rank == rank && card.suit == suit)
            .unwrap()
    };
    let mut deck_order = Vec::with_capacity(52);
    let body_ranks = [
        Rank::Three,
        Rank::Four,
        Rank::Five,
        Rank::Six,
        Rank::Seven,
        Rank::Eight,
        Rank::Nine,
        Rank::Ten,
        Rank::Jack,
        Rank::Queen,
    ];
    let mut pool = Vec::new();
    for rank in body_ranks {
        for suit in Suit::ALL {
            pool.push(pick(rank, suit));
        }
    }
    pool.push(pick(Rank::King, Suit::Clubs));
    pool.push(pick(Rank::King, Suit::Diamonds));
    for column in 0..7 {
        for row in 0..6 {
            let index = row * 7 + column;
            deck_order.push(pool[index]);
        }
    }
    for suit in Suit::ALL {
        deck_order.push(pick(Rank::Ace, suit));
    }
    for suit in Suit::ALL {
        deck_order.push(pick(Rank::Two, suit));
    }
    deck_order.push(pick(Rank::King, Suit::Hearts));
    deck_order.push(pick(Rank::King, Suit::Spades));

    assert_eq!(deck_order.len(), 52);
    let mut naive_stuck = false;
    let mut naive_cols: [Vec<Card>; COLUMNS] = std::array::from_fn(|_| Vec::new());
    let mut naive_rest = deck_order.clone();
    'outer: for column in &mut naive_cols {
        while column.len() < COLUMN_HEIGHT {
            let Some(pos) = naive_rest
                .iter()
                .position(|card| !column.iter().any(|placed| placed.rank == card.rank))
            else {
                naive_stuck = true;
                break 'outer;
            };
            column.push(naive_rest.remove(pos));
        }
    }
    assert!(
        naive_stuck,
        "the adversarial deck must stick the naive deal"
    );
    let (columns, free) = deal_from_deck(deck_order);
    let game = Nestor::from_parts(columns, free, Vec::new());
    assert_valid_deal(&game, "adversarial deck");
}

#[test]
fn same_seed_gives_same_deal_and_golden_deal_is_pinned() {
    let game = Nestor::deal(42, GameOptions::DEFAULT);
    assert_eq!(game.piles(), Nestor::deal(42, GameOptions::DEFAULT).piles());
    assert_ne!(game.piles(), Nestor::deal(43, GameOptions::DEFAULT).piles());
    let actual = format_deal(&game);
    assert_eq!(actual, GOLDEN_DEAL_42, "actual:\n{actual}");
}

const GOLDEN_DEAL_42: &str = "\
T1: QC 3H KC AS 2S TD
T2: AC KD 5C 8S JH 2H
T3: AH 4S 6H 5D 2D 7D
T4: 5S 6D AD 2C 8H 4D
T5: 8C 7H KS TS 4H 3D
T6: TH JS 4C 6S 7S 3S
T7: 8D QD 9S KH 5H 6C
T8: QS 9D JD 3C TC 7C
R1: 9H
R2: QH
R3: 9C
R4: JC";

#[test]
fn all_three_pair_kinds_are_accepted_in_either_order_and_listed_once() {
    let mut columns = empty_columns();
    columns[0].push(card(0, Suit::Clubs, Rank::Seven));
    columns[1].push(card(1, Suit::Diamonds, Rank::Seven));
    columns[2].push(card(2, Suit::Clubs, Rank::Nine));
    let mut free_slots = [None; FREE_CARDS];
    free_slots[0] = Some(card(3, Suit::Hearts, Rank::Nine));
    free_slots[1] = Some(card(4, Suit::Clubs, Rank::Ace));
    free_slots[2] = Some(card(5, Suit::Spades, Rank::Ace));
    let game = Nestor::from_parts(columns, free_slots, Vec::new());

    assert_eq!(
        game.legal_moves(),
        vec![
            pair(col(0), col(1)),
            pair(col(2), free(0)),
            pair(free(1), free(2))
        ]
    );

    let cases = [
        (col(0), col(1)),
        (col(1), col(0)),
        (col(2), free(0)),
        (free(0), col(2)),
        (free(1), free(2)),
        (free(2), free(1)),
    ];
    for (first, second) in cases {
        let mut copy = game.clone();
        assert_eq!(
            copy.apply(pair(first, second)),
            Ok(()),
            "{first:?} {second:?}"
        );
        assert_eq!(copy.foundation.len(), 2);
    }
}

#[test]
fn illegal_moves_are_refused_without_changing_state() {
    let mut columns = empty_columns();
    columns[0] = vec![
        card(0, Suit::Clubs, Rank::Queen),
        card(1, Suit::Hearts, Rank::King),
    ];
    columns[1] = vec![card(2, Suit::Spades, Rank::Queen)];
    let mut free_slots = [None; FREE_CARDS];
    free_slots[0] = Some(card(3, Suit::Diamonds, Rank::Jack));
    let mut game = Nestor::from_parts(columns, free_slots, Vec::new());
    let before = game.piles();

    assert_eq!(game.apply(pair(col(0), free(0))), Err(MoveError::NotAPair));
    assert_eq!(game.apply(pair(col(0), col(1))), Err(MoveError::NotAPair));
    assert_eq!(game.apply(pair(col(0), col(0))), Err(MoveError::NotAPair));
    assert_eq!(game.apply(pair(free(0), free(0))), Err(MoveError::NotAPair));
    assert_eq!(
        game.apply(Move::Remove {
            first: col(0),
            second: None,
        }),
        Err(MoveError::NotAPair)
    );
    assert_eq!(
        game.apply(pair(col(0), col(2))),
        Err(MoveError::EmptySource(col(2)))
    );
    assert_eq!(
        game.apply(pair(col(0), free(1))),
        Err(MoveError::EmptySource(free(1)))
    );
    assert_eq!(
        game.apply(Move::Extract {
            from: col(0),
            index: 0,
            to: PileRef::Foundation(0),
        }),
        Err(MoveError::Unsupported)
    );
    assert_eq!(
        game.apply(Move::Transfer {
            from: col(0),
            to: col(1),
            count: 1,
        }),
        Err(MoveError::Unsupported)
    );
    assert_eq!(game.apply(Move::Stock), Err(MoveError::Unsupported));
    assert_eq!(game.apply(Move::Redeal), Err(MoveError::Unsupported));
    assert_eq!(
        game.apply(pair(PileRef::Stock, col(0))),
        Err(MoveError::NoSuchPile(PileRef::Stock))
    );
    assert_eq!(
        game.apply(pair(PileRef::Waste, col(0))),
        Err(MoveError::NoSuchPile(PileRef::Waste))
    );
    assert_eq!(
        game.apply(pair(col(8), col(0))),
        Err(MoveError::NoSuchPile(col(8)))
    );
    assert_eq!(
        game.apply(pair(free(4), col(0))),
        Err(MoveError::NoSuchPile(free(4)))
    );
    assert_eq!(
        game.apply(pair(PileRef::Foundation(0), col(0))),
        Err(MoveError::Unsupported)
    );
    assert_eq!(game.piles(), before);
}

#[test]
fn winning_closes_the_game_and_stuck_position_has_no_moves() {
    let mut columns = empty_columns();
    columns[0].push(card(0, Suit::Clubs, Rank::Ten));
    let mut free_slots = [None; FREE_CARDS];
    free_slots[0] = Some(card(1, Suit::Hearts, Rank::Ten));
    let foundation = (2..52).map(|i| card(i, Suit::Clubs, Rank::Two)).collect();
    let mut game = Nestor::from_parts(columns, free_slots, foundation);
    assert!(!game.is_won());
    assert_eq!(game.apply(pair(col(0), free(0))), Ok(()));
    assert!(game.is_won());
    assert!(game.legal_moves().is_empty());
    assert!(game.hint_candidates(HintKnowledge::DEFAULT).is_empty());
    assert_eq!(game.forced_finish(), None);
    assert_eq!(
        game.apply(pair(col(0), free(0))),
        Err(MoveError::Unsupported)
    );

    let mut stuck_cols = empty_columns();
    stuck_cols[0] = vec![
        card(0, Suit::Clubs, Rank::Ace),
        card(1, Suit::Diamonds, Rank::Two),
    ];
    stuck_cols[1] = vec![
        card(2, Suit::Hearts, Rank::Two),
        card(3, Suit::Spades, Rank::Ace),
    ];
    let stuck = Nestor::from_parts(stuck_cols, [None; FREE_CARDS], Vec::new());
    assert!(!stuck.is_won());
    assert!(stuck.legal_moves().is_empty());
    assert!(stuck.hint_candidates(HintKnowledge::DEFAULT).is_empty());
    assert_eq!(stuck.forced_finish(), None);
}

#[test]
fn forced_finish_runs_only_when_every_column_has_at_most_one_card() {
    let mut columns = empty_columns();
    columns[0].push(card(0, Suit::Clubs, Rank::Four));
    columns[1].push(card(1, Suit::Hearts, Rank::Four));
    let mut free_slots = [None; FREE_CARDS];
    free_slots[0] = Some(card(2, Suit::Diamonds, Rank::Eight));
    free_slots[1] = Some(card(3, Suit::Spades, Rank::Eight));
    let foundation = (4..52).map(|i| card(i, Suit::Clubs, Rank::Two)).collect();
    let mut ready = Nestor::from_parts(columns, free_slots, foundation);
    let finish = ready.forced_finish().expect("flat board finishes");
    assert_eq!(finish, vec![pair(col(0), col(1)), pair(free(0), free(1))]);
    for mv in finish {
        assert_eq!(ready.apply(mv), Ok(()));
    }
    assert!(ready.is_won());

    let mut buried = empty_columns();
    buried[0] = vec![
        card(0, Suit::Clubs, Rank::Four),
        card(1, Suit::Hearts, Rank::Eight),
    ];
    buried[1] = vec![
        card(2, Suit::Diamonds, Rank::Eight),
        card(3, Suit::Spades, Rank::Four),
    ];
    let not_ready = Nestor::from_parts(buried, [None; FREE_CARDS], Vec::new());
    assert_eq!(not_ready.forced_finish(), None);
}

#[test]
fn hints_prefer_taller_columns_and_keep_legal_order_on_ties() {
    let mut columns = empty_columns();
    columns[0] = vec![
        card(0, Suit::Clubs, Rank::Two),
        card(1, Suit::Clubs, Rank::Three),
        card(2, Suit::Clubs, Rank::Four),
        card(3, Suit::Clubs, Rank::Five),
    ];
    columns[1] = vec![
        card(4, Suit::Diamonds, Rank::Two),
        card(5, Suit::Diamonds, Rank::Five),
    ];
    columns[2] = vec![card(6, Suit::Hearts, Rank::Six)];
    let mut free_slots = [None; FREE_CARDS];
    free_slots[0] = Some(card(7, Suit::Spades, Rank::Five));
    free_slots[1] = Some(card(8, Suit::Clubs, Rank::Six));
    free_slots[2] = Some(card(9, Suit::Diamonds, Rank::Nine));
    free_slots[3] = Some(card(10, Suit::Spades, Rank::Nine));
    let game = Nestor::from_parts(columns, free_slots, Vec::new());

    assert_eq!(
        game.hint_candidates(HintKnowledge::DEFAULT),
        vec![
            pair(col(0), col(1)),
            pair(col(0), free(0)),
            pair(col(1), free(0)),
            pair(col(2), free(1)),
            pair(free(2), free(3)),
        ]
    );
}

#[test]
fn session_undo_redo_and_restore_round_trip() {
    let mut session = Session::new(Variant::Nestor, 42);
    let opening = session.game().piles();
    let first_move = session.legal_moves()[0];
    assert!(!move_code(Variant::Nestor, first_move).is_empty());
    assert_eq!(session.apply(first_move), Ok(()));
    let after_one = session.game().piles();
    assert_ne!(after_one, opening);

    assert!(session.undo().unwrap());
    assert_eq!(session.game().piles(), opening);
    assert!(session.redo().unwrap());
    assert_eq!(session.game().piles(), after_one);

    let restored = Session::restore(session.record()).expect("record restores");
    assert_eq!(restored.game().piles(), after_one);
    assert_eq!(restored.record(), session.record());
}

#[test]
fn nestor_is_offered_in_the_monte_carlo_family() {
    assert_eq!(Variant::Nestor.family(), GameFamily::MonteCarlo);
    assert!(Variant::ALL.contains(&Variant::Nestor));
    assert!(Catalog::STANDARD.variants().any(|v| v == Variant::Nestor));
    assert_eq!(Variant::from_slug("nestor"), Some(Variant::Nestor));
    assert!(Variant::Nestor.rules().solver().is_none());
    assert!(
        Nestor::deal(42, GameOptions::DEFAULT)
            .stock_status()
            .is_none()
    );
    assert!(
        Nestor::deal(42, GameOptions::DEFAULT)
            .redeal_status()
            .is_none()
    );
    assert!(!Nestor::deal(42, GameOptions::DEFAULT).is_covered(col(0)));
}

#[test]
fn reserve_row_limits_reserve_to_last_remaining_card_and_undo_restores_lock() {
    let mut columns = empty_columns();
    columns[0].push(card(0, Suit::Clubs, Rank::Nine));
    columns[1].push(card(1, Suit::Diamonds, Rank::Queen));
    columns[2].push(card(2, Suit::Hearts, Rank::Nine));
    columns[3].push(card(3, Suit::Spades, Rank::Jack));
    let reserve = [
        Some(card(4, Suit::Hearts, Rank::Nine)),
        Some(card(5, Suit::Clubs, Rank::Queen)),
        Some(card(6, Suit::Diamonds, Rank::Nine)),
        Some(card(7, Suit::Clubs, Rank::Jack)),
    ];
    let open = Nestor::from_parts(columns.clone(), reserve, Vec::new());
    let mut row = Nestor::from_parts(columns, reserve, Vec::new()).with_reserve_row(true);

    for index in 0..3 {
        assert!(!open.is_covered(free(index)));
        assert!(row.is_covered(free(index)));
    }
    assert!(!row.is_covered(free(3)));
    assert!(open.legal_moves().contains(&pair(col(0), free(0))));
    assert!(!row.legal_moves().contains(&pair(col(0), free(0))));
    assert_eq!(row.apply(pair(col(0), free(0))), Err(MoveError::Blocked));
    assert_eq!(row.apply(pair(col(1), free(1))), Err(MoveError::Blocked));
    assert_eq!(row.apply(pair(col(2), free(2))), Err(MoveError::Blocked));
    assert_eq!(row.apply(pair(free(3), free(0))), Err(MoveError::Blocked));

    assert_eq!(row.apply(pair(col(3), free(3))), Ok(()));
    assert!(!row.is_covered(free(2)));
    assert!(row.is_covered(free(0)));
    assert!(row.is_covered(free(1)));
    assert!(row.legal_moves().contains(&pair(col(2), free(2))));
    assert_eq!(row.apply(pair(col(2), free(2))), Ok(()));
    assert!(!row.is_covered(free(1)));
    assert!(row.is_covered(free(0)));
    assert_eq!(row.apply(pair(col(1), free(1))), Ok(()));
    assert!(!row.is_covered(free(0)));
    assert_eq!(row.apply(pair(col(0), free(0))), Ok(()));
    assert!(row.free.iter().all(Option::is_none));

    let row_opts = GameOptions {
        nestor_reserve_row: true,
        ..GameOptions::DEFAULT
    };
    let mut session = Session::with_options(Variant::Nestor, 42, row_opts);
    let mut plain = Session::new(Variant::Nestor, 42);
    let first_r4_move = session
        .legal_moves()
        .iter()
        .copied()
        .find(|mv| matches!(mv, Move::Remove { second: Some(s), .. } if *s == free(3)));
    assert!(!plain.game().is_covered(free(0)));
    assert!(session.game().is_covered(free(0)));
    assert!(!session.game().is_covered(free(3)));
    let move_on_open_r1 = plain
        .legal_moves()
        .iter()
        .copied()
        .find(|mv| matches!(mv, Move::Remove { second: Some(s), .. } if *s == free(0)));
    if let Some(mv) = move_on_open_r1 {
        assert_eq!(plain.apply(mv), Ok(()));
        assert_eq!(session.apply(mv), Err(MoveError::Blocked));
    }
    if let Some(mv) = first_r4_move {
        let opening = session.game().piles();
        assert_eq!(session.apply(mv), Ok(()));
        let after = session.game().piles();
        assert!(!session.game().is_covered(free(2)));
        assert_eq!(session.undo(), Ok(true));
        assert_eq!(session.game().piles(), opening);
        assert!(session.game().is_covered(free(2)));
        assert_eq!(session.redo(), Ok(true));
        assert_eq!(session.game().piles(), after);
        assert!(!session.game().is_covered(free(2)));
    }
}

#[test]
fn pinned_seed_decides_nestor_reserve_row_move_and_saves_option() {
    let row_opts = GameOptions {
        nestor_reserve_row: true,
        ..GameOptions::DEFAULT
    };
    let seed = 12345_u64;
    let mv = pair(col(1), free(0));
    let mut open = Session::new(Variant::Nestor, seed);
    let mut row = Session::with_options(Variant::Nestor, seed, row_opts);
    assert_eq!(open.apply(mv), Ok(()));
    assert_eq!(row.apply(mv), Err(MoveError::Blocked));

    let saved = serde_json::to_string(&row.record()).expect("record serializes");
    let restored: crate::session::SessionRecord =
        serde_json::from_str(&saved).expect("record parses");
    let mut restored = Session::restore(restored).expect("record restores");
    assert!(restored.options().nestor_reserve_row);
    assert_eq!(restored.apply(mv), Err(MoveError::Blocked));
    assert!(!restored.game().is_covered(free(3)));
    assert!(restored.game().is_covered(free(0)));

    let mut legacy = serde_json::to_value(row.record()).expect("record serializes");
    legacy
        .as_object_mut()
        .expect("record object")
        .remove("options");
    let legacy: crate::session::SessionRecord =
        serde_json::from_value(legacy).expect("legacy parses");
    let mut legacy = Session::restore(legacy).expect("legacy restores");
    assert!(!legacy.options().nestor_reserve_row);
    assert_eq!(legacy.apply(mv), Ok(()));
}
