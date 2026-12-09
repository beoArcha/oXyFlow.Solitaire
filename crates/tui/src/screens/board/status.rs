//! Localized messages of the last event, shown at the right end of the `Now:` row, and what a
//! position shows.

use oxysol_core::{Move, MoveError, PileRef, PileSnapshot};

use super::BoardScreen;
use crate::announce::Look;
use crate::events::Notice;
use crate::i18n::{t, tf};
use crate::widgets::text::clip;

/// Localization key of the message for a rejected move. Every [`MoveError`] has one; the match is
/// exhaustive on purpose, so a new variant cannot be forgotten.
pub(super) const fn error_key(error: &MoveError) -> &'static str {
    match error {
        MoveError::Unsupported => "board.error.unsupported",
        MoveError::NoSuchPile(
            PileRef::Stock
            | PileRef::Waste
            | PileRef::Foundation(_)
            | PileRef::Tableau(_)
            | PileRef::Cell(_)
            | PileRef::Pyramid { .. },
        ) => "board.error.no_such_pile",
        MoveError::EmptySource(
            PileRef::Stock
            | PileRef::Waste
            | PileRef::Foundation(_)
            | PileRef::Tableau(_)
            | PileRef::Cell(_)
            | PileRef::Pyramid { .. },
        ) => "board.error.empty_source",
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
    }
}

pub(super) const NO_TARGETS: &str = "board.status.no_targets";
pub(super) const NOTHING_TO_UNDO: &str = "board.status.nothing_to_undo";
pub(super) const NOTHING_TO_REDO: &str = "board.status.nothing_to_redo";
pub(super) const NO_HINT: &str = "board.status.no_hint";
pub(super) const UNDO_OFF: &str = "board.status.undo_off";
pub(super) const QUICK_OFF: &str = "board.status.quick_off";
pub(super) const WASTE_QUICK_OFF: &str = "board.status.waste_quick_off";
pub(super) const NO_WASTE_CARD: &str = "board.status.no_waste_card";
pub(super) const WASTE_TARGET_REJECTS: &str = "board.status.waste_target_rejects";
pub(super) const SOLVED: &str = "board.status.solved";
pub(super) const MOVED: &str = "board.status.moved";
pub(super) const DEALT: &str = "board.status.dealt";
pub(super) const REMOVED: &str = "board.status.removed";
pub(super) const UNDONE: &str = "board.status.undone";
pub(super) const REDONE: &str = "board.status.redone";
pub(super) const RESTARTED: &str = "board.status.restarted";
pub(super) const FINISHING: &str = "board.status.finishing";
pub(super) const NO_FINISH: &str = "board.status.no_finish";
pub(super) const NOT_POSSIBLE: &str = "board.status.not_possible";
pub(super) const ZOOM_LARGEST: &str = "board.status.zoom_largest";
pub(super) const ZOOM_SMALLEST: &str = "board.status.zoom_smallest";
pub(super) const ZOOM_AUTO: &str = "board.status.zoom_auto";

/// Localization key of the event announced after a move was played.
pub(super) const fn done_of(mv: Move) -> &'static str {
    match mv {
        Move::Stock => DEALT,
        Move::Transfer { .. } => MOVED,
        Move::Remove { .. } => REMOVED,
    }
}

/// What a position shows: nothing, a face-down card, or the card itself. `depth` counts from the
/// top of the pile, as the cursor does.
pub(super) fn look_at(snapshot: &PileSnapshot, depth: usize) -> Look {
    let len = snapshot.cards.len();
    match snapshot.cards.get(len.saturating_sub(depth)) {
        Some(table) if table.face_up => Look::Up(table.card),
        Some(_) => Look::FaceDown,
        None => Look::Empty,
    }
}

/// Minimum columns kept for the body of a clipped notice besides its icon.
const MIN_NOTICE_BODY: usize = 4;

/// Fits `notice` into the right end of the `Now:` row without cutting `Now:` below `min_now`.
pub(super) fn fit_notice(
    width: usize,
    max_budget: usize,
    min_now: usize,
    notice: &Notice,
    unicode: bool,
) -> Option<String> {
    let room = width.saturating_sub(min_now + 1);
    let budget = max_budget.min(room);
    let icon = notice.icon.for_mode(unicode);
    let prefix = if icon.is_empty() {
        0
    } else {
        icon.chars().count() + 1
    };
    if budget < prefix + MIN_NOTICE_BODY {
        return None;
    }
    let body = clip(&notice.text(), budget - prefix);
    if icon.is_empty() {
        Some(body)
    } else {
        Some(format!("{icon} {body}"))
    }
}

/// How an event is drawn: a refusal in the Error token, anything else in the Success token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tone {
    Success,
    Error,
}

const REFUSALS: [&str; 17] = [
    NO_TARGETS,
    NOTHING_TO_UNDO,
    NOTHING_TO_REDO,
    NO_HINT,
    UNDO_OFF,
    QUICK_OFF,
    NOT_POSSIBLE,
    WASTE_QUICK_OFF,
    NO_WASTE_CARD,
    WASTE_TARGET_REJECTS,
    ZOOM_LARGEST,
    ZOOM_SMALLEST,
    super::winnable::NO_CHECK,
    "board.status.winnable_deal_no",
    "board.status.winnable_deal_unknown",
    "board.status.winnable_here_no",
    "board.status.winnable_here_unknown",
];

/// The tone of the event with the localization key `key`.
pub(super) fn tone_of(key: &str) -> Tone {
    if key.starts_with("board.error.") || REFUSALS.contains(&key) {
        Tone::Error
    } else {
        Tone::Success
    }
}

impl BoardScreen {
    /// The last event, if there is one: the text of the copy result or of the status message, with
    /// its tone. Short on purpose, it shares the `Now:` row.
    pub(super) fn event(&self) -> Option<(String, Tone)> {
        match self.copy_note {
            Some((seed, true)) => Some((
                tf("board.status.seed_copied", &[("seed", &seed.to_string())]),
                Tone::Success,
            )),
            Some((_, false)) => {
                Some((t("board.status.seed_copy_failed").into_owned(), Tone::Error))
            }
            None => self.status.map(|key| (t(key).into_owned(), tone_of(key))),
        }
    }

    /// Puts the full-screen hint, the localization key of a sentence naming the terminal's own
    /// key, in the event slot until the next action.
    pub fn announce_full_screen_hint(&mut self, key: &'static str) {
        self.status = Some(key);
    }

    /// Records the event of the last action, unless the board already says why it stopped.
    pub(super) fn announce_event(&mut self, key: &'static str) {
        if self.status.is_none() {
            self.status = Some(key);
        }
    }
}
