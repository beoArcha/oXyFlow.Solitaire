//! Why an entry of the possible moves panel is inactive: one reason per refusal, taken from the
//! `MoveError` the engine gives for the move the entry would play, and the checks of the stock that
//! several entries share.
//!
//! The engine only lists the moves it accepts, so a refusal has no error of its own. The panel
//! therefore asks a copy of the running game: every target the pick could reach is tried on it and
//! the answer is the engine's own, never a rule restated here.

use oxysol_core::{Move, MoveError, PileRef, Session};

use super::BoardScreen;
use super::moves::Refusal;
use crate::settings::WasteKey;

/// One reason a board action cannot run now, with one text in `board.moves.reason.*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Reason {
    Won,
    Carrying,
    NoStock,
    NoPasses,
    NoDeals,
    NoRedeals,
    MerciUnavailable,
    NoTarget,
    NoCards,
    FaceDown,
    Covered,
    EmptyColumn,
    NotEnoughSpace,
    NotAPair,
    InvalidSequence,
    TooManyCards,
    Blocked,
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

pub(super) const fn reason_key(name: Reason) -> &'static str {
    match name {
        Reason::Won => "board.moves.reason.won",
        Reason::Carrying => "board.moves.reason.carrying",
        Reason::NoStock => "board.moves.reason.no_stock",
        Reason::NoPasses => "board.moves.reason.no_passes",
        Reason::NoDeals => "board.moves.reason.no_deals",
        Reason::NoRedeals => "board.moves.reason.no_redeals",
        Reason::MerciUnavailable => "board.moves.reason.merci_unavailable",
        Reason::NoTarget => "board.moves.reason.no_target",
        Reason::NoCards => "board.moves.reason.no_cards",
        Reason::FaceDown => "board.moves.reason.face_down",
        Reason::Covered => "board.moves.reason.covered",
        Reason::EmptyColumn => "board.moves.reason.empty_column",
        Reason::NotEnoughSpace => "board.moves.reason.not_enough_space",
        Reason::NotAPair => "board.moves.reason.not_a_pair",
        Reason::InvalidSequence => "board.moves.reason.invalid_sequence",
        Reason::TooManyCards => "board.moves.reason.too_many_cards",
        Reason::Blocked => "board.moves.reason.blocked",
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

impl Reason {
    /// The reason for an error the engine returned, in the words of this game.
    pub(super) fn of_error(session: &Session, error: &MoveError) -> Self {
        match error {
            MoveError::Unsupported => Self::Blocked,
            MoveError::NoSuchPile(_) => Self::Blocked,
            MoveError::EmptySource(_) => Self::NoCards,
            MoveError::FaceDown => Self::FaceDown,
            MoveError::InvalidSequence => Self::InvalidSequence,
            MoveError::TargetRejects => Self::TargetRejects,
            MoveError::StockEmpty if passes_used_up(session) => Self::NoPasses,
            MoveError::StockEmpty => Self::NoStock,
            MoveError::EmptyColumnBlocksDeal => Self::EmptyColumn,
            MoveError::PassesExhausted => Self::NoPasses,
            MoveError::CountOutOfRange { .. } => Self::TooManyCards,
            MoveError::NotEnoughSpace => Self::NotEnoughSpace,
            MoveError::NotAPair => Self::NotAPair,
            MoveError::Blocked => Self::Covered,
            MoveError::NoRedealsLeft => Self::NoRedeals,
            MoveError::MerciUnavailable => Self::MerciUnavailable,
        }
    }
}

/// The status sentence of a refused move, one key per [`MoveError`]. It shares the distinction
/// of [`Reason::of_error`]: draw-to-waste games with no recycles left report an empty stock as
/// exhausted passes.
pub(super) fn status_key(session: &Session, error: &MoveError) -> &'static str {
    match error {
        MoveError::Unsupported => "board.error.unsupported",
        MoveError::NoSuchPile(_) => "board.error.no_such_pile",
        MoveError::EmptySource(_) => "board.error.empty_source",
        MoveError::FaceDown => "board.error.face_down",
        MoveError::InvalidSequence => "board.error.invalid_sequence",
        MoveError::TargetRejects => "board.error.target_rejects",
        MoveError::StockEmpty if passes_used_up(session) => "board.error.passes_exhausted",
        MoveError::StockEmpty => "board.error.stock_empty",
        MoveError::EmptyColumnBlocksDeal => "board.error.empty_column_blocks_deal",
        MoveError::PassesExhausted => "board.error.passes_exhausted",
        MoveError::CountOutOfRange { .. } => "board.error.count_out_of_range",
        MoveError::NotEnoughSpace => "board.error.not_enough_space",
        MoveError::NotAPair => "board.error.not_a_pair",
        MoveError::Blocked => "board.error.blocked",
        MoveError::NoRedealsLeft => "board.error.no_redeals_left",
        MoveError::MerciUnavailable => "board.error.merci_unavailable",
    }
}

/// Whether every pass through the stock has been made: `true` for draw-to-waste games with no
/// recycles left (Pyramid after its last pass, and one-pass games such as Golf, TriPeaks and
/// Australian Patience), which the engine reports as an empty stock. A row-deal stock (Spider) has
/// no passes, and its counters say so with `deals_left`.
fn passes_used_up(session: &Session) -> bool {
    session
        .game()
        .stock_status()
        .is_some_and(|status| status.deals_left.is_none() && status.recycles_left == Some(0))
}

pub(super) fn pile_len(session: &Session, pile: PileRef) -> usize {
    session
        .game()
        .piles()
        .iter()
        .find(|snapshot| snapshot.pile == pile)
        .map_or(0, |snapshot| snapshot.cards.len())
}

/// Why the stock cannot be turned: the counters the game keeps, then the engine's own answer for
/// the deal of a row (Spider's empty column, an exhausted pass).
pub(super) fn stock_reason(session: &Session) -> Reason {
    let Some(stock) = session.game().stock_status() else {
        return Reason::Blocked;
    };
    if stock.deals_left == Some(0) {
        return Reason::NoDeals;
    }
    if pile_len(session, PileRef::Stock) == 0 && stock.recycles_left == Some(0) {
        return Reason::NoPasses;
    }
    match engine_error(session, Move::Stock) {
        Some(error) => Reason::of_error(session, &error),
        None => Reason::Blocked,
    }
}

/// The engine's own error for `mv` on a copy of the game, unranked: a stock refusal such as
/// Spider's empty column must keep its reason, which the ranking of [`engine_reason`] drops.
fn engine_error(session: &Session, mv: Move) -> Option<MoveError> {
    let mut copy = Session::restore(session.record()).ok()?;
    copy.apply(mv).err()
}

/// Why the cards under the cursor cannot be picked up: carrying and stock checks first, then the
/// checks the controller makes and the engine's answer for the targets the pick could reach.
pub(super) fn select_reason(screen: &BoardScreen, session: &Session) -> Reason {
    if screen.pick.is_some() {
        return Reason::Carrying;
    }
    let (pile, depth) = (screen.cursor.pile, screen.cursor.depth);
    if pile == PileRef::Stock {
        return stock_reason(session);
    }
    match screen.candidates(pile, depth) {
        Ok(_) => Reason::NoTarget,
        Err(Refusal::Error(error)) => Reason::of_error(session, &error),
        Err(Refusal::Probe(mv)) => engine_reason(session, &[mv]),
        Err(Refusal::NoTargets) => engine_reason(session, &pick_probes(session, pile, depth)),
    }
}

/// Why the waste key cannot play the card on the waste in the current mode.
pub(super) fn waste_reason(screen: &BoardScreen, session: &Session) -> Reason {
    if screen.pick.is_some() {
        return Reason::Carrying;
    }
    let empty = pile_len(session, PileRef::Waste) == 0;
    match screen.drawn.aids.waste_key {
        WasteKey::Off => Reason::Blocked,
        WasteKey::SemiAutomatic if empty => Reason::NoWasteCard,
        WasteKey::SemiAutomatic => Reason::TargetRejects,
        WasteKey::Automatic if empty => Reason::Blocked,
        WasteKey::Automatic => Reason::NoQuick,
    }
}

/// Every move that could carry the picked cards away: a transfer of the run onto each other pile,
/// or in Pyramid a removal of the card alone and of each pair it makes.
fn pick_probes(session: &Session, pile: PileRef, depth: usize) -> Vec<Move> {
    let count = u8::try_from(depth.min(pile_len(session, pile).max(1))).unwrap_or(u8::MAX);
    let others = session
        .game()
        .piles()
        .into_iter()
        .map(|snapshot| snapshot.pile)
        .filter(|other| *other != pile);
    if session.variant().spec().pair_removal {
        let mut probes = vec![Move::Remove {
            first: pile,
            second: None,
        }];
        probes.extend(others.map(|second| Move::Remove {
            first: pile,
            second: Some(second),
        }));
        probes
    } else {
        others
            .map(|to| Move::Transfer {
                from: pile,
                to,
                count,
            })
            .collect()
    }
}

/// What the engine says about `probes`, tried on a copy of the game: the reason of the target
/// that got furthest, or `NoTarget` when no probe names anything about the cards.
fn engine_reason(session: &Session, probes: &[Move]) -> Reason {
    match ranked_error(session, probes) {
        Some(error) => Reason::of_error(session, &error),
        None => Reason::NoTarget,
    }
}

/// The error of the target that got furthest among `probes`, tried on a copy of the game: `None`
/// when a probe is accepted or none names anything about the cards.
fn ranked_error(session: &Session, probes: &[Move]) -> Option<MoveError> {
    let mut copy = Session::restore(session.record()).ok()?;
    let mut best: Option<(u8, MoveError)> = None;
    for &probe in probes {
        match copy.apply(probe) {
            Ok(()) => return None,
            Err(error) => {
                if let Some(rank) = rank(&error)
                    && best.as_ref().is_none_or(|(seen, _)| rank < *seen)
                {
                    best = Some((rank, error));
                }
            }
        }
    }
    best.map(|(_, error)| error)
}

/// Why the cards at `pile` and `depth` have nowhere to go, as the engine's error, so the status
/// row on Enter names the same reason as the possible moves panel.
pub(super) fn pick_error(session: &Session, pile: PileRef, depth: usize) -> Option<MoveError> {
    ranked_error(session, &pick_probes(session, pile, depth))
}

/// How much an error says about the picked cards rather than about one target: the lowest rank
/// wins when several targets refuse, so a run with no room is never reduced to "no target". A
/// `None` rank names a target that simply does not take these cards.
fn rank(error: &MoveError) -> Option<u8> {
    match error {
        MoveError::NotEnoughSpace => Some(0),
        MoveError::CountOutOfRange { .. } => Some(1),
        MoveError::InvalidSequence => Some(2),
        MoveError::NotAPair => Some(3),
        MoveError::Blocked | MoveError::FaceDown | MoveError::MerciUnavailable => Some(4),
        MoveError::TargetRejects
        | MoveError::EmptySource(_)
        | MoveError::NoSuchPile(_)
        | MoveError::Unsupported
        | MoveError::StockEmpty
        | MoveError::PassesExhausted
        | MoveError::NoRedealsLeft
        | MoveError::EmptyColumnBlocksDeal => None,
    }
}
