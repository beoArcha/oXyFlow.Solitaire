//! Helpers shared by the flow tests: a fixed seed, a compact text form of a table, and the pile,
//! waste and stock checks that the golf and TriPeaks flows share.

use oxysol_core::notation::{card_code, pile_code, player_card_code};
use oxysol_core::{
    Move, MoveError, PileRef, PileSnapshot, Session, SessionRecord, StockStatus, TableCard, Variant,
};

pub const SEED: u64 = 42;

/// One line per pile in `piles()` order: `T2: 4S 9D KH`, every card by its face, bottom to top.
pub fn layout(variant: Variant, piles: &[PileSnapshot]) -> String {
    lines(variant, piles, |card| card_code(card.card))
}

/// Like [`layout`], but a face-down card is `XX` as the player view writes it.
pub fn player_layout(variant: Variant, piles: &[PileSnapshot]) -> String {
    lines(variant, piles, |card| player_card_code(*card))
}

fn lines(variant: Variant, piles: &[PileSnapshot], code: impl Fn(&TableCard) -> String) -> String {
    let lines: Vec<String> = piles
        .iter()
        .map(|pile| {
            let cards: String = pile
                .cards
                .iter()
                .map(|card| format!(" {}", code(card)))
                .collect();
            format!("{}:{cards}", pile_code(variant, pile.pile))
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
