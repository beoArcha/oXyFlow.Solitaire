//! Unit tests for every Monte Carlo rule: deal shape, 8-directional adjacency, row-wrap refusal,
//! rank mismatch, self-pair refusal, gap closing with and without stock, one-pass stock status,
//! undo/redo over gap closing, win closure, hints and forced finish.

use super::{COLS, GRID_SIZE, MonteCarlo, ROWS};
use crate::card::{Card, CardId, Rank, Suit};
use crate::game::{
    Game, GameOptions, HintKnowledge, MonteCarloRules, SINGLE_DECK_SIZE, StockStatus, Variant,
};
use crate::games::parts::{Grid, PairRule};
use crate::moves::{Move, MoveError};
use crate::pile::PileRef;
use crate::session::Session;

const VARIANT: Variant = Variant::MonteCarlo(MonteCarloRules::Classic);
const THIRTEENS: Variant = Variant::MonteCarlo(MonteCarloRules::Thirteens);

fn card(id: u16, suit: Suit, rank: Rank) -> Card {
    Card {
        id: CardId(id),
        suit,
        rank,
    }
}

fn slot(index: u8) -> PileRef {
    PileRef::Tableau(index)
}

fn pair(first: u8, second: u8) -> Move {
    Move::Remove {
        first: slot(first),
        second: Some(slot(second)),
    }
}

fn sparse_game(placed: &[(usize, Card)], stock: Vec<Card>, removed: usize) -> MonteCarlo {
    let mut matrix = [[None; COLS]; ROWS];
    for &(index, card) in placed {
        matrix[index / COLS][index % COLS] = Some(card);
    }
    let foundation = (0..removed)
        .map(|i| card(u16::try_from(100 + i).unwrap(), Suit::Clubs, Rank::Two))
        .collect();
    MonteCarlo::from_parts(
        Grid::from_slots(matrix),
        stock,
        foundation,
        PairRule::SameRank,
    )
}

fn thirteens_game(placed: &[(usize, Card)], stock: Vec<Card>, removed: usize) -> MonteCarlo {
    let mut matrix = [[None; COLS]; ROWS];
    for &(index, card) in placed {
        matrix[index / COLS][index % COLS] = Some(card);
    }
    let foundation = (0..removed)
        .map(|i| card(u16::try_from(100 + i).unwrap(), Suit::Clubs, Rank::Two))
        .collect();
    MonteCarlo::from_parts(
        Grid::from_slots(matrix),
        stock,
        foundation,
        PairRule::SumTo(13),
    )
}

fn lone(index: u8) -> Move {
    Move::Remove {
        first: slot(index),
        second: None,
    }
}

#[test]
fn deal_places_twenty_five_face_up_cards_in_grid_and_twenty_seven_face_down_in_stock() {
    let game = MonteCarlo::deal(MonteCarloRules::Classic, 42, GameOptions::DEFAULT);
    let piles = game.piles();

    assert_eq!(piles.len(), GRID_SIZE + 2);
    assert_eq!(piles[0].pile, PileRef::Stock);
    assert_eq!(piles[0].cards.len(), 27);
    assert!(piles[0].cards.iter().all(|tc| !tc.face_up));

    assert_eq!(piles[1].pile, PileRef::Foundation(0));
    assert!(piles[1].cards.is_empty());

    for index in 0..GRID_SIZE {
        let pile = &piles[index + 2];
        assert_eq!(pile.pile, slot(u8::try_from(index).unwrap()));
        assert_eq!(pile.cards.len(), 1);
        assert!(pile.cards[0].face_up);
    }

    assert_eq!(
        game.stock_status(),
        Some(StockStatus {
            recycles: 0,
            recycles_left: Some(0),
            deals_left: None,
        })
    );
    assert!(!game.is_won());
    assert!(game.redeal_status().is_none());
}

#[test]
fn same_rank_pairs_remove_horizontally_vertically_and_diagonally_in_either_order() {
    let cases = [
        (0, 1),
        (0, 5),
        (0, 6),
        (6, 0),
        (12, 6),
        (12, 8),
        (12, 16),
        (12, 18),
    ];
    for (first, second) in cases {
        let a = card(0, Suit::Clubs, Rank::Seven);
        let b = card(1, Suit::Hearts, Rank::Seven);
        let mut game = sparse_game(&[(first, a), (second, b)], Vec::new(), 0);
        let mv = pair(u8::try_from(first).unwrap(), u8::try_from(second).unwrap());
        assert_eq!(game.apply(mv), Ok(()), "pair ({first}, {second})");
        assert!(game.grid.is_empty());
        assert_eq!(game.foundation, vec![a, b]);
    }
}

#[test]
fn non_adjacent_and_row_wrap_pairs_are_refused_without_changing_state() {
    let a = card(0, Suit::Clubs, Rank::Nine);
    let b = card(1, Suit::Diamonds, Rank::Nine);
    let c = card(2, Suit::Spades, Rank::Nine);
    let mut game = sparse_game(&[(4, a), (5, b), (14, c)], Vec::new(), 0);
    let before = game.piles();

    assert_eq!(game.apply(pair(4, 5)), Err(MoveError::TargetRejects));
    assert_eq!(game.apply(pair(5, 4)), Err(MoveError::TargetRejects));
    assert_eq!(game.apply(pair(4, 14)), Err(MoveError::TargetRejects));
    assert_eq!(game.piles(), before);
}

#[test]
fn wrong_rank_self_pair_lone_card_and_bad_piles_are_refused() {
    let a = card(0, Suit::Clubs, Rank::King);
    let b = card(1, Suit::Hearts, Rank::Queen);
    let stock = vec![card(2, Suit::Spades, Rank::King)];
    let mut game = sparse_game(&[(0, a), (1, b)], stock, 0);
    let before = game.piles();

    assert_eq!(game.apply(pair(0, 1)), Err(MoveError::NotAPair));
    assert_eq!(game.apply(pair(0, 0)), Err(MoveError::NotAPair));
    assert_eq!(
        game.apply(Move::Remove {
            first: slot(0),
            second: None,
        }),
        Err(MoveError::NotAPair)
    );
    assert_eq!(game.apply(pair(0, 2)), Err(MoveError::EmptySource(slot(2))));
    assert_eq!(
        game.apply(Move::Remove {
            first: PileRef::Stock,
            second: Some(slot(0)),
        }),
        Err(MoveError::Unsupported)
    );
    assert_eq!(
        game.apply(Move::Remove {
            first: slot(0),
            second: Some(PileRef::Foundation(0)),
        }),
        Err(MoveError::Unsupported)
    );
    assert_eq!(
        game.apply(Move::Remove {
            first: PileRef::Waste,
            second: Some(slot(0)),
        }),
        Err(MoveError::NoSuchPile(PileRef::Waste))
    );
    assert_eq!(
        game.apply(Move::Remove {
            first: slot(25),
            second: Some(slot(0)),
        }),
        Err(MoveError::NoSuchPile(slot(25)))
    );
    assert_eq!(
        game.apply(Move::Transfer {
            from: slot(0),
            to: slot(1),
            count: 1,
        }),
        Err(MoveError::Unsupported)
    );
    assert_eq!(game.apply(Move::Redeal), Err(MoveError::Unsupported));
    assert_eq!(game.piles(), before);
}

#[test]
fn closing_gaps_is_refused_on_full_grid_and_refills_in_reading_order_from_stock() {
    let mut game = MonteCarlo::deal(MonteCarloRules::Classic, 42, GameOptions::DEFAULT);
    assert_eq!(game.apply(Move::Stock), Err(MoveError::TargetRejects));
    assert!(!game.legal_moves().contains(&Move::Stock));

    let pair_move = game
        .legal_moves()
        .into_iter()
        .find(|mv| matches!(mv, Move::Remove { .. }))
        .expect("seed 42 has an opening pair");
    let Move::Remove {
        first: PileRef::Tableau(first),
        second: Some(PileRef::Tableau(second)),
    } = pair_move
    else {
        panic!("expected a pair move");
    };
    let top_two = [game.stock[26], game.stock[25]];
    let remaining: Vec<Card> = (0..GRID_SIZE)
        .filter(|&i| i != usize::from(first) && i != usize::from(second))
        .filter_map(|i| game.grid.get(i))
        .collect();

    assert_eq!(game.apply(pair_move), Ok(()));
    assert!(game.legal_moves().contains(&Move::Stock));
    assert_eq!(game.apply(Move::Stock), Ok(()));
    assert_eq!(game.stock.len(), 25);
    for (i, &expected) in remaining.iter().enumerate() {
        assert_eq!(game.grid.get(i), Some(expected), "slot {i}");
    }
    assert_eq!(game.grid.get(23), Some(top_two[0]));
    assert_eq!(game.grid.get(24), Some(top_two[1]));
    assert!(!game.legal_moves().contains(&Move::Stock));
}

#[test]
fn closing_gaps_works_with_empty_stock_until_cards_are_packed() {
    let a = card(0, Suit::Clubs, Rank::Ace);
    let b = card(1, Suit::Hearts, Rank::Ace);
    let mut game = sparse_game(&[(0, a), (4, b)], Vec::new(), 50);

    assert_eq!(game.legal_moves(), vec![Move::Stock]);
    assert_eq!(game.apply(Move::Stock), Ok(()));
    assert_eq!(game.grid.get(0), Some(a));
    assert_eq!(game.grid.get(1), Some(b));
    assert_eq!(game.grid.get(4), None);

    assert_eq!(game.apply(Move::Stock), Err(MoveError::StockEmpty));
    assert_eq!(game.legal_moves(), vec![pair(0, 1)]);
}

#[test]
fn removing_the_last_pair_wins_and_closes_the_game() {
    let a = card(0, Suit::Clubs, Rank::Ten);
    let b = card(1, Suit::Spades, Rank::Ten);
    let mut game = sparse_game(
        &[(0, a), (1, b)],
        Vec::new(),
        usize::from(SINGLE_DECK_SIZE) - 2,
    );

    assert!(!game.is_won());
    assert_eq!(game.apply(pair(0, 1)), Ok(()));
    assert!(game.is_won());
    assert!(game.legal_moves().is_empty());
    assert!(game.hint_candidates(HintKnowledge::DEFAULT).is_empty());
    assert_eq!(game.forced_finish(), None);
    assert_eq!(game.apply(Move::Stock), Err(MoveError::Unsupported));
}

#[test]
fn forced_finish_only_fires_when_stock_is_empty_and_clears_through_gap_closing() {
    let a = card(0, Suit::Clubs, Rank::Four);
    let b = card(1, Suit::Hearts, Rank::Four);
    let c = card(2, Suit::Diamonds, Rank::Eight);
    let d = card(3, Suit::Spades, Rank::Eight);

    let with_stock = sparse_game(&[(0, a), (1, b)], vec![c, d], 48);
    assert_eq!(with_stock.forced_finish(), None);

    let mut clearable = sparse_game(&[(0, a), (1, c), (2, d), (3, b)], Vec::new(), 48);
    let finish = clearable
        .forced_finish()
        .expect("empty stock with guaranteed win finishes");
    assert_eq!(finish, vec![pair(1, 2), Move::Stock, pair(0, 1)]);
    for mv in finish {
        assert_eq!(clearable.apply(mv), Ok(()));
    }
    assert!(clearable.is_won());
}

#[test]
fn hints_prefer_pairs_before_closing_gaps() {
    let a = card(0, Suit::Clubs, Rank::Five);
    let b = card(1, Suit::Hearts, Rank::Five);
    let c = card(2, Suit::Spades, Rank::King);
    let game = sparse_game(
        &[
            (0, a),
            (2, b),
            (3, c),
            (7, card(3, Suit::Diamonds, Rank::Five)),
        ],
        Vec::new(),
        48,
    );

    let hints = game.hint_candidates(HintKnowledge::DEFAULT);
    assert_eq!(hints, vec![pair(2, 7), Move::Stock]);
    assert_eq!(game.hint(HintKnowledge::DEFAULT), Some(pair(2, 7)));
}

/// Removes the first pair of a deal and closes the gaps, then goes back, forward again and through
/// a saved record.
fn assert_undo_and_redo_over_closing_gaps(variant: Variant) {
    let mut session = Session::new(variant, 42);
    let opening = session.game().piles();
    let first_pair = session
        .legal_moves()
        .iter()
        .copied()
        .find(|mv| {
            matches!(
                mv,
                Move::Remove {
                    second: Some(_),
                    ..
                }
            )
        })
        .expect("seed 42 has an opening pair");
    assert_eq!(session.apply(first_pair), Ok(()));
    let with_gap = session.game().piles();

    assert_eq!(session.apply(Move::Stock), Ok(()));
    let consolidated = session.game().piles();
    assert_ne!(consolidated, with_gap);

    assert!(session.undo().unwrap());
    assert_eq!(session.game().piles(), with_gap);
    assert!(session.undo().unwrap());
    assert_eq!(session.game().piles(), opening);

    assert!(session.redo().unwrap());
    assert_eq!(session.game().piles(), with_gap);
    assert!(session.redo().unwrap());
    assert_eq!(session.game().piles(), consolidated);

    let restored = Session::restore(session.record()).expect("record restores");
    assert_eq!(restored.variant(), variant);
    assert_eq!(restored.game().piles(), consolidated);
}

#[test]
fn session_undo_and_redo_over_closing_gaps_restore_exact_grid_and_stock() {
    assert_undo_and_redo_over_closing_gaps(VARIANT);
}

#[test]
fn thirteens_deal_places_twenty_five_face_up_cards_and_twenty_seven_in_the_stock() {
    let game = MonteCarlo::deal(MonteCarloRules::Thirteens, 42, GameOptions::DEFAULT);
    let piles = game.piles();
    assert_eq!(piles.len(), GRID_SIZE + 2);
    assert_eq!(piles[0].cards.len(), 27);
    assert!(piles[0].cards.iter().all(|tc| !tc.face_up));
    for index in 0..GRID_SIZE {
        assert_eq!(piles[index + 2].cards.len(), 1);
        assert!(piles[index + 2].cards[0].face_up);
    }
}

#[test]
fn thirteens_touching_pairs_that_add_up_to_thirteen_leave_together() {
    let cases = [
        (Rank::Ace, Rank::Queen),
        (Rank::Two, Rank::Jack),
        (Rank::Three, Rank::Ten),
        (Rank::Four, Rank::Nine),
        (Rank::Five, Rank::Eight),
        (Rank::Six, Rank::Seven),
    ];
    for (low, high) in cases {
        let a = card(0, Suit::Clubs, low);
        let b = card(1, Suit::Hearts, high);
        let mut game = thirteens_game(&[(0, a), (6, b)], Vec::new(), 0);
        assert_eq!(game.apply(pair(0, 6)), Ok(()), "{low:?} + {high:?}");
        assert!(game.grid.is_empty());
        assert_eq!(game.foundation, vec![a, b]);
    }
}

#[test]
fn thirteens_king_leaves_alone_with_one_move() {
    let king = card(0, Suit::Spades, Rank::King);
    let mut game = thirteens_game(&[(12, king)], Vec::new(), 51);
    assert!(game.legal_moves().contains(&lone(12)));
    assert_eq!(game.apply(lone(12)), Ok(()));
    assert!(game.grid.is_empty());
    assert!(game.is_won());
}

#[test]
fn thirteens_refuses_other_sums_same_rank_two_kings_and_distant_cards() {
    let queen = card(0, Suit::Clubs, Rank::Queen);
    let five_a = card(1, Suit::Hearts, Rank::Five);
    let five_b = card(2, Suit::Diamonds, Rank::Five);
    let king_a = card(3, Suit::Spades, Rank::King);
    let king_b = card(4, Suit::Hearts, Rank::King);
    let ace = card(5, Suit::Clubs, Rank::Ace);
    let deuce = card(6, Suit::Hearts, Rank::Two);
    let mut game = thirteens_game(
        &[
            (0, queen),
            (1, five_a),
            (6, five_b),
            (12, king_a),
            (18, king_b),
            (4, ace),
            (24, deuce),
        ],
        Vec::new(),
        0,
    );
    let before = game.piles();

    assert_eq!(game.apply(pair(0, 1)), Err(MoveError::NotAPair));
    assert_eq!(game.apply(pair(1, 6)), Err(MoveError::NotAPair));
    assert_eq!(game.apply(pair(12, 18)), Err(MoveError::NotAPair));
    assert_eq!(game.apply(pair(12, 12)), Err(MoveError::NotAPair));
    assert_eq!(game.apply(pair(4, 24)), Err(MoveError::TargetRejects));
    assert_eq!(game.apply(lone(0)), Err(MoveError::NotAPair));
    assert_eq!(game.piles(), before);
    assert!(!game.legal_moves().contains(&pair(1, 6)));
    assert!(!game.legal_moves().contains(&lone(0)));
}

#[test]
fn thirteens_session_undo_and_redo_over_closing_gaps_and_record_restore() {
    assert_undo_and_redo_over_closing_gaps(THIRTEENS);
}

#[test]
fn auto_close_changes_board_after_pair_on_pinned_deal_for_both_variants() {
    let auto_close = GameOptions {
        monte_carlo_auto_close: true,
        ..GameOptions::DEFAULT
    };
    for variant in [VARIANT, THIRTEENS] {
        let mut manual = Session::new(variant, 42);
        let mut automatic = Session::with_options(variant, 42, auto_close);
        let opening = manual.game().piles();
        assert_eq!(automatic.game().piles(), opening);

        let first_pair = manual
            .legal_moves()
            .iter()
            .copied()
            .find(|mv| {
                matches!(
                    mv,
                    Move::Remove {
                        second: Some(_),
                        ..
                    }
                )
            })
            .expect("seed 42 has an opening pair");
        assert_eq!(manual.apply(first_pair), Ok(()));
        assert_eq!(automatic.apply(first_pair), Ok(()));

        let manual_piles = manual.game().piles();
        let auto_piles = automatic.game().piles();
        assert_ne!(auto_piles, manual_piles, "{variant:?}");
        assert_eq!(manual_piles[0].cards.len(), 27, "{variant:?}");
        assert_eq!(auto_piles[0].cards.len(), 25, "{variant:?}");
        assert!(manual.legal_moves().contains(&Move::Stock), "{variant:?}");
        assert!(
            !automatic.legal_moves().contains(&Move::Stock),
            "{variant:?}"
        );
        assert_eq!(automatic.apply(Move::Stock), Err(MoveError::TargetRejects));

        assert_eq!(manual.apply(Move::Stock), Ok(()));
        assert_eq!(auto_piles, manual.game().piles(), "{variant:?}");

        assert_eq!(automatic.undo(), Ok(true));
        assert_eq!(automatic.game().piles(), opening, "{variant:?}");
        assert_eq!(automatic.redo(), Ok(true));
        assert_eq!(automatic.game().piles(), auto_piles, "{variant:?}");

        let saved = serde_json::to_string(&automatic.record()).expect("record serializes");
        let restored: crate::session::SessionRecord =
            serde_json::from_str(&saved).expect("record parses");
        let restored = Session::restore(restored).expect("record restores");
        assert!(restored.options().monte_carlo_auto_close);
        assert_eq!(restored.game().piles(), auto_piles, "{variant:?}");
    }
}

#[test]
fn auto_close_forced_finish_clears_without_stock_move() {
    let a = card(0, Suit::Clubs, Rank::Four);
    let b = card(1, Suit::Hearts, Rank::Four);
    let c = card(2, Suit::Diamonds, Rank::Eight);
    let d = card(3, Suit::Spades, Rank::Eight);
    let mut game =
        sparse_game(&[(0, a), (1, c), (2, d), (3, b)], Vec::new(), 48).with_auto_close(true);
    let finish = game.forced_finish().expect("auto-close finishes");
    assert_eq!(finish, vec![pair(1, 2), pair(0, 1)]);
    for mv in finish {
        assert_eq!(game.apply(mv), Ok(()));
    }
    assert!(game.is_won());
}

#[test]
fn legacy_monte_carlo_save_loads_with_auto_close_off() {
    let session = Session::new(VARIANT, 42);
    let mut value = serde_json::to_value(session.record()).expect("record serializes");
    value
        .as_object_mut()
        .expect("record object")
        .remove("options");
    let record: crate::session::SessionRecord =
        serde_json::from_value(value).expect("legacy record parses");
    let restored = Session::restore(record).expect("legacy record restores");
    assert!(!restored.options().monte_carlo_auto_close);
    assert!(!restored.options().nestor_reserve_row);
}
