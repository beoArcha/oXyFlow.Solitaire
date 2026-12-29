use super::*;
use crate::card::{Card, CardId, Rank, Suit};
use crate::game::{Game, GameOptions, MerciState, Variant, deal, deal_with};
use crate::games::parts::{BaseFoundations, Fans, RedealPool};
use crate::moves::{Move, MoveError};
use crate::pile::PileRef;
use crate::session::{Session, SessionRecord};
use std::collections::HashSet;

fn c(id: u16, suit: Suit, rank: Rank) -> Card {
    Card {
        id: CardId(id),
        suit,
        rank,
    }
}

fn empty_fans() -> [Vec<Card>; FANS] {
    std::array::from_fn(|_| Vec::new())
}

fn fan_cards(game: &dyn Game, index: u8) -> Vec<Card> {
    game.piles()
        .into_iter()
        .find(|p| p.pile == PileRef::Tableau(index))
        .map(|p| p.cards.into_iter().map(|tc| tc.card).collect())
        .unwrap_or_default()
}

fn foundation_cards(game: &dyn Game, index: u8) -> Vec<Card> {
    game.piles()
        .into_iter()
        .find(|p| p.pile == PileRef::Foundation(index))
        .map(|p| p.cards.into_iter().map(|tc| tc.card).collect())
        .unwrap_or_default()
}

fn assert_legal_matches_apply(game: &dyn Game) {
    let legal = game.legal_moves();
    let unique: HashSet<_> = legal.iter().copied().collect();
    assert_eq!(unique.len(), legal.len(), "duplicate legal move");
    for mv in &legal {
        let mut copy = game.fork();
        assert_eq!(copy.apply(*mv), Ok(()), "legal move rejected: {mv:?}");
    }
    for from in 0..FANS {
        let from_ref = PileRef::Tableau(u8::try_from(from).unwrap());
        for to in 0..FANS {
            let mv = Move::Transfer {
                from: from_ref,
                to: PileRef::Tableau(u8::try_from(to).unwrap()),
                count: 1,
            };
            let ok = game.fork().apply(mv).is_ok();
            assert_eq!(ok, legal.contains(&mv), "mismatch for {mv:?}");
        }
        for f in 0..FOUNDATIONS {
            let mv = Move::Transfer {
                from: from_ref,
                to: PileRef::Foundation(u8::try_from(f).unwrap()),
                count: 1,
            };
            let ok = game.fork().apply(mv).is_ok();
            assert_eq!(ok, legal.contains(&mv), "mismatch for {mv:?}");
        }
    }
}

#[test]
fn deal_creates_seventeen_fans_of_three_and_one_of_one_all_face_up() {
    let game = deal(Variant::BelleLucie, 42);
    let piles = game.piles();
    assert_eq!(piles.len(), FOUNDATIONS + FANS);

    let mut ids = HashSet::new();
    for (f, p) in piles.iter().enumerate().take(FOUNDATIONS) {
        assert_eq!(p.pile, PileRef::Foundation(u8::try_from(f).unwrap()));
        assert!(p.cards.is_empty());
    }
    for i in 0..FANS {
        let p = &piles[FOUNDATIONS + i];
        assert_eq!(p.pile, PileRef::Tableau(u8::try_from(i).unwrap()));
        let expected_len = if i + 1 == FANS { 1 } else { CARDS_PER_FAN };
        assert_eq!(p.cards.len(), expected_len, "fan {i}");
        for tc in &p.cards {
            assert!(tc.face_up, "fan {i} card must be face up");
            assert!(ids.insert(tc.card.id.0));
        }
    }
    assert_eq!(ids.len(), 52);
    assert!(game.stock_status().is_none());
    let status = game.redeal_status().expect("redeal status");
    assert_eq!(status.redeals_done, 0);
    assert_eq!(status.redeals_left, 2);
    assert_eq!(status.merci, None);
    assert_legal_matches_apply(game.as_ref());
}

#[test]
fn same_seed_gives_same_deal_and_same_redeals() {
    let mut a = deal(Variant::BelleLucie, 1234);
    let mut b = deal(Variant::BelleLucie, 1234);
    assert_eq!(a.piles(), b.piles());

    a.apply(Move::Redeal).unwrap();
    b.apply(Move::Redeal).unwrap();
    assert_eq!(a.piles(), b.piles());

    a.apply(Move::Redeal).unwrap();
    b.apply(Move::Redeal).unwrap();
    assert_eq!(a.piles(), b.piles());
    assert_eq!(a.redeal_status().unwrap().redeals_left, 0);
    assert_eq!(a.apply(Move::Redeal), Err(MoveError::NoRedealsLeft));
}

#[test]
fn redeal_gathers_remaining_cards_in_threes_with_short_last_fan() {
    let mut fans = empty_fans();
    fans[0] = vec![
        c(0, Suit::Clubs, Rank::Ace),
        c(1, Suit::Clubs, Rank::Two),
        c(2, Suit::Hearts, Rank::Four),
    ];
    fans[1] = vec![
        c(3, Suit::Diamonds, Rank::Five),
        c(4, Suit::Spades, Rank::Six),
    ];
    let mut game = BelleLucie::from_parts(
        BaseFoundations::new(Rank::Ace),
        Fans::from_piles(fans),
        RedealPool::new(77, MAX_REDEALS),
        false,
        false,
    );
    game.apply(Move::Redeal).unwrap();
    assert_eq!(fan_cards(&game, 0).len(), 3);
    assert_eq!(fan_cards(&game, 1).len(), 2);
    assert!(fan_cards(&game, 2).is_empty());
    assert_eq!(game.redeal_status().unwrap().redeals_done, 1);
    assert_eq!(game.redeal_status().unwrap().redeals_left, 1);
}

#[test]
fn moves_follow_same_suit_down_and_empty_fans_stay_empty() {
    let mut fans = empty_fans();
    let ace_c = c(0, Suit::Clubs, Rank::Ace);
    let two_c = c(1, Suit::Clubs, Rank::Two);
    let three_c = c(2, Suit::Clubs, Rank::Three);
    let two_h = c(3, Suit::Hearts, Rank::Two);
    fans[0] = vec![ace_c];
    fans[1] = vec![two_c];
    fans[2] = vec![three_c];
    fans[3] = vec![two_h];
    let mut game = BelleLucie::from_parts(
        BaseFoundations::new(Rank::Ace),
        Fans::from_piles(fans),
        RedealPool::new(5, MAX_REDEALS),
        false,
        false,
    );
    assert_legal_matches_apply(&game);

    assert_eq!(
        game.apply(Move::Transfer {
            from: PileRef::Tableau(3),
            to: PileRef::Tableau(2),
            count: 1,
        }),
        Err(MoveError::TargetRejects)
    );
    assert_eq!(
        game.apply(Move::Transfer {
            from: PileRef::Tableau(1),
            to: PileRef::Tableau(2),
            count: 2,
        }),
        Err(MoveError::CountOutOfRange { count: 2 })
    );
    game.apply(Move::Transfer {
        from: PileRef::Tableau(0),
        to: PileRef::Foundation(0),
        count: 1,
    })
    .unwrap();
    assert!(fan_cards(&game, 0).is_empty());
    assert_eq!(foundation_cards(&game, 0), vec![ace_c]);

    assert_eq!(
        game.apply(Move::Transfer {
            from: PileRef::Tableau(1),
            to: PileRef::Tableau(0),
            count: 1,
        }),
        Err(MoveError::TargetRejects)
    );
    assert_eq!(
        game.apply(Move::Transfer {
            from: PileRef::Foundation(0),
            to: PileRef::Tableau(2),
            count: 1,
        }),
        Err(MoveError::Unsupported)
    );
    game.apply(Move::Transfer {
        from: PileRef::Tableau(1),
        to: PileRef::Tableau(2),
        count: 1,
    })
    .unwrap();
    assert_eq!(fan_cards(&game, 2), vec![three_c, two_c]);
}

#[test]
fn merci_off_locked_available_and_used() {
    let mut fans = empty_fans();
    let ace_s = c(0, Suit::Spades, Rank::Ace);
    let nine_h = c(1, Suit::Hearts, Rank::Nine);
    let two_s = c(2, Suit::Spades, Rank::Two);
    let ten_c = c(3, Suit::Clubs, Rank::Ten);
    fans[0] = vec![ace_s, nine_h];
    fans[1] = vec![two_s, ten_c];

    let off = deal(Variant::BelleLucie, 1);
    assert_eq!(off.redeal_status().unwrap().merci, None);
    let mut off_custom = BelleLucie::from_parts(
        BaseFoundations::new(Rank::Ace),
        Fans::from_piles(fans.clone()),
        RedealPool::new(1, 0),
        false,
        false,
    );
    assert_eq!(
        off_custom.apply(Move::Extract {
            from: PileRef::Tableau(0),
            index: 0,
            to: PileRef::Foundation(0),
        }),
        Err(MoveError::Unsupported)
    );

    let mut locked = BelleLucie::from_parts(
        BaseFoundations::new(Rank::Ace),
        Fans::from_piles(fans.clone()),
        RedealPool::new(1, MAX_REDEALS),
        true,
        false,
    );
    assert_eq!(
        locked.redeal_status().unwrap().merci,
        Some(MerciState::Locked)
    );
    assert_eq!(
        locked.apply(Move::Extract {
            from: PileRef::Tableau(0),
            index: 0,
            to: PileRef::Foundation(0),
        }),
        Err(MoveError::MerciUnavailable)
    );

    let mut available = BelleLucie::from_parts(
        BaseFoundations::new(Rank::Ace),
        Fans::from_piles(fans),
        RedealPool::new(1, 0),
        true,
        false,
    );
    assert_eq!(
        available.redeal_status().unwrap().merci,
        Some(MerciState::Available)
    );
    assert_legal_matches_apply(&available);
    assert_eq!(
        available.apply(Move::Extract {
            from: PileRef::Tableau(0),
            index: 1,
            to: PileRef::Foundation(0),
        }),
        Err(MoveError::InvalidSequence)
    );
    assert_eq!(
        available.apply(Move::Extract {
            from: PileRef::Tableau(0),
            index: 5,
            to: PileRef::Foundation(0),
        }),
        Err(MoveError::CountOutOfRange { count: 5 })
    );
    let extract = Move::Extract {
        from: PileRef::Tableau(0),
        index: 0,
        to: PileRef::Foundation(0),
    };
    assert!(available.legal_moves().contains(&extract));
    available.apply(extract).unwrap();
    assert_eq!(foundation_cards(&available, 0), vec![ace_s]);
    assert_eq!(fan_cards(&available, 0), vec![nine_h]);
    assert_eq!(
        available.redeal_status().unwrap().merci,
        Some(MerciState::Used)
    );
    assert_eq!(
        available.apply(Move::Extract {
            from: PileRef::Tableau(1),
            index: 0,
            to: PileRef::Foundation(0),
        }),
        Err(MoveError::MerciUnavailable)
    );
}

#[test]
fn undo_over_redeal_restores_exact_cards_and_replays_identically() {
    let options = GameOptions {
        belle_lucie_merci: true,
        ..GameOptions::DEFAULT
    };
    let mut session = Session::with_options(Variant::BelleLucie, 999, options);
    let before = session.game().piles();
    session.apply(Move::Redeal).unwrap();
    let after_first = session.game().piles();
    assert_ne!(before, after_first);
    assert_eq!(session.game().redeal_status().unwrap().redeals_left, 1);

    assert!(session.undo().unwrap());
    assert_eq!(session.game().piles(), before);
    assert_eq!(session.game().redeal_status().unwrap().redeals_left, 2);

    assert!(session.redo().unwrap());
    assert_eq!(session.game().piles(), after_first);

    let record: SessionRecord = session.record();
    let json = serde_json::to_string(&record).unwrap();
    let restored: SessionRecord = serde_json::from_str(&json).unwrap();
    let replayed = Session::restore(restored).unwrap();
    assert_eq!(replayed.variant(), Variant::BelleLucie);
    assert!(replayed.options().belle_lucie_merci);
    assert_eq!(replayed.game().piles(), after_first);
}

#[test]
fn forced_finish_wins_when_all_fans_are_ordered_to_foundations() {
    let mut foundations = BaseFoundations::new(Rank::Ace);
    for (i, suit) in Suit::ALL.into_iter().enumerate() {
        for rank in &Rank::ALL[..12] {
            foundations.pile_mut(i).unwrap().push(c(
                u16::try_from(i * 13 + usize::from(rank.index())).unwrap(),
                suit,
                *rank,
            ));
        }
    }
    let mut fans = empty_fans();
    fans[0] = vec![c(100, Suit::Clubs, Rank::King)];
    fans[1] = vec![c(101, Suit::Diamonds, Rank::King)];
    fans[2] = vec![c(102, Suit::Hearts, Rank::King)];
    fans[3] = vec![c(103, Suit::Spades, Rank::King)];

    let mut game = BelleLucie::from_parts(
        foundations,
        Fans::from_piles(fans),
        RedealPool::new(1, MAX_REDEALS),
        false,
        false,
    );
    let finish = game.forced_finish().expect("should finish");
    assert_eq!(finish.len(), 4);
    for mv in finish {
        game.apply(mv).unwrap();
    }
    assert!(game.is_won());
    assert!(game.legal_moves().is_empty());
    assert!(game.hint(crate::game::HintKnowledge::Full).is_none());
    assert_eq!(game.apply(Move::Redeal), Err(MoveError::Unsupported));
}

#[test]
fn merci_option_is_persisted_with_default_false() {
    let options = GameOptions {
        belle_lucie_merci: true,
        ..GameOptions::DEFAULT
    };
    let json = serde_json::to_string(&options).unwrap();
    let decoded: GameOptions = serde_json::from_str(&json).unwrap();
    assert!(decoded.belle_lucie_merci);

    let legacy: GameOptions = serde_json::from_str("{}").unwrap();
    assert!(!legacy.belle_lucie_merci);
    assert!(
        !deal_with(Variant::BelleLucie, 7, legacy)
            .redeal_status()
            .unwrap()
            .merci
            .is_some()
    );
    assert_eq!(
        deal_with(Variant::BelleLucie, 7, options)
            .redeal_status()
            .unwrap()
            .merci,
        Some(MerciState::Locked)
    );
}
