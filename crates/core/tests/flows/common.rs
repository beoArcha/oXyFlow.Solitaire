//! Helpers shared by the flow tests: a fixed seed, a compact text form of a table, and the pile,
//! waste and stock checks that the golf and TriPeaks flows share.

use oxysol_core::{
    Move, MoveError, PileRef, PileSnapshot, Rank, Session, SessionRecord, StockStatus, Suit,
    TableCard,
};

pub const SEED: u64 = 42;

fn rank_code(rank: Rank) -> &'static str {
    match rank {
        Rank::Ace => "A",
        Rank::Two => "2",
        Rank::Three => "3",
        Rank::Four => "4",
        Rank::Five => "5",
        Rank::Six => "6",
        Rank::Seven => "7",
        Rank::Eight => "8",
        Rank::Nine => "9",
        Rank::Ten => "10",
        Rank::Jack => "J",
        Rank::Queen => "Q",
        Rank::King => "K",
    }
}

fn suit_code(suit: Suit) -> &'static str {
    match suit {
        Suit::Clubs => "C",
        Suit::Diamonds => "D",
        Suit::Hearts => "H",
        Suit::Spades => "S",
    }
}

/// A card as `7H`, with a `*` after a face-down card.
fn card_code(table_card: &TableCard) -> String {
    let face = if table_card.face_up { "" } else { "*" };
    let card = table_card.card;
    format!("{}{}{face}", rank_code(card.rank), suit_code(card.suit))
}

fn pile_label(pile: PileRef) -> String {
    match pile {
        PileRef::Stock => "Stock".to_owned(),
        PileRef::Waste => "Waste".to_owned(),
        PileRef::Foundation(i) => format!("Foundation {i}"),
        PileRef::Tableau(i) => format!("Tableau {i}"),
        PileRef::Cell(i) => format!("Cell {i}"),
        PileRef::Pyramid { row, index } => format!("Pyramid {row}.{index}"),
    }
}

/// One line per pile in `piles()` order: `Tableau 2: 4S* 9D* KH`, bottom to top.
pub fn layout(piles: &[PileSnapshot]) -> String {
    let lines: Vec<String> = piles
        .iter()
        .map(|pile| {
            let cards: String = pile
                .cards
                .iter()
                .map(|card| format!(" {}", card_code(card)))
                .collect();
            format!("{}:{cards}", pile_label(pile.pile))
        })
        .collect();
    lines.join("\n")
}

/// The number of cards in `pile` of the session's current table.
pub fn pile_len(session: &Session, pile: PileRef) -> usize {
    session
        .game()
        .piles()
        .iter()
        .find(|snapshot| snapshot.pile == pile)
        .map_or(0, |snapshot| snapshot.cards.len())
}

/// The rank of the top waste card, as `"Three"`, or `None` when the waste is empty.
pub fn waste_top(session: &Session) -> Option<String> {
    session
        .game()
        .piles()
        .into_iter()
        .find(|snapshot| snapshot.pile == PileRef::Waste)
        .and_then(|snapshot| snapshot.cards.last().map(|c| format!("{:?}", c.card.rank)))
}

/// Draws the whole stock, which holds `stock_after_deal` cards, one pass: each draw moves a card to
/// the waste, the stock then rejects a draw, and the stock status reports no recycle.
#[track_caller]
pub fn drain_stock(session: &mut Session, stock_after_deal: usize) {
    assert_eq!(pile_len(session, PileRef::Stock), stock_after_deal);
    for _ in 0..stock_after_deal {
        assert_eq!(session.apply(Move::Stock), Ok(()));
    }
    assert_eq!(pile_len(session, PileRef::Stock), 0);
    assert_eq!(pile_len(session, PileRef::Waste), 1 + stock_after_deal);
    assert_eq!(session.apply(Move::Stock), Err(MoveError::StockEmpty));
    assert_eq!(
        session.game().stock_status(),
        Some(StockStatus {
            recycles: 0,
            recycles_left: Some(0),
            deals_left: None,
        })
    );
}

/// The session's record restores to a table with the same piles.
#[track_caller]
pub fn assert_restores(session: &Session) {
    let record: SessionRecord = session.record();
    let restored = Session::restore(record).map(|restored| restored.game().piles());
    assert_eq!(restored.ok(), Some(session.game().piles()));
}
