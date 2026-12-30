use super::{BaseFoundations, Column, Fans, Grid, PairRule, RedealPool, Reserve, Talon};
use crate::card::{Card, CardId, Rank, Suit};
use crate::moves::MoveError;
use crate::pile::PileRef;

fn card(id: u16, suit: Suit, rank: Rank) -> Card {
    Card {
        id: CardId(id),
        suit,
        rank,
    }
}

#[test]
fn reserve_exposes_only_top_card_and_pops_lifo() {
    let bottom = card(0, Suit::Clubs, Rank::Three);
    let top = card(1, Suit::Hearts, Rank::Nine);
    let mut reserve = Reserve::new(vec![bottom, top]);

    assert_eq!(reserve.len(), 2);
    assert!(!reserve.is_empty());
    assert_eq!(reserve.cards(), &[bottom, top]);
    assert_eq!(reserve.top(), &[top]);

    let snap = reserve.snapshot(PileRef::Cell(0));
    assert_eq!(snap.pile, PileRef::Cell(0));
    assert_eq!(snap.cards.len(), 2);
    assert!(snap.cards.iter().all(|tc| tc.face_up));
    assert_eq!(snap.cards[1].card, top);

    assert_eq!(reserve.pop(), Some(top));
    assert_eq!(reserve.top(), &[bottom]);
    assert_eq!(reserve.pop(), Some(bottom));
    assert!(reserve.is_empty());
    assert!(reserve.top().is_empty());
    assert_eq!(reserve.pop(), None);
}

#[test]
fn base_foundations_wrap_king_to_ace_and_stop_after_thirteen_cards() {
    let start = card(0, Suit::Spades, Rank::Ten);
    let mut foundations: BaseFoundations<4> = BaseFoundations::with_first(start);

    assert_eq!(foundations.base(), Rank::Ten);
    assert_eq!(foundations.total_cards(), 1);
    assert!(foundations.accepts(1, card(1, Suit::Hearts, Rank::Ten)));
    assert!(!foundations.accepts(1, card(2, Suit::Hearts, Rank::Ace)));
    assert!(foundations.accepts(0, card(3, Suit::Spades, Rank::Jack)));
    assert!(!foundations.accepts(0, card(4, Suit::Clubs, Rank::Jack)));
    assert!(foundations.any_accepts(card(5, Suit::Diamonds, Rank::Ten)));

    let rest = [
        Rank::Jack,
        Rank::Queen,
        Rank::King,
        Rank::Ace,
        Rank::Two,
        Rank::Three,
        Rank::Four,
        Rank::Five,
        Rank::Six,
        Rank::Seven,
        Rank::Eight,
        Rank::Nine,
    ];
    for (idx, rank) in rest.into_iter().enumerate() {
        let next = card(u16::try_from(idx + 10).unwrap(), Suit::Spades, rank);
        assert!(foundations.accepts(0, next), "rank {rank:?} should fit");
        foundations.pile_mut(0).unwrap().push(next);
    }
    assert_eq!(foundations.total_cards(), 13);
    assert!(!foundations.accepts(0, card(99, Suit::Spades, Rank::Ten)));
    assert!(!foundations.accepts(4, card(100, Suit::Clubs, Rank::Ten)));
}

#[test]
fn talon_draw_three_and_unlimited_recycle_preserve_order() {
    let cards: Vec<Card> = [Rank::Ace, Rank::Two, Rank::Three, Rank::Four, Rank::Five]
        .into_iter()
        .enumerate()
        .map(|(i, rank)| card(u16::try_from(i).unwrap(), Suit::Clubs, rank))
        .collect();
    let mut talon = Talon::new(cards.clone(), 3, None);

    assert!(talon.can_draw_or_recycle());
    assert_eq!(talon.status().recycles, 0);
    assert_eq!(talon.status().recycles_left, None);

    assert_eq!(talon.draw_or_recycle(), Ok(()));
    assert_eq!(talon.stock(), &cards[..2]);
    assert_eq!(talon.waste(), &[cards[4], cards[3], cards[2]]);
    assert_eq!(talon.waste_top(), &[cards[2]]);

    assert_eq!(talon.draw_or_recycle(), Ok(()));
    assert!(talon.stock().is_empty());
    assert_eq!(
        talon.waste(),
        &[cards[4], cards[3], cards[2], cards[1], cards[0]]
    );

    assert_eq!(talon.draw_or_recycle(), Ok(()));
    assert_eq!(talon.stock(), &cards);
    assert!(talon.waste().is_empty());
    assert_eq!(talon.recycles(), 1);
    assert_eq!(talon.status().recycles_left, None);
}

#[test]
fn talon_respects_draw_one_pass_limits_and_empty_error() {
    let cards = vec![
        card(0, Suit::Hearts, Rank::Two),
        card(1, Suit::Spades, Rank::Three),
    ];
    let mut talon = Talon::new(cards.clone(), 1, Some(0));

    assert_eq!(talon.status().recycles_left, Some(0));
    assert_eq!(talon.draw_or_recycle(), Ok(()));
    assert_eq!(talon.waste_top(), &[cards[1]]);
    assert_eq!(talon.draw_or_recycle(), Ok(()));
    assert_eq!(talon.waste_top(), &[cards[0]]);
    assert!(!talon.can_draw_or_recycle());
    assert_eq!(talon.draw_or_recycle(), Err(MoveError::PassesExhausted));

    talon.waste_mut().clear();
    assert!(talon.is_empty());
    assert_eq!(talon.draw_or_recycle(), Err(MoveError::StockEmpty));
}

#[test]
fn fans_deal_chunked_take_card_and_gather_in_order() {
    let cards: Vec<Card> = [
        Rank::Ace,
        Rank::Two,
        Rank::Three,
        Rank::Four,
        Rank::Five,
        Rank::Six,
        Rank::Seven,
    ]
    .into_iter()
    .enumerate()
    .map(|(i, rank)| card(u16::try_from(i).unwrap(), Suit::Diamonds, rank))
    .collect();
    let mut fans: Fans<4> = Fans::deal_chunked(cards.clone(), 3);
    assert_eq!(fans.fan(0), Some(&cards[0..3]));
    assert_eq!(fans.fan(1), Some(&cards[3..6]));
    assert_eq!(fans.fan(2), Some(&cards[6..7]));
    assert_eq!(fans.fan(3), Some(&[][..]));
    assert_eq!(fans.total_cards(), 7);
    assert_eq!(fans.top(0), Some(&cards[2..3]));
    assert_eq!(fans.take_card(0, 1), Some(cards[1]));
    assert_eq!(fans.fan(0), Some(&[cards[0], cards[2]][..]));
    assert_eq!(fans.take_card(0, 9), None);
    let gathered = fans.gather();
    assert_eq!(
        gathered,
        vec![cards[0], cards[2], cards[3], cards[4], cards[5], cards[6]]
    );
    assert_eq!(fans.total_cards(), 0);
}

#[test]
fn redeal_pool_is_deterministic_per_seed_and_redeal_number() {
    let original: Vec<Card> = Rank::ALL
        .into_iter()
        .enumerate()
        .map(|(i, rank)| card(u16::try_from(i).unwrap(), Suit::Hearts, rank))
        .collect();
    let mut first = RedealPool::new(42, 2);
    let mut second = RedealPool::new(42, 2);
    let mut a = original.clone();
    let mut b = original.clone();

    assert_eq!(first.left(), 2);
    assert_eq!(first.shuffle_next(&mut a), Ok(()));
    assert_eq!(second.shuffle_next(&mut b), Ok(()));
    assert_eq!(a, b);
    assert_ne!(a, original);
    assert_eq!(first.done(), 1);
    assert_eq!(first.left(), 1);

    let mut c = original.clone();
    assert_eq!(first.shuffle_next(&mut c), Ok(()));
    assert_ne!(c, a);
    assert_eq!(first.left(), 0);
    assert_eq!(first.shuffle_next(&mut c), Err(MoveError::NoRedealsLeft));
}

#[test]
fn pair_rule_matches_same_rank_and_sum_to_thirteen() {
    let ace_c = card(0, Suit::Clubs, Rank::Ace);
    let ace_h = card(1, Suit::Hearts, Rank::Ace);
    let six_s = card(2, Suit::Spades, Rank::Six);
    let seven_d = card(3, Suit::Diamonds, Rank::Seven);
    let queen_c = card(4, Suit::Clubs, Rank::Queen);
    let king_s = card(5, Suit::Spades, Rank::King);

    assert!(PairRule::SameRank.matches(ace_c, ace_h));
    assert!(!PairRule::SameRank.matches(six_s, seven_d));
    assert!(!PairRule::SameRank.removes_alone(king_s));

    let thirteens = PairRule::SumTo(13);
    assert!(thirteens.matches(ace_c, queen_c));
    assert!(thirteens.matches(six_s, seven_d));
    assert!(!thirteens.matches(ace_c, ace_h));
    assert!(thirteens.removes_alone(king_s));
    assert!(!thirteens.removes_alone(queen_c));
}

#[test]
fn grid_adjacency_includes_corners_and_rejects_row_wrap() {
    assert!(Grid::<5, 5>::are_adjacent(0, 1));
    assert!(Grid::<5, 5>::are_adjacent(0, 5));
    assert!(Grid::<5, 5>::are_adjacent(0, 6));
    assert!(Grid::<5, 5>::are_adjacent(6, 0));
    assert!(Grid::<5, 5>::are_adjacent(12, 6));
    assert!(Grid::<5, 5>::are_adjacent(12, 8));
    assert!(Grid::<5, 5>::are_adjacent(12, 16));
    assert!(Grid::<5, 5>::are_adjacent(12, 18));

    assert!(!Grid::<5, 5>::are_adjacent(0, 0));
    assert!(!Grid::<5, 5>::are_adjacent(4, 5));
    assert!(!Grid::<5, 5>::are_adjacent(5, 4));
    assert!(!Grid::<5, 5>::are_adjacent(0, 2));
    assert!(!Grid::<5, 5>::are_adjacent(0, 10));
    assert!(!Grid::<5, 5>::are_adjacent(0, 25));
}

#[test]
fn grid_closes_gaps_in_reading_order_and_refills_from_stock() {
    let a = card(0, Suit::Clubs, Rank::Ace);
    let b = card(1, Suit::Diamonds, Rank::Two);
    let c = card(2, Suit::Hearts, Rank::Three);
    let d = card(3, Suit::Spades, Rank::Four);
    let e = card(4, Suit::Clubs, Rank::Five);
    let mut grid: Grid<2, 2> = Grid::deal([a, b, c, d]);

    assert!(!grid.is_empty());
    assert!(!grid.has_empty());
    assert!(!grid.has_internal_gap());
    assert!(!grid.can_close_or_fill(true));

    assert_eq!(grid.take(0), Some(a));
    assert_eq!(grid.take(2), Some(c));
    assert!(grid.has_empty());
    assert!(grid.has_internal_gap());
    assert!(grid.can_close_or_fill(false));

    let mut stock = vec![e];
    grid.close_gaps_and_fill(|| stock.pop());
    assert_eq!(grid.get(0), Some(b));
    assert_eq!(grid.get(1), Some(d));
    assert_eq!(grid.get(2), Some(e));
    assert_eq!(grid.get(3), None);
    assert!(!grid.has_internal_gap());
    assert!(grid.has_empty());
    assert!(!grid.can_close_or_fill(false));
    assert!(grid.can_close_or_fill(true));
}

#[test]
fn grid_adjacent_pairs_lists_each_pair_once_in_reading_order() {
    let a = card(0, Suit::Clubs, Rank::Ace);
    let b = card(1, Suit::Diamonds, Rank::Two);
    let c = card(2, Suit::Hearts, Rank::Three);
    let d = card(3, Suit::Spades, Rank::Four);
    let grid: Grid<2, 2> = Grid::from_slots([[Some(a), Some(b)], [Some(c), Some(d)]]);
    let pairs: Vec<(usize, usize)> = grid
        .adjacent_pairs()
        .into_iter()
        .map(|(first, _, second, _)| (first, second))
        .collect();
    assert_eq!(pairs, vec![(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)]);
}

#[test]
fn a_column_turns_its_top_hidden_card_only_when_no_face_up_card_is_left() {
    let bottom = card(0, Suit::Clubs, Rank::Three);
    let hidden = card(1, Suit::Hearts, Rank::Nine);
    let open = card(2, Suit::Spades, Rank::Eight);
    let mut column = Column {
        down: vec![bottom, hidden],
        up: vec![open],
    };

    column.turn_exposed();
    assert_eq!((column.down.len(), &column.up), (2, &vec![open]));

    column.up.clear();
    column.turn_exposed();
    assert_eq!((&column.down, &column.up), (&vec![bottom], &vec![hidden]));
    assert!(column.hides_card());

    column.up.clear();
    column.turn_exposed();
    assert!(!column.hides_card());

    column.up.clear();
    column.turn_exposed();
    assert!(column.up.is_empty());
}

#[test]
fn a_column_shows_its_hidden_cards_under_the_open_ones() {
    let hidden = card(0, Suit::Clubs, Rank::Three);
    let open = card(1, Suit::Hearts, Rank::Nine);
    let column = Column {
        down: vec![hidden],
        up: vec![open],
    };

    let snapshot = column.snapshot(4);
    assert_eq!(snapshot.pile, PileRef::Tableau(4));
    let shown: Vec<_> = snapshot.cards.iter().map(|c| (c.card, c.face_up)).collect();
    assert_eq!(shown, vec![(hidden, false), (open, true)]);
}

#[test]
fn draw_turns_cards_and_never_takes_the_waste_back() {
    let cards = [Rank::Ace, Rank::Two, Rank::Three].map(|rank| card(0, Suit::Clubs, rank));
    let mut talon = Talon::new(cards.to_vec(), 2, None);

    assert_eq!(talon.draw(), Ok(()));
    assert_eq!(talon.waste(), &[cards[2], cards[1]]);
    assert_eq!(talon.draw(), Ok(()));
    assert_eq!(talon.waste(), &[cards[2], cards[1], cards[0]]);

    assert_eq!(talon.draw(), Err(MoveError::StockEmpty));
    assert_eq!(talon.waste().len(), 3);
    assert_eq!(talon.recycles(), 0);
}

#[test]
fn an_empty_stock_is_named_by_draw_and_exhausted_passes_by_draw_or_recycle() {
    let mut talon = Talon::new(vec![card(0, Suit::Clubs, Rank::Ace)], 1, Some(0));
    assert_eq!(talon.draw(), Ok(()));

    assert!(!talon.can_draw_or_recycle());
    assert_eq!(talon.draw(), Err(MoveError::StockEmpty));
    assert_eq!(talon.draw_or_recycle(), Err(MoveError::PassesExhausted));
}
