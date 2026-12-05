//! Why an entry of the possible moves panel is inactive: the reasons, the texts and the checks of
//! the stock that several entries share.

use oxysol_core::{PileRef, Session};

pub(super) const fn reason_key(name: Reason) -> &'static str {
    match name {
        Reason::Won => "board.moves.reason.won",
        Reason::Carrying => "board.moves.reason.carrying",
        Reason::NoStock => "board.moves.reason.no_stock",
        Reason::NoPasses => "board.moves.reason.no_passes",
        Reason::NoDeals => "board.moves.reason.no_deals",
        Reason::Blocked => "board.moves.reason.blocked",
        Reason::NothingHere => "board.moves.reason.nothing_here",
        Reason::NoQuick => "board.moves.reason.no_quick",
        Reason::NotCarrying => "board.moves.reason.not_carrying",
        Reason::NoHint => "board.moves.reason.no_hint",
        Reason::NoUndo => "board.moves.reason.no_undo",
        Reason::NoRedo => "board.moves.reason.no_redo",
        Reason::UndoOff => "board.moves.reason.undo_off",
        Reason::QuickOff => "board.moves.reason.quick_off",
        Reason::NoWasteCard => "board.moves.reason.no_waste_card",
        Reason::TargetRejects => "board.moves.reason.target_rejects",
        Reason::NoFinish => "board.moves.reason.no_finish",
        Reason::NoCheck => "board.moves.reason.no_check",
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) enum Reason {
    Won,
    Carrying,
    NoStock,
    NoPasses,
    NoDeals,
    Blocked,
    NothingHere,
    NoQuick,
    NotCarrying,
    NoHint,
    NoUndo,
    NoRedo,
    UndoOff,
    QuickOff,
    NoWasteCard,
    TargetRejects,
    NoFinish,
    NoCheck,
}

pub(super) fn pile_len(session: &Session, pile: PileRef) -> usize {
    session
        .game()
        .piles()
        .iter()
        .find(|snapshot| snapshot.pile == pile)
        .map_or(0, |snapshot| snapshot.cards.len())
}

pub(super) fn stock_reason(session: &Session) -> Reason {
    let Some(stock) = session.game().stock_status() else {
        return Reason::Blocked;
    };
    if stock.deals_left == Some(0) {
        return Reason::NoDeals;
    }
    match (pile_len(session, PileRef::Stock), stock.recycles_left) {
        (0, Some(0)) => Reason::NoPasses,
        (0, _) => Reason::NoStock,
        _ => Reason::Blocked,
    }
}
