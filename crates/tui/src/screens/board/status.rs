//! Localized messages of the last event, shown at the right end of the `Now:` row, and what a
//! position shows.

use oxysol_core::{Move, PileSnapshot};

use super::BoardScreen;
use crate::announce::Look;
use crate::events::Notice;
use crate::i18n::{t, tf};
use crate::widgets::text::clip;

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

/// One status line: its text, its tone, and which end of it a row too narrow keeps. A file name
/// keeps its end, so the date, the time and the extension stay readable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Event {
    pub text: String,
    pub tone: Tone,
    pub from_end: bool,
}

impl Event {
    const fn new(text: String, tone: Tone) -> Self {
        Self {
            text,
            tone,
            from_end: false,
        }
    }

    /// Keeps the end of the text when the row is too narrow.
    const fn keeping_end(mut self, from_end: bool) -> Self {
        self.from_end = from_end;
        self
    }
}

/// How the last export ended, for the status line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ExportNote {
    /// The name of the file the export wrote.
    Saved(String),
    /// The export could not be written.
    Failed,
}

/// `text` cut to `width` cells, keeping its end; a cut text starts with an ellipsis. Unicode mode
/// spends one cell on `…`, ASCII three on `...`.
pub(super) fn clip_start(text: &str, width: usize, unicode: bool) -> String {
    let ellipsis = if unicode { "\u{2026}" } else { "..." };
    let total = text.chars().count();
    if total <= width {
        return text.to_owned();
    }
    let mark = ellipsis.chars().count();
    if width <= mark {
        return text.chars().skip(total - width).collect();
    }
    let tail: String = text.chars().skip(total - (width - mark)).collect();
    format!("{ellipsis}{tail}")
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
    /// The last event, if there is one: the text of the copy result, of the export result or of the
    /// status message, with its tone. Short on purpose, it shares the `Now:` row.
    pub(super) fn event(&self) -> Option<Event> {
        if let Some((seed, copied)) = self.copy_note {
            let event = if copied {
                Event::new(
                    tf("board.status.seed_copied", &[("seed", &seed.to_string())]),
                    Tone::Success,
                )
            } else {
                Event::new(t("board.status.seed_copy_failed").into_owned(), Tone::Error)
            };
            return Some(event);
        }
        if let Some(note) = &self.export_note {
            return Some(match note {
                ExportNote::Saved(name) => Event::new(
                    tf("board.status.exported", &[("name", name.as_str())]),
                    Tone::Success,
                )
                .keeping_end(true),
                ExportNote::Failed => {
                    Event::new(t("board.status.export_failed").into_owned(), Tone::Error)
                }
            });
        }
        self.status
            .map(|key| Event::new(t(key).into_owned(), tone_of(key)))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_that_fits_is_kept_whole() {
        assert_eq!(clip_start("Saved a.json", 40, true), "Saved a.json");
        assert_eq!(clip_start("Saved a.json", 12, false), "Saved a.json");
    }

    #[test]
    fn a_long_name_keeps_its_tail_with_one_cell_of_ellipsis_in_unicode() {
        let text = "Saved scorpion_three_blind_mice-20261212-101530.json";
        let cut = clip_start(text, 40, true);
        assert_eq!(cut.chars().count(), 40);
        assert!(cut.starts_with('…'), "{cut}");
        assert!(cut.ends_with("20261212-101530.json"), "{cut}");
        assert!(cut.contains("three_blind_mice"), "{cut}");
    }

    #[test]
    fn a_long_name_keeps_its_tail_with_three_dots_in_ascii() {
        let text = "Saved scorpion_three_blind_mice-20261212-101530.json";
        let cut = clip_start(text, 40, false);
        assert_eq!(cut.chars().count(), 40);
        assert!(cut.starts_with("..."), "{cut}");
        assert!(cut.ends_with("20261212-101530.json"), "{cut}");
    }

    #[test]
    fn a_width_smaller_than_the_ellipsis_keeps_the_last_cells_without_one() {
        assert_eq!(clip_start("abcdefgh", 2, false), "gh");
        assert_eq!(clip_start("abcdefgh", 1, true), "h");
    }
}
