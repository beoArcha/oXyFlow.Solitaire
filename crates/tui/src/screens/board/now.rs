//! The text of the `Now:` row: what is focused, carried or hinted, in the colon form
//! `{pile}: {what}`. A pile name is never the object of a verb, so a language can decline the rest
//! of the sentence freely. The row is also what a screen reader reads.

use oxysol_core::{Move, PileRef, PileSnapshot, StockKind, Variant};

use super::status::{self, StatusNote, look_at};
use crate::announce::{Look, look_text, pile_name, targets_text};
use crate::i18n::{t, tf};
use crate::layout::grid::GRID_COLS;

const CARRYING_KEY: &str = "board.action.carrying";

fn snapshot_of(piles: &[PileSnapshot], pile: PileRef) -> Option<&PileSnapshot> {
    piles.iter().find(|snapshot| snapshot.pile == pile)
}

/// The cards `count` deep in `pile` in words: the card, or `3 cards from seven of hearts`.
fn what_of(piles: &[PileSnapshot], pile: PileRef, count: usize) -> String {
    let card = look_text(snapshot_of(piles, pile).map_or(Look::Empty, |s| look_at(s, count)));
    if count > 1 {
        return tf(
            "board.action.cards",
            &[("count", &count.to_string()), ("what", &card)],
        );
    }
    card
}

/// The row while the cursor browses `pile`, `depth` cards from its top.
pub(super) fn browsing(
    variant: Variant,
    piles: &[PileSnapshot],
    pile: PileRef,
    depth: usize,
) -> String {
    let what = look_text(snapshot_of(piles, pile).map_or(Look::Empty, |s| look_at(s, depth)));
    let name = pile_name(variant, pile);
    if depth > 1 && !variant.has_redeal() {
        return tf(
            "board.action.browsing_run",
            &[
                ("pile", &name),
                ("count", &depth.to_string()),
                ("what", &what),
            ],
        );
    }
    tf("board.action.browsing", &[("pile", &name), ("what", &what)])
}

/// The row while `count` cards of `source` are picked up and `targets` piles accept them.
pub(super) fn carrying(
    variant: Variant,
    piles: &[PileSnapshot],
    source: PileRef,
    count: u8,
    targets: usize,
) -> String {
    tf(
        CARRYING_KEY,
        &[
            ("what", &what_of(piles, source, usize::from(count))),
            ("pile", &pile_name(variant, source)),
            ("targets", &targets_text(targets)),
        ],
    )
}

const PYRAMID_SHORT_KEY: &str = "board.name.pyramid_short";
const HINT_MOVE_KEY: &str = "board.action.hint_move";

/// The compact name of a pile, such as `T5`; the piles that are never crowded keep their name.
fn short_pile_name(variant: Variant, pile: PileRef) -> String {
    let ordinal = |index: u8| (u16::from(index) + 1).to_string();
    match pile {
        PileRef::Tableau(index) if variant.spec().stock == StockKind::RefillGrid => {
            let cols = u8::try_from(GRID_COLS).unwrap_or(5);
            tf(
                PYRAMID_SHORT_KEY,
                &[
                    ("row", &ordinal(index / cols)),
                    ("position", &ordinal(index % cols)),
                ],
            )
        }
        PileRef::Tableau(index) => tf("board.name.tableau_short", &[("number", &ordinal(index))]),
        PileRef::Foundation(index) => tf(
            "board.name.foundation_short",
            &[("number", &ordinal(index))],
        ),
        PileRef::Cell(index) if variant.has_reserve() => {
            tf("board.name.reserve_short", &[("number", &ordinal(index))])
        }
        PileRef::Cell(index) => tf("board.name.free_cell_short", &[("number", &ordinal(index))]),
        PileRef::Pyramid { row, index } => tf(
            PYRAMID_SHORT_KEY,
            &[("row", &ordinal(row)), ("position", &ordinal(index))],
        ),
        PileRef::Stock | PileRef::Waste => pile_name(variant, pile),
    }
}

/// The wordings of [`carrying`] for a narrow row, longest first: the compact column name with the
/// targets, then without them. The source column stays in every one of them.
pub(super) fn carrying_shorter(
    variant: Variant,
    piles: &[PileSnapshot],
    source: PileRef,
    count: u8,
    targets: usize,
) -> Vec<String> {
    let what = what_of(piles, source, usize::from(count));
    let pile = short_pile_name(variant, source);
    vec![
        tf(
            CARRYING_KEY,
            &[
                ("what", &what),
                ("pile", &pile),
                ("targets", &targets_text(targets)),
            ],
        ),
        tf(
            "board.action.carrying_short",
            &[("what", &what), ("pile", &pile)],
        ),
    ]
}

/// The row after a hint: the move it suggests, named in words with both source and destination.
pub(super) fn hint(variant: Variant, piles: &[PileSnapshot], mv: Move) -> String {
    hint_with(variant, piles, mv, pile_name)
}

/// Compact wording of [`hint`] using short pile names for a narrow `Now:` row.
pub(super) fn hint_shorter(variant: Variant, piles: &[PileSnapshot], mv: Move) -> Vec<String> {
    if matches!(
        mv,
        Move::Stock | Move::Redeal | Move::Remove { second: None, .. }
    ) {
        return Vec::new();
    }
    vec![hint_with(variant, piles, mv, short_pile_name)]
}

fn hint_with(
    variant: Variant,
    piles: &[PileSnapshot],
    mv: Move,
    name_of: fn(Variant, PileRef) -> String,
) -> String {
    match mv {
        Move::Stock if variant.spec().stock == StockKind::RefillGrid => {
            t("board.action.hint_close_gaps").into_owned()
        }
        Move::Stock => t("board.action.hint_stock").into_owned(),
        Move::Redeal => t("board.action.hint_redeal").into_owned(),
        Move::Transfer { from, to, count } => tf(
            HINT_MOVE_KEY,
            &[
                ("what", &what_of(piles, from, usize::from(count))),
                ("from", &name_of(variant, from)),
                ("to", &name_of(variant, to)),
            ],
        ),
        Move::Extract { from, index, to } => {
            let len = snapshot_of(piles, from).map_or(0, |s| s.cards.len());
            let depth = len.saturating_sub(usize::from(index)).max(1);
            let card =
                look_text(snapshot_of(piles, from).map_or(Look::Empty, |s| look_at(s, depth)));
            tf(
                HINT_MOVE_KEY,
                &[
                    ("what", &card),
                    ("from", &name_of(variant, from)),
                    ("to", &name_of(variant, to)),
                ],
            )
        }
        Move::Remove { first, second } => {
            let (first, second) = super::hint::orient_remove(first, second);
            match second {
                Some(other) => tf(
                    "board.action.hint_pair",
                    &[
                        ("what", &what_of(piles, first, 1)),
                        ("from", &name_of(variant, first)),
                        ("other", &what_of(piles, other, 1)),
                        ("to", &name_of(variant, other)),
                    ],
                ),
                None => tf(
                    "board.action.hint_single",
                    &[("what", &what_of(piles, first, 1))],
                ),
            }
        }
    }
}

/// Which board event a move description announces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MoveKind {
    Moved,
    Undone,
    Redone,
}

fn move_keys(kind: MoveKind) -> (&'static str, &'static str, &'static str, &'static str) {
    match kind {
        MoveKind::Moved => (
            status::MOVED,
            "board.status.moved_detail",
            "board.status.removed_pair_detail",
            "board.status.removed_single_detail",
        ),
        MoveKind::Undone => (
            status::UNDONE,
            "board.status.undone_detail",
            "board.status.undone_pair_detail",
            "board.status.undone_single_detail",
        ),
        MoveKind::Redone => (
            status::REDONE,
            "board.status.redone_detail",
            "board.status.redone_pair_detail",
            "board.status.redone_single_detail",
        ),
    }
}

fn detail_note(
    key: &'static str,
    build: impl Fn(fn(Variant, PileRef) -> String) -> String,
) -> StatusNote {
    let text = build(pile_name);
    let compact = build(short_pile_name);
    let shorter = if compact == text {
        Vec::new()
    } else {
        vec![compact]
    };
    StatusNote::Detail { key, text, shorter }
}

fn remove_note(
    variant: Variant,
    piles: &[PileSnapshot],
    first: PileRef,
    second: Option<PileRef>,
    kind: MoveKind,
    keys: (&'static str, &'static str, &'static str),
) -> StatusNote {
    let (base_key, pair_key, single_key) = keys;
    let (first, second) = super::hint::orient_remove(first, second);
    let key = if kind == MoveKind::Moved {
        status::REMOVED
    } else {
        base_key
    };
    match second {
        Some(other) => {
            let first_what = what_of(piles, first, 1);
            let other_what = what_of(piles, other, 1);
            detail_note(key, |name_of| {
                tf(
                    pair_key,
                    &[
                        ("what", &first_what),
                        ("from", &name_of(variant, first)),
                        ("other", &other_what),
                        ("to", &name_of(variant, other)),
                    ],
                )
            })
        }
        None => {
            let what = what_of(piles, first, 1);
            detail_note(key, |name_of| {
                tf(
                    single_key,
                    &[("what", &what), ("from", &name_of(variant, first))],
                )
            })
        }
    }
}

fn transfer_note(
    variant: Variant,
    base_key: &'static str,
    move_key: &'static str,
    what: &str,
    (origin, dest): (PileRef, PileRef),
) -> StatusNote {
    detail_note(base_key, |name_of| {
        tf(
            move_key,
            &[
                ("what", what),
                ("from", &name_of(variant, origin)),
                ("to", &name_of(variant, dest)),
            ],
        )
    })
}

/// Status note for a completed move, undo or redo, naming the card(s) and pile(s) when applicable.
/// `piles` is the board state before applying a move/redo, or after undoing a move.
pub(super) fn move_note(
    variant: Variant,
    piles: &[PileSnapshot],
    mv: Move,
    kind: MoveKind,
) -> StatusNote {
    let (base_key, move_key, pair_key, single_key) = move_keys(kind);
    let reversed = kind == MoveKind::Undone;
    match mv {
        Move::Stock | Move::Redeal => {
            let key = match kind {
                MoveKind::Moved => status::done_of(variant, mv),
                MoveKind::Undone => status::UNDONE,
                MoveKind::Redone => status::REDONE,
            };
            StatusNote::Message(key)
        }
        Move::Transfer { from, to, count } => {
            let what = what_of(piles, from, usize::from(count));
            let pair = if reversed { (to, from) } else { (from, to) };
            transfer_note(variant, base_key, move_key, &what, pair)
        }
        Move::Extract { from, index, to } => {
            let len = snapshot_of(piles, from).map_or(0, |s| s.cards.len());
            let depth = len.saturating_sub(usize::from(index)).max(1);
            let what =
                look_text(snapshot_of(piles, from).map_or(Look::Empty, |s| look_at(s, depth)));
            let pair = if reversed { (to, from) } else { (from, to) };
            transfer_note(variant, base_key, move_key, &what, pair)
        }
        Move::Remove { first, second } => remove_note(
            variant,
            piles,
            first,
            second,
            kind,
            (base_key, pair_key, single_key),
        ),
    }
}
