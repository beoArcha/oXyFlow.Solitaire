//! Rules of the games. Internal: callers reach them only through [`crate::deal`].

pub(crate) mod belle_lucie;
pub(crate) mod canfield;
pub(crate) mod finish;
pub(crate) mod freecell;
pub(crate) mod golf;
pub(crate) mod klondike;
pub(crate) mod monte_carlo;
pub(crate) mod nestor;
pub(crate) mod parts;
pub(crate) mod progress;
pub(crate) mod pyramid;
pub(crate) mod scorpion;
pub(crate) mod spider;
pub(crate) mod tripeaks;
pub(crate) mod yukon;

use crate::card::{Card, Rank};
use crate::moves::{Move, MoveError};
use crate::pile::{PileRef, PileSnapshot, TableCard};
use crate::rules::RANKS;

/// A pile reference index as `u8`; a count that cannot occur saturates instead of panicking.
pub(crate) fn index_ref(index: usize) -> u8 {
    u8::try_from(index).unwrap_or(u8::MAX)
}

/// A pile of face-down cards `down` below face-up cards `up`, both bottom to top.
pub(crate) fn snapshot(pile: PileRef, down: &[Card], up: &[Card]) -> PileSnapshot {
    let face = |face_up| move |&card| TableCard { card, face_up };
    PileSnapshot {
        pile,
        cards: down
            .iter()
            .map(face(false))
            .chain(up.iter().map(face(true)))
            .collect(),
    }
}

/// Validates `from`/`to` pile existence, extracts the movable cards of `from` and returns the
/// top `count` slice.
///
/// Errors, in order: missing `from` or `to` is [`MoveError::NoSuchPile`]; an invalid source
/// propagates from `movable`; an empty source is [`MoveError::EmptySource`]; a count of 0 or
/// above the movable cards is [`MoveError::CountOutOfRange`].
pub(crate) fn check_pile_transfer<'a>(
    from: PileRef,
    to: PileRef,
    count: u8,
    exists: impl Fn(PileRef) -> bool,
    movable: impl FnOnce(PileRef) -> Result<&'a [Card], MoveError>,
) -> Result<&'a [Card], MoveError> {
    for pile in [from, to] {
        if !exists(pile) {
            return Err(MoveError::NoSuchPile(pile));
        }
    }
    let cards = movable(from)?;
    if cards.is_empty() {
        return Err(MoveError::EmptySource(from));
    }
    cards
        .len()
        .checked_sub(usize::from(count))
        .and_then(|at| cards.get(at..))
        .filter(|run| !run.is_empty())
        .ok_or(MoveError::CountOutOfRange { count })
}

/// Moves the top `count` cards from `open_mut(state, from)` onto `open_mut(state, to)`.
pub(crate) fn split_transfer<T>(
    state: &mut T,
    from: PileRef,
    to: PileRef,
    count: u8,
    open_mut: fn(&mut T, PileRef) -> Option<&mut Vec<Card>>,
) {
    let cards = open_mut(state, from).map_or_else(Vec::new, |open| {
        let at = open.len().saturating_sub(usize::from(count));
        open.split_off(at)
    });
    if let Some(open) = open_mut(state, to) {
        open.extend(cards);
    }
}

/// Legal `Move::Transfer` moves out of `from` for counts `1..=available` onto any `to` in
/// `targets()` for which `allowed(to, count)` holds, preserving count-major then target order.
pub(crate) fn transfers_from<I: Iterator<Item = PileRef>>(
    from: PileRef,
    available: usize,
    targets: impl Fn() -> I,
    allowed: impl Fn(PileRef, u8) -> bool,
) -> Vec<Move> {
    let mut moves = Vec::new();
    for count in 1..=u8::try_from(available).unwrap_or(u8::MAX) {
        let accepted = targets().filter(|&to| allowed(to, count));
        moves.extend(accepted.map(|to| Move::Transfer { from, to, count }));
    }
    moves
}

/// Predicate deciding whether a transfer `(from, to, count)` matches a hint rule for `T`.
pub(crate) type HintRule<T> = fn(&T, PileRef, PileRef, u8) -> bool;

/// Every transfer in `moves` matching a rule, best first: the ones matching the first rule in the
/// order of `moves`, then those matching the second, and so on. A move matching two rules appears
/// once, and a move matching none is left out, so the first of the result is the best hinted move.
pub(crate) fn ranked_hints<T>(state: &T, moves: &[Move], rules: &[HintRule<T>]) -> Vec<Move> {
    let mut ranked = Vec::new();
    for &rule in rules {
        let matched = moves.iter().copied().filter(|&mv| {
            transfer_parts(mv).is_some_and(|(from, to, count)| rule(state, from, to, count))
        });
        append_unique(&mut ranked, matched);
    }
    ranked
}

/// Appends the moves of `extra` that `ranked` does not hold yet, keeping the order.
pub(crate) fn append_unique(ranked: &mut Vec<Move>, extra: impl IntoIterator<Item = Move>) {
    for mv in extra {
        if !ranked.contains(&mv) {
            ranked.push(mv);
        }
    }
}

/// The top card of a pile as a one-card slice, or an empty slice when the pile is empty.
pub(crate) fn top_card(cards: &[Card]) -> &[Card] {
    cards
        .get(cards.len().saturating_sub(1)..)
        .unwrap_or_default()
}

/// Turns the top face-down card of `down` onto `up` when `up` is empty.
pub(crate) fn flip_exposed(down: &mut Vec<Card>, up: &mut Vec<Card>) {
    if up.is_empty() {
        up.extend(down.pop());
    }
}

/// Whether `up` ends with a complete king-to-ace run in one suit.
pub(crate) fn ends_with_complete_run(up: &[Card]) -> bool {
    let Some(start) = up.len().checked_sub(usize::from(RANKS)) else {
        return false;
    };
    let run = up.get(start..).unwrap_or_default();
    run.first().is_some_and(|card| card.rank == Rank::King)
        && crate::rules::descending_same_suit(run)
}

/// Moves a complete king-to-ace same-suit run at the top of `up` into the first empty foundation,
/// then turns over an exposed face-down card in `down`.
pub(crate) fn collect_complete_run(
    down: &mut Vec<Card>,
    up: &mut Vec<Card>,
    foundations: &mut [Vec<Card>],
) {
    if !ends_with_complete_run(up) {
        return;
    }
    let Some(foundation) = foundations.iter_mut().find(|cards| cards.is_empty()) else {
        return;
    };
    let at = up.len().saturating_sub(usize::from(RANKS));
    *foundation = up.split_off(at);
    flip_exposed(down, up);
}

fn transfer_parts(mv: Move) -> Option<(PileRef, PileRef, u8)> {
    match mv {
        Move::Transfer { from, to, count } => Some((from, to, count)),
        Move::Stock | Move::Redeal | Move::Remove { .. } | Move::Extract { .. } => None,
    }
}
