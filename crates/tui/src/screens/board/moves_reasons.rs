//! Why an entry of the possible moves panel is inactive: one reason per refusal, taken from the
//! `MoveError` the engine gives for the move the entry would play, and the checks of the stock that
//! several entries share.
//!
//! The engine only lists the moves it accepts, so a refusal has no error of its own. The panel
//! therefore asks `Session::probe`: every target the pick could reach is tried and the answer is
//! the engine's own, never a rule restated here.

use oxysol_core::{
    FoundationOrder, GameOptions, Move, MoveError, PileRef, Session, StockKind, Variant,
};

use super::BoardScreen;
use super::moves::Refusal;
use super::status;
use crate::board_entries::Reason;
use crate::settings::WasteKey;

pub(super) const fn reason_key(name: Reason) -> &'static str {
    match name {
        Reason::Won => "board.moves.reason.won",
        Reason::Carrying => "board.moves.reason.carrying",
        Reason::NoStock => "board.moves.reason.no_stock",
        Reason::NoPasses => "board.moves.reason.no_passes",
        Reason::NoDeals => "board.moves.reason.no_deals",
        Reason::NoGaps => "board.moves.reason.no_gaps",
        Reason::NoRedeals => "board.moves.reason.no_redeals",
        Reason::MerciUnavailable => "board.moves.reason.merci_unavailable",
        Reason::NoTarget => "board.moves.reason.no_target",
        Reason::NoCards => "board.moves.reason.no_cards",
        Reason::FaceDown => "board.moves.reason.face_down",
        Reason::Covered => "board.moves.reason.covered",
        Reason::ReserveRowOnly => "board.moves.reason.reserve_row_only",
        Reason::EmptyColumn => "board.moves.reason.empty_column",
        Reason::NotEnoughSpace => "board.moves.reason.not_enough_space",
        Reason::NotAPair => "board.moves.reason.not_a_pair",
        Reason::NoPartner => "board.moves.reason.no_partner",
        Reason::NotSameRank => "board.moves.reason.not_same_rank",
        Reason::NoSameRank => "board.moves.reason.no_same_rank",
        Reason::NoOpenSameRank => "board.moves.reason.no_open_same_rank",
        Reason::NoThirteenPartner => "board.moves.reason.no_thirteen_partner",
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

/// Whether `error` refuses a Nestor reserve card locked behind the last remaining one.
fn is_reserve_row_blocked(variant: Variant, options: GameOptions, error: &MoveError) -> bool {
    matches!(error, MoveError::Blocked) && variant == Variant::Nestor && options.nestor_reserve_row
}

impl Reason {
    /// The reason for an error the engine returned, in the words of `variant` and `options`.
    pub(super) fn of_error_for(variant: Variant, options: GameOptions, error: &MoveError) -> Self {
        if is_reserve_row_blocked(variant, options, error) {
            return Self::ReserveRowOnly;
        }
        if matches!(error, MoveError::NotAPair)
            && variant.spec().foundation == FoundationOrder::SameRankPairs
        {
            return Self::NotSameRank;
        }
        Self::of_error(error)
    }

    /// The reason for an error the engine returned, in the words of this game.
    pub(super) fn of_error(error: &MoveError) -> Self {
        match error {
            MoveError::Unsupported => Self::Blocked,
            MoveError::NoSuchPile(_) => Self::Blocked,
            MoveError::EmptySource(_) => Self::NoCards,
            MoveError::FaceDown => Self::FaceDown,
            MoveError::InvalidSequence => Self::InvalidSequence,
            MoveError::TargetRejects => Self::TargetRejects,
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

/// The status sentence of a refused move, one key per [`MoveError`].
pub(super) fn status_key(error: &MoveError) -> &'static str {
    match error {
        MoveError::Unsupported => "board.error.unsupported",
        MoveError::NoSuchPile(_) => "board.error.no_such_pile",
        MoveError::EmptySource(_) => "board.error.empty_source",
        MoveError::FaceDown => "board.error.face_down",
        MoveError::InvalidSequence => "board.error.invalid_sequence",
        MoveError::TargetRejects => "board.error.target_rejects",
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

/// Whether `error` refuses a card that was to leave alone because it is not worth thirteen. The
/// board asks for that only when no free card pairs with it, so the sentence names the missing
/// partner and not a sum of two cards the player never chose.
fn lacks_partner(mv: Move, error: &MoveError) -> bool {
    matches!(
        (mv, error),
        (Move::Remove { second: None, .. }, MoveError::NotAPair)
    )
}

/// Whether `variant` removes touching pairs that add up to thirteen on a refill grid, so a
/// partner must touch the chosen card as well as make thirteen with it.
pub(super) fn touching_thirteen(variant: Variant) -> bool {
    let spec = variant.spec();
    spec.foundation == FoundationOrder::PairsToThirteen && spec.stock == StockKind::RefillGrid
}

/// What to say when no card pairs with the chosen one: the status sentence and the short reason.
/// On a refill grid a partner must touch the card, elsewhere it only has to be open.
fn missing_partner(variant: Variant) -> (&'static str, Reason) {
    let spec = variant.spec();
    let same_rank = spec.foundation == FoundationOrder::SameRankPairs;
    if touching_thirteen(variant) {
        (status::NO_THIRTEEN_PARTNER, Reason::NoThirteenPartner)
    } else if same_rank && spec.stock == StockKind::RefillGrid {
        (status::NO_SAME_RANK_PARTNER, Reason::NoSameRank)
    } else if same_rank {
        (status::NO_OPEN_SAME_RANK, Reason::NoOpenSameRank)
    } else {
        (status::NO_PARTNER, Reason::NoPartner)
    }
}

/// The status sentence for `mv`, refused with `error`.
pub(super) fn refusal_key(
    variant: Variant,
    options: GameOptions,
    mv: Move,
    error: &MoveError,
) -> &'static str {
    let spec = variant.spec();
    if is_reserve_row_blocked(variant, options, error) {
        return "board.error.reserve_row_only";
    }
    if mv == Move::Stock
        && spec.stock == StockKind::RefillGrid
        && matches!(error, MoveError::TargetRejects | MoveError::StockEmpty)
    {
        return status::NO_GAPS;
    }
    if lacks_partner(mv, error) {
        return missing_partner(variant).0;
    }
    if matches!(error, MoveError::NotAPair) && spec.foundation == FoundationOrder::SameRankPairs {
        return "board.error.not_same_rank";
    }
    status_key(error)
}

fn probe_reason(session: &Session, mv: Move) -> Reason {
    let variant = session.variant();
    match session.probe(mv) {
        Err(error) if lacks_partner(mv, &error) => missing_partner(variant).1,
        Ok(()) | Err(_) => engine_reason(session, &[mv]),
    }
}

pub(super) fn pile_len(session: &Session, pile: PileRef) -> usize {
    session
        .game()
        .piles()
        .iter()
        .find(|snapshot| snapshot.pile == pile)
        .map_or(0, |snapshot| snapshot.cards.len())
}

/// Why the stock cannot be turned: a row-deal stock with no deals left says so itself, and
/// every other refusal is the engine's own answer for the stock move, unranked, so a refusal
/// such as Spider's empty column keeps its reason.
pub(super) fn stock_reason(session: &Session) -> Reason {
    let Some(stock) = session.game().stock_status() else {
        return Reason::Blocked;
    };
    if stock.deals_left == Some(0) {
        return Reason::NoDeals;
    }
    let refill_grid = session.variant().spec().stock == StockKind::RefillGrid;
    match session.probe(Move::Stock) {
        Err(MoveError::TargetRejects | MoveError::StockEmpty) if refill_grid => Reason::NoGaps,
        Err(error) => Reason::of_error_for(session.variant(), session.options(), &error),
        Ok(()) => Reason::Blocked,
    }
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
        Err(Refusal::Error(error)) => Reason::of_error(&error),
        Err(Refusal::Probe(mv)) => probe_reason(session, mv),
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
/// or in Pyramid a removal of the card alone and of each pair it makes. A run is not
/// tried on the foundations and the cells: they take one card, and their "too many cards" would
/// hide that no column takes the run. The waste stays, because in Golf it is the only target.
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
            .filter(|to| count == 1 || !matches!(to, PileRef::Foundation(_) | PileRef::Cell(_)))
            .map(|to| Move::Transfer {
                from: pile,
                to,
                count,
            })
            .collect()
    }
}

/// What the engine says about `probes`, tried through [`Session::probe`]: the reason of the target
/// that got furthest, or `NoTarget` when no probe names anything about the cards.
fn engine_reason(session: &Session, probes: &[Move]) -> Reason {
    match ranked_error(session, probes) {
        Some(error) => Reason::of_error_for(session.variant(), session.options(), &error),
        None => Reason::NoTarget,
    }
}

/// The error of the target that got furthest among `probes`, tried through [`Session::probe`]:
/// `None` when a probe is accepted or none names anything about the cards.
fn ranked_error(session: &Session, probes: &[Move]) -> Option<MoveError> {
    let mut best: Option<(u8, MoveError)> = None;
    for &probe in probes {
        match session.probe(probe) {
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
