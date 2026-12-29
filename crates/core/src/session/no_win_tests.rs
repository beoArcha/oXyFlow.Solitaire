//! Hand-built closed circles for the no-win search: stock, two columns, foundation, exits out of
//! a circle, an unturned stock, and the answer cache across a move, undo and redo.

use super::*;
use crate::card::{Card, CardId, Rank, Suit};
use crate::game::{DrawCount, StockStatus};
use crate::pile::{PileRef, PileSnapshot, TableCard};
use std::cell::{Cell, RefCell};

const HIDDEN_CARD_ID: u16 = 200;
const EXIT_MOVE: Move = Move::Remove {
    first: PileRef::Waste,
    second: None,
};

thread_local! {
    static PRESET: RefCell<Option<Loop>> = const { RefCell::new(None) };
    static SEARCH_ASKS: Cell<usize> = const { Cell::new(0) };
}

fn search_asks() -> usize {
    SEARCH_ASKS.with(Cell::get)
}

fn reset_search_asks() {
    SEARCH_ASKS.with(|asks| asks.set(0));
}

#[derive(Clone, Copy)]
enum Kind {
    Stock { cards: u8 },
    Columns { columns: u8 },
    Foundation,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Exit {
    Win,
    Reveal,
}

#[derive(Clone)]
struct Loop {
    kind: Kind,
    at: u8,
    recycles: u32,
    suggest: bool,
    hidden: bool,
    revealed: bool,
    exit: Option<Exit>,
    exit_at: u8,
    won: bool,
    moveless: bool,
}

impl Loop {
    fn closed(kind: Kind, at: u8, recycles: u32) -> Self {
        Self {
            kind,
            at,
            recycles,
            suggest: false,
            hidden: false,
            revealed: false,
            exit: None,
            exit_at: 0,
            won: false,
            moveless: false,
        }
    }

    fn with_exit(mut self, exit: Exit, exit_at: u8) -> Self {
        self.exit = Some(exit);
        self.exit_at = exit_at;
        self.hidden = exit == Exit::Reveal;
        self
    }

    fn suggesting(mut self) -> Self {
        self.suggest = true;
        self
    }

    fn moveless(mut self) -> Self {
        self.moveless = true;
        self
    }

    fn state_count(&self) -> u8 {
        match self.kind {
            Kind::Stock { cards } => cards + 1,
            Kind::Columns { columns } => columns,
            Kind::Foundation => 2,
        }
    }

    fn circle_move(&self) -> Move {
        match self.kind {
            Kind::Stock { .. } => Move::Stock,
            Kind::Columns { columns } => Move::Transfer {
                from: PileRef::Tableau(self.at),
                to: PileRef::Tableau((self.at + 1) % columns),
                count: 1,
            },
            Kind::Foundation => {
                let (from, to) = if self.at == 0 {
                    (PileRef::Foundation(0), PileRef::Tableau(0))
                } else {
                    (PileRef::Tableau(0), PileRef::Foundation(0))
                };
                Move::Transfer { from, to, count: 1 }
            }
        }
    }

    fn advance_circle(&mut self) {
        match self.kind {
            Kind::Stock { cards } => {
                if self.at < cards {
                    self.at += 1;
                } else {
                    self.at = 0;
                    self.recycles = self.recycles.saturating_add(1);
                }
            }
            Kind::Columns { columns } => self.at = (self.at + 1) % columns,
            Kind::Foundation => self.at = 1 - self.at,
        }
    }

    fn exit_available(&self) -> bool {
        self.exit
            .is_some_and(|exit| self.at == self.exit_at && !(exit == Exit::Reveal && self.revealed))
    }

    fn apply_exit(&mut self) -> Result<(), MoveError> {
        match self.exit {
            Some(Exit::Win) => {
                self.won = true;
                Ok(())
            }
            Some(Exit::Reveal) => {
                self.revealed = true;
                Ok(())
            }
            None => Err(MoveError::Unsupported),
        }
    }

    fn push_kind_piles(&self, piles: &mut Vec<PileSnapshot>) {
        match self.kind {
            Kind::Stock { cards } => self.push_stock_piles(cards, piles),
            Kind::Columns { columns } => self.push_column_piles(columns, piles),
            Kind::Foundation => self.push_foundation_piles(piles),
        }
    }

    fn push_stock_piles(&self, cards: u8, piles: &mut Vec<PileSnapshot>) {
        let remaining = cards - self.at;
        let stock = (0..remaining)
            .map(|id| table_card(u16::from(id), false))
            .collect();
        let waste = (remaining..cards)
            .map(|id| table_card(u16::from(id), true))
            .collect();
        piles.push(PileSnapshot {
            pile: PileRef::Stock,
            cards: stock,
        });
        piles.push(PileSnapshot {
            pile: PileRef::Waste,
            cards: waste,
        });
    }

    fn push_column_piles(&self, columns: u8, piles: &mut Vec<PileSnapshot>) {
        for index in 0..columns {
            let cards = if index == self.at {
                vec![table_card(1, true)]
            } else {
                Vec::new()
            };
            piles.push(PileSnapshot {
                pile: PileRef::Tableau(index),
                cards,
            });
        }
    }

    fn push_foundation_piles(&self, piles: &mut Vec<PileSnapshot>) {
        let moved = vec![table_card(1, true)];
        let (foundation, tableau) = if self.at == 0 {
            (moved, Vec::new())
        } else {
            (Vec::new(), moved)
        };
        piles.push(PileSnapshot {
            pile: PileRef::Foundation(0),
            cards: foundation,
        });
        piles.push(PileSnapshot {
            pile: PileRef::Tableau(0),
            cards: tableau,
        });
    }
}

fn table_card(id: u16, face_up: bool) -> TableCard {
    TableCard {
        card: Card {
            id: CardId(id),
            suit: Suit::Spades,
            rank: Rank::Ace,
        },
        face_up,
    }
}

impl Game for Loop {
    fn apply(&mut self, mv: Move) -> Result<(), MoveError> {
        if self.won || self.moveless {
            return Err(MoveError::Unsupported);
        }
        if mv == self.circle_move() {
            self.advance_circle();
            return Ok(());
        }
        if mv == EXIT_MOVE && self.exit_available() {
            return self.apply_exit();
        }
        Err(MoveError::Unsupported)
    }

    fn legal_moves(&self) -> Vec<Move> {
        SEARCH_ASKS.with(|asks| asks.set(asks.get() + 1));
        if self.won || self.moveless {
            return Vec::new();
        }
        let mut moves = vec![self.circle_move()];
        if self.exit_available() {
            moves.push(EXIT_MOVE);
        }
        moves
    }

    fn hint_candidates(&self, _: HintKnowledge) -> Vec<Move> {
        if self.won || self.moveless || !self.suggest {
            return Vec::new();
        }
        vec![self.circle_move()]
    }

    fn fork(&self) -> Box<dyn Game> {
        Box::new(self.clone())
    }

    fn is_won(&self) -> bool {
        self.won
    }

    fn piles(&self) -> Vec<PileSnapshot> {
        let mut piles = Vec::new();
        self.push_kind_piles(&mut piles);
        if self.hidden {
            piles.push(PileSnapshot {
                pile: PileRef::Cell(0),
                cards: vec![table_card(HIDDEN_CARD_ID, self.revealed)],
            });
        }
        piles
    }

    fn stock_status(&self) -> Option<StockStatus> {
        match self.kind {
            Kind::Stock { .. } => Some(StockStatus {
                recycles: self.recycles,
                recycles_left: None,
                deals_left: None,
            }),
            _ => None,
        }
    }

    fn forced_finish(&self) -> Option<Vec<Move>> {
        None
    }
}

fn session(game: Loop) -> Session {
    PRESET.with(|slot| *slot.borrow_mut() = Some(game));
    fn dealer(_: Variant, _: u64, _: GameOptions) -> Box<dyn Game> {
        let game = PRESET
            .with(|slot| slot.borrow().clone())
            .expect("preset loop game");
        Box::new(game)
    }
    let mut session = Session::with_dealer(
        Variant::Klondike(DrawCount::One),
        0,
        GameOptions::DEFAULT,
        dealer,
    );
    session.set_hint_knowledge(HintKnowledge::Rules).unwrap();
    session
}

#[test]
fn closed_circle_over_known_stock_is_no_win_possible() {
    let game = Loop::closed(Kind::Stock { cards: 3 }, 0, 1);
    let session = session(game);
    assert!(
        session
            .game()
            .stock_status()
            .is_some_and(|status| status.recycles > 0)
    );
    assert_eq!(session.hint_answer(), HintAnswer::NoWinPossible);
}

#[test]
fn closed_circle_over_two_columns_is_no_win_possible() {
    let session = session(Loop::closed(Kind::Columns { columns: 2 }, 0, 0));
    assert_eq!(session.hint_answer(), HintAnswer::NoWinPossible);
}

#[test]
fn closed_circle_over_a_foundation_is_no_win_possible() {
    let session = session(Loop::closed(Kind::Foundation, 0, 0));
    assert_eq!(session.hint_answer(), HintAnswer::NoWinPossible);
}

fn assert_exit_breaks_circle(kind: Kind, exit_at: u8) {
    let win = Loop::closed(kind, 0, 1).with_exit(Exit::Win, exit_at);
    assert_eq!(session(win).hint_answer(), HintAnswer::NoMove);
    let reveal = Loop::closed(kind, 0, 1).with_exit(Exit::Reveal, exit_at);
    assert_eq!(session(reveal).hint_answer(), HintAnswer::NoMove);
}

#[test]
fn an_exit_to_a_win_or_a_reveal_breaks_each_closed_circle() {
    assert_exit_breaks_circle(Kind::Stock { cards: 3 }, 2);
    assert_exit_breaks_circle(Kind::Columns { columns: 2 }, 1);
    assert_exit_breaks_circle(Kind::Foundation, 1);
}

#[test]
fn one_exit_among_twenty_moves_is_not_proven() {
    let kind = Kind::Columns { columns: 19 };
    let closed = Loop::closed(kind, 0, 0);
    assert_eq!(closed.state_count() + 1, 20);
    assert_eq!(session(closed).hint_answer(), HintAnswer::NoWinPossible);
    assert_exit_breaks_circle(kind, 9);
}

#[test]
fn a_position_without_legal_moves_is_no_move_not_no_win_possible() {
    let session = session(Loop::closed(Kind::Foundation, 0, 0).moveless());
    assert!(session.game().legal_moves().is_empty());
    assert_eq!(session.hint_answer(), HintAnswer::NoMove);
}

#[test]
fn a_stock_not_yet_turned_through_once_is_not_proven() {
    let game = Loop::closed(Kind::Stock { cards: 3 }, 0, 0);
    let session = session(game);
    assert_eq!(
        session.game().stock_status().map(|status| status.recycles),
        Some(0)
    );
    assert_eq!(session.hint_answer(), HintAnswer::NoMove);
}

#[test]
fn the_hint_answer_is_cached_and_recomputed_after_a_move_and_undo() {
    let forward = Move::Transfer {
        from: PileRef::Tableau(0),
        to: PileRef::Tableau(1),
        count: 1,
    };
    let mut session = session(Loop::closed(Kind::Columns { columns: 2 }, 0, 0).suggesting());
    reset_search_asks();
    assert_eq!(session.hint_answer(), HintAnswer::Move(forward));
    assert_eq!(session.hint_answer(), HintAnswer::Move(forward));
    assert_eq!(search_asks(), 0);

    assert_eq!(session.apply(forward), Ok(()));
    assert_eq!(session.hint_answer(), HintAnswer::NoWinPossible);
    let after_move = search_asks();
    assert!(after_move > 0);
    assert_eq!(session.hint_answer(), HintAnswer::NoWinPossible);
    assert_eq!(search_asks(), after_move);

    assert!(session.undo().unwrap());
    assert_eq!(session.hint_answer(), HintAnswer::Move(forward));
    assert_eq!(search_asks(), after_move);

    assert!(session.redo().unwrap());
    assert_eq!(session.hint_answer(), HintAnswer::NoWinPossible);
    assert!(search_asks() > after_move);
}
