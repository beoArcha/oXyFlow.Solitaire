//! A position answers `legal_moves` and `hint` once, and every change of the position asks again.

use super::*;
use crate::card::{Card, CardId, Rank, Suit};
use crate::game::StockStatus;
use crate::pile::{PileRef, PileSnapshot, TableCard};
use std::cell::Cell;

const LIMIT: u16 = 3;

thread_local! {
    /// How often the fake game was asked for its legal moves and for its hint candidates.
    static ASKS: Cell<(u16, u16)> = const { Cell::new((0, 0)) };
}

fn asks() -> (u16, u16) {
    ASKS.with(Cell::get)
}

fn reset_asks() {
    ASKS.with(|asks| asks.set((0, 0)));
}

fn offer(count: u16) -> Move {
    Move::Transfer {
        from: PileRef::Waste,
        to: PileRef::Tableau(u8::try_from(count).unwrap_or(0)),
        count: 1,
    }
}

#[derive(Clone)]
struct Counted {
    count: u16,
}

impl Counted {
    fn offers(&self) -> Option<Move> {
        (self.count < LIMIT).then(|| offer(self.count))
    }
}

impl Game for Counted {
    fn apply(&mut self, mv: Move) -> Result<(), MoveError> {
        if self.offers() != Some(mv) {
            return Err(MoveError::Unsupported);
        }
        self.count += 1;
        Ok(())
    }

    fn legal_moves(&self) -> Vec<Move> {
        ASKS.with(|asks| asks.set((asks.get().0 + 1, asks.get().1)));
        self.offers().into_iter().collect()
    }

    fn hint_candidates(&self, _: HintKnowledge) -> Vec<Move> {
        ASKS.with(|asks| asks.set((asks.get().0, asks.get().1 + 1)));
        self.offers().into_iter().collect()
    }

    fn fork(&self) -> Box<dyn Game> {
        Box::new(self.clone())
    }

    fn is_won(&self) -> bool {
        false
    }

    fn piles(&self) -> Vec<PileSnapshot> {
        let mut cards: Vec<TableCard> = (0..self.count)
            .map(|id| TableCard {
                card: Card {
                    id: CardId(id),
                    suit: Suit::Diamonds,
                    rank: Rank::Three,
                },
                face_up: true,
            })
            .collect();
        cards.push(TableCard {
            card: Card {
                id: CardId(u16::MAX),
                suit: Suit::Clubs,
                rank: Rank::Ace,
            },
            face_up: false,
        });
        vec![PileSnapshot {
            pile: PileRef::Waste,
            cards,
        }]
    }

    fn stock_status(&self) -> Option<StockStatus> {
        None
    }

    fn forced_finish(&self) -> Option<Vec<Move>> {
        None
    }
}

fn counted_deal(_: Variant, _: u64, _: GameOptions) -> Box<dyn Game> {
    Box::new(Counted { count: 0 })
}

fn counted() -> Session {
    Session::with_dealer(
        Variant::Klondike(crate::game::DrawCount::One),
        0,
        GameOptions::DEFAULT,
        counted_deal,
    )
}

#[test]
fn one_position_asks_the_game_once() {
    let session = counted();
    reset_asks();
    for _ in 0..4 {
        assert_eq!(session.hint(), Some(offer(0)));
        assert_eq!(session.legal_moves(), [offer(0)].as_slice());
    }
    assert_eq!(asks(), (1, 1));
}

#[test]
fn every_change_asks_again_and_answers_for_the_new_position() {
    let mut session = counted();
    assert_eq!(session.hint(), Some(offer(0)));
    assert_eq!(asks(), (0, 1));

    assert_eq!(session.apply(offer(0)), Ok(()));
    assert_eq!(session.hint(), Some(offer(1)));
    assert_eq!(asks(), (0, 2));

    assert!(session.undo().unwrap());
    assert_eq!(session.hint(), Some(offer(0)));
    assert_eq!(asks(), (0, 3));

    assert!(session.redo().unwrap());
    assert_eq!(session.hint(), Some(offer(1)));
    assert_eq!(asks(), (0, 4));

    session.restart();
    assert_eq!(session.hint(), Some(offer(0)));
    assert_eq!(asks(), (0, 5));
}

#[test]
fn a_new_position_lists_its_moves_once_more() {
    let mut session = counted();
    assert_eq!(session.legal_moves(), [offer(0)].as_slice());
    assert_eq!(asks(), (1, 0));

    assert_eq!(session.apply(offer(0)), Ok(()));
    assert_eq!(session.legal_moves(), [offer(1)].as_slice());
    assert_eq!(asks(), (2, 0));

    assert!(session.undo().unwrap());
    assert_eq!(session.legal_moves(), [offer(0)].as_slice());
    assert_eq!(asks(), (3, 0));
}

#[test]
fn a_refused_move_keeps_the_answers() {
    let mut session = counted();
    assert_eq!(session.hint(), Some(offer(0)));
    assert_eq!(session.legal_moves(), [offer(0)].as_slice());
    assert_eq!(asks(), (1, 1));

    assert_eq!(session.apply(offer(1)), Err(MoveError::Unsupported));
    assert_eq!(session.hint(), Some(offer(0)));
    assert_eq!(session.legal_moves(), [offer(0)].as_slice());
    assert_eq!(asks(), (1, 1));
}

#[test]
fn the_end_of_the_history_a_refused_undo_and_a_refused_redo_keep_the_answers() {
    let mut session = counted();
    assert_eq!(session.hint(), Some(offer(0)));
    assert!(!session.undo().unwrap());
    assert!(!session.redo().unwrap());
    assert_eq!(session.hint(), Some(offer(0)));
    assert_eq!(asks(), (0, 1));
}

#[derive(Clone)]
struct Switched {
    at: u8,
}

impl Game for Switched {
    fn apply(&mut self, mv: Move) -> Result<(), MoveError> {
        if self.at != 0 {
            return Err(MoveError::Unsupported);
        }
        let next = if mv == offer(0) {
            1
        } else if mv == offer(1) {
            2
        } else {
            return Err(MoveError::Unsupported);
        };
        self.at = next;
        Ok(())
    }

    fn legal_moves(&self) -> Vec<Move> {
        if self.at == 0 {
            vec![offer(0), offer(1)]
        } else {
            Vec::new()
        }
    }

    fn hint_candidates(&self, knowledge: HintKnowledge) -> Vec<Move> {
        ASKS.with(|asks| asks.set((asks.get().0, asks.get().1 + 1)));
        let mut moves = self.legal_moves();
        if knowledge == HintKnowledge::Full {
            moves.reverse();
        }
        moves
    }

    fn fork(&self) -> Box<dyn Game> {
        Box::new(self.clone())
    }

    fn is_won(&self) -> bool {
        false
    }

    fn piles(&self) -> Vec<PileSnapshot> {
        let cards = (0..u16::from(self.at))
            .map(|id| TableCard {
                card: Card {
                    id: CardId(id),
                    suit: Suit::Clubs,
                    rank: Rank::Two,
                },
                face_up: true,
            })
            .collect();
        vec![PileSnapshot {
            pile: PileRef::Waste,
            cards,
        }]
    }

    fn stock_status(&self) -> Option<StockStatus> {
        None
    }

    fn forced_finish(&self) -> Option<Vec<Move>> {
        None
    }
}

fn switched_deal(_: Variant, _: u64, _: GameOptions) -> Box<dyn Game> {
    Box::new(Switched { at: 0 })
}

fn switched() -> Session {
    Session::with_dealer(
        Variant::Scorpion(crate::game::ScorpionRules::Classic),
        0,
        GameOptions::DEFAULT,
        switched_deal,
    )
}

#[test]
fn changing_the_knowledge_changes_the_cached_hint() {
    let mut session = switched();
    reset_asks();
    assert_eq!(session.hint_knowledge(), HintKnowledge::DEFAULT);
    assert_eq!(session.hint(), Some(offer(0)));
    assert_eq!(asks(), (0, 1));

    session.set_hint_knowledge(HintKnowledge::Full).unwrap();
    assert_eq!(session.hint_knowledge(), HintKnowledge::Full);
    assert_eq!(session.hint(), Some(offer(1)));
    assert_eq!(asks(), (0, 2));

    session.set_hint_knowledge(HintKnowledge::Full).unwrap();
    assert_eq!(session.hint(), Some(offer(1)));
    assert_eq!(asks(), (0, 2), "the same value keeps the cache");
}

#[test]
fn hint_answer_caches_and_invalidates_with_position() {
    let mut session = counted();
    reset_asks();
    for _ in 0..3 {
        assert_eq!(session.hint_answer(), HintAnswer::Move(offer(0)));
        assert_eq!(session.hint(), Some(offer(0)));
    }
    assert_eq!(asks(), (0, 1));

    assert_eq!(session.apply(offer(1)), Err(MoveError::Unsupported));
    assert_eq!(session.hint_answer(), HintAnswer::Move(offer(0)));
    assert_eq!(asks(), (0, 1));

    assert_eq!(session.apply(offer(0)), Ok(()));
    assert_eq!(session.hint_answer(), HintAnswer::Move(offer(1)));
    assert_eq!(asks(), (0, 2));

    assert!(session.undo().unwrap());
    assert_eq!(session.hint_answer(), HintAnswer::Move(offer(0)));
    assert_eq!(asks(), (0, 3));

    assert!(session.redo().unwrap());
    assert_eq!(session.hint_answer(), HintAnswer::Move(offer(1)));
    assert_eq!(asks(), (0, 4));

    session.restart();
    assert_eq!(session.hint_answer(), HintAnswer::Move(offer(0)));
    assert_eq!(asks(), (0, 5));
    assert!(!session.undo().unwrap());
    assert_eq!(session.hint_answer(), HintAnswer::Move(offer(0)));
    assert_eq!(asks(), (0, 5));
}

#[test]
fn changing_the_knowledge_changes_the_cached_hint_answer() {
    let mut session = switched();
    reset_asks();
    assert_eq!(session.hint_answer(), HintAnswer::Move(offer(0)));
    assert_eq!(asks(), (0, 1));

    session.set_hint_knowledge(HintKnowledge::Full).unwrap();
    assert_eq!(session.hint_answer(), HintAnswer::Move(offer(1)));
    assert_eq!(asks(), (0, 2));

    session.set_hint_knowledge(HintKnowledge::Full).unwrap();
    assert_eq!(session.hint_answer(), HintAnswer::Move(offer(1)));
    assert_eq!(asks(), (0, 2), "the same value keeps the cache");
}
