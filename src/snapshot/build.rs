//! Builds the export structure from a session's read-only views. Pure: the same inputs give
//! the same structure, and it is serialized afterwards.

use oxysol_core::notation::{card_code, move_code, pile_code, player_card_code};
use oxysol_core::{GameOptions, Move, PileRef, PileSnapshot, Session, StockStatus, Variant};

use super::rules::{GUIDE, rules_for};
use super::{Counters, Export, FORMAT_VERSION, PileExport, View};

/// The read-only inputs of one export, taken from a `Session` or fabricated by a test.
pub(super) struct Input<'a> {
    pub variant: Variant,
    pub options: GameOptions,
    pub elapsed_seconds: u64,
    pub piles: &'a [PileSnapshot],
    pub legal_moves: &'a [Move],
    pub stock_status: Option<StockStatus>,
    pub seed: u64,
    pub played: &'a [Move],
}

/// Builds the export of `session` in `view` from the game's current piles, legal moves and
/// stock counters.
pub(super) fn build(session: &Session, view: View, elapsed_seconds: u64) -> Export {
    let piles = session.game().piles();
    let legal_moves = session.game().legal_moves();
    let input = Input {
        variant: session.variant(),
        options: session.options(),
        elapsed_seconds,
        piles: &piles,
        legal_moves: &legal_moves,
        stock_status: session.game().stock_status(),
        seed: session.seed(),
        played: session.played(),
    };
    build_from(&input, view)
}

/// Builds the export structure from `input` for `view`. The embedded rules and guide are
/// normalized to LF so a CRLF checkout of the assets gives the same bytes.
pub(super) fn build_from(input: &Input<'_>, view: View) -> Export {
    let variant = input.variant;
    let full = view == View::Full;
    Export {
        format: FORMAT_VERSION,
        game: variant.spec().name.to_owned(),
        options: input.options,
        view,
        counters: counters_of(input),
        piles: input
            .piles
            .iter()
            .map(|pile| pile_export(variant, pile, full))
            .collect(),
        legal_moves: codes(variant, input.legal_moves),
        rules: rules_for(variant).replace("\r\n", "\n"),
        guide: GUIDE.replace("\r\n", "\n"),
        seed: full.then(|| input.seed.to_string()),
        moves: full.then(|| codes(variant, input.played)),
    }
}

fn counters_of(input: &Input<'_>) -> Counters {
    let status = input.stock_status;
    Counters {
        moves: u64::try_from(input.played.len()).unwrap_or(u64::MAX),
        elapsed_seconds: input.elapsed_seconds,
        recycles: status.map(|status| status.recycles),
        recycles_left: status.and_then(|status| status.recycles_left),
        deals_left: status.and_then(|status| status.deals_left),
    }
}

fn pile_export(variant: Variant, pile: &PileSnapshot, full: bool) -> PileExport {
    let code = pile_code(variant, pile.pile);
    if !full && pile.pile == PileRef::Stock {
        return PileExport {
            code,
            cards: visible_stock_cards(pile),
            count: Some(pile.cards.len()),
            face_down: None,
        };
    }
    let card = |table_card: &oxysol_core::TableCard| {
        if full {
            card_code(table_card.card)
        } else {
            player_card_code(*table_card)
        }
    };
    PileExport {
        code,
        cards: pile.cards.iter().map(card).collect(),
        count: None,
        face_down: full
            .then(|| face_down_below(pile))
            .filter(|&count| count > 0),
    }
}

/// The face-up cards at the top of a stock (Pyramid shows its top card): visible at the
/// board, so the player view names them, while the rest of the stock stays a count.
fn visible_stock_cards(pile: &PileSnapshot) -> Vec<String> {
    let hidden = pile
        .cards
        .iter()
        .rposition(|card| !card.face_up)
        .map_or(0, |index| index + 1);
    pile.cards[hidden..]
        .iter()
        .map(|card| card_code(card.card))
        .collect()
}

fn face_down_below(pile: &PileSnapshot) -> usize {
    pile.cards.iter().take_while(|card| !card.face_up).count()
}

fn codes(variant: Variant, moves: &[Move]) -> Vec<String> {
    moves.iter().map(|mv| move_code(variant, *mv)).collect()
}
