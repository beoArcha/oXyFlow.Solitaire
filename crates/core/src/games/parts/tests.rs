use super::{BaseFoundations, Fans, RedealPool, Reserve, Talon};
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
