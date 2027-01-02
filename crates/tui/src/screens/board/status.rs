//! Localized messages of the last event, shown at the right end of the `Now:` row, and what a
//! position shows.

use oxysol_core::{Move, PileSnapshot, StockKind, Variant};

use super::BoardScreen;
use super::win_told::WinNote;
use super::winnable::{self, Question};
use crate::action::WorkCommand;
use crate::announce::Look;
use crate::clock::Instant;
use crate::dialog::DialogRequest;
use crate::effect::Effect;
use crate::events::Notice;
use crate::i18n::{t, tf};
use crate::input::primary_key;
use crate::solver::Proof;
use crate::text::{clip, width as text_width};
use crate::widgets::solver_work::{SolverWorkWidget, with_stop_hint};

pub(super) const NO_TARGETS: &str = "board.status.no_targets";
/// Pyramid / Thirteens: the chosen card is free, but no free card pairs with it.
pub(super) const NO_PARTNER: &str = "board.status.no_partner";
/// Same-rank grid games: the chosen card has no touching neighbour of the same rank.
pub(super) const NO_SAME_RANK_PARTNER: &str = "board.status.no_same_rank_partner";
/// Same-rank games without a grid: no other open card has the rank of the chosen one.
pub(super) const NO_OPEN_SAME_RANK: &str = "board.status.no_open_same_rank";
/// Thirteen grid games: the chosen card has no touching neighbour that makes thirteen with it.
pub(super) const NO_THIRTEEN_PARTNER: &str = "board.status.no_thirteen_partner";
/// Compacting grid games: no open gap can be closed or filled from the stock.
pub(super) const NO_GAPS: &str = "board.status.no_gaps";
pub(super) const GAPS_CLOSED: &str = "board.status.gaps_closed";
pub(super) const NOTHING_TO_UNDO: &str = "board.status.nothing_to_undo";
pub(super) const NOTHING_TO_REDO: &str = "board.status.nothing_to_redo";
pub(super) const NO_HINT: &str = "board.status.no_hint";
pub(super) const HINT_WRAPPED: &str = "board.status.hint_wrapped";
pub(super) const BEST_MOVE_HIDDEN: &str = "board.status.best_move_hidden";
pub(super) const BEST_MOVE_NOT_FOUND: &str = "board.status.best_move_not_found";
pub(super) const UNDO_OFF: &str = "board.status.undo_off";
pub(super) use crate::widgets::overlay::WON_NO_UNDO_KEY as WON_NO_UNDO;
pub(super) const QUICK_OFF: &str = "board.status.quick_off";
pub(super) const WASTE_QUICK_OFF: &str = "board.status.waste_quick_off";
pub(super) const NO_WASTE_CARD: &str = "board.status.no_waste_card";
pub(super) const WASTE_TARGET_REJECTS: &str = "board.status.waste_target_rejects";
pub(super) const SOLVED: &str = "board.status.solved";
pub(super) const MOVED: &str = "board.status.moved";
pub(super) const DEALT: &str = "board.status.dealt";
pub(super) const REDEALT: &str = "board.status.redealt";
pub(super) const REMOVED: &str = "board.status.removed";
pub(super) const UNDONE: &str = "board.status.undone";
pub(super) const REDONE: &str = "board.status.redone";
pub(crate) const RESUME_FAILED: &str = "common.error.resume";
pub(super) const RESTARTED: &str = "board.status.restarted";
pub(super) const FINISHING: &str = "board.status.finishing";
pub(super) const NO_FINISH: &str = "board.status.no_finish";
pub(super) const NOT_POSSIBLE: &str = "board.status.not_possible";
pub(super) const ZOOM_LARGEST: &str = "board.status.zoom_largest";
pub(super) const ZOOM_SMALLEST: &str = "board.status.zoom_smallest";
pub(super) const ZOOM_AUTO: &str = "board.status.zoom_auto";

/// Localization key of the event announced after a move was played.
pub(super) fn done_of(variant: Variant, mv: Move) -> &'static str {
    match mv {
        Move::Stock if variant.spec().stock == StockKind::RefillGrid => GAPS_CLOSED,
        Move::Stock => DEALT,
        Move::Redeal => REDEALT,
        Move::Transfer { .. } | Move::Extract { .. } => MOVED,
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
        text_width(icon) + 1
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
    pub shorter: Vec<String>,
    pub tone: Tone,
    pub from_end: bool,
    pub path: Option<std::ops::Range<usize>>,
    pub folder_text: Option<String>,
}

impl Event {
    const fn new(text: String, tone: Tone) -> Self {
        Self {
            text,
            shorter: Vec::new(),
            tone,
            from_end: false,
            path: None,
            folder_text: None,
        }
    }

    const fn detail(text: String, shorter: Vec<String>, tone: Tone) -> Self {
        Self {
            text,
            shorter,
            tone,
            from_end: false,
            path: None,
            folder_text: None,
        }
    }

    /// An event whose text names an exported path that a narrow row keeps visible with its folder.
    fn exported(
        text: String,
        path: std::ops::Range<usize>,
        folder_text: Option<String>,
        tone: Tone,
    ) -> Self {
        Self {
            text,
            shorter: Vec::new(),
            tone,
            from_end: true,
            path: Some(path),
            folder_text,
        }
    }
}

/// The last event of the board, the one thing the `Now:` row shows until the next action. One slot,
/// so its last writer wins by construction: a refusal, an answer of the solver or a hint replaces
/// what an earlier action put there, and the other way round.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum StatusNote {
    /// A message key of `board.status.*`.
    Message(&'static str),
    /// A move, undo or redo message with card and pile details, backed by its base status key.
    Detail {
        key: &'static str,
        text: String,
        shorter: Vec<String>,
    },
    /// How hard or how long the win is that the solver found.
    Win(WinNote),
    /// A game and seed copied to the clipboard, or a copy that failed.
    SeedCopy { deal: String, copied: bool },
    /// The name of the file an export wrote.
    Exported(String),
    /// An export that could not be written.
    ExportFailed,
}

impl StatusNote {
    /// The message key of a note that is a message or detail; `None` for the notes with a text of
    /// their own.
    pub(super) const fn status_key(&self) -> Option<&'static str> {
        match self {
            StatusNote::Message(key) | StatusNote::Detail { key, .. } => Some(*key),
            StatusNote::Win(_)
            | StatusNote::SeedCopy { .. }
            | StatusNote::Exported(_)
            | StatusNote::ExportFailed => None,
        }
    }
}

const REFUSALS: [&str; 28] = [
    NO_TARGETS,
    NO_PARTNER,
    NO_SAME_RANK_PARTNER,
    NO_OPEN_SAME_RANK,
    NO_THIRTEEN_PARTNER,
    NO_GAPS,
    NOTHING_TO_UNDO,
    NOTHING_TO_REDO,
    NO_HINT,
    BEST_MOVE_NOT_FOUND,
    UNDO_OFF,
    WON_NO_UNDO,
    QUICK_OFF,
    NOT_POSSIBLE,
    NO_FINISH,
    WASTE_QUICK_OFF,
    NO_WASTE_CARD,
    WASTE_TARGET_REJECTS,
    ZOOM_LARGEST,
    ZOOM_SMALLEST,
    winnable::NO_CHECK,
    winnable::BEST_MOVE_OFF,
    winnable::BEST_MOVE_UNAVAILABLE,
    winnable::answer_key(Question::Deal, Proof::Unwinnable),
    winnable::answer_key(Question::Deal, Proof::Unknown),
    winnable::answer_key(Question::Here, Proof::Unwinnable),
    winnable::answer_key(Question::Here, Proof::Unknown),
    RESUME_FAILED,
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
    /// The last event, if there is one: its text and tone. Short on purpose, it shares the `Now:`
    /// row.
    pub(super) fn event(&self, now: Instant) -> Option<Event> {
        Some(match self.status.as_ref()? {
            StatusNote::Message(key)
                if *key == winnable::ASKED || *key == winnable::BEST_MOVE_ASKED =>
            {
                let seconds = self.here_seconds(now).or_else(|| self.deal_seconds(now));
                let label = if seconds.is_some() {
                    winnable::ANSWER_CHECKING_KEY
                } else {
                    key
                };
                let text = SolverWorkWidget::new(self.work_frame, self.drawn.reduced_motion, label)
                    .text(self.drawn.unicode);
                let key_name = primary_key(WorkCommand::Stop).unwrap_or_default();
                let text = with_stop_hint(text, winnable::WORK_STOP_KEY, seconds, &key_name);
                Event::new(text, tone_of(key))
            }
            StatusNote::Message(key) => Event::new(t(key).into_owned(), tone_of(key)),
            StatusNote::Detail { key, text, shorter } => {
                Event::detail(text.clone(), shorter.clone(), tone_of(key))
            }
            StatusNote::Win(note) => Event::new(note.text(), Tone::Success),
            StatusNote::SeedCopy { deal, copied: true } => Event::new(
                tf("board.status.seed_copied", &[("deal", deal.as_str())]),
                Tone::Success,
            ),
            StatusNote::SeedCopy { copied: false, .. } => {
                Event::new(t("board.status.seed_copy_failed").into_owned(), Tone::Error)
            }
            StatusNote::Exported(path) => {
                let text = tf("board.status.exported", &[("path", path.as_str())]);
                let start = text.find(path.as_str()).unwrap_or(text.len());
                let folder = path.rsplit_once('/').map(|(folder, _)| folder);
                let folder_text =
                    folder.map(|folder| tf("board.status.exported_folder", &[("folder", folder)]));
                Event::exported(text, start..start + path.len(), folder_text, Tone::Success)
            }
            StatusNote::ExportFailed => {
                Event::new(t("board.status.export_failed").into_owned(), Tone::Error)
            }
        })
    }

    /// Records a message key as the last event, replacing whatever was there.
    pub(super) fn set_message(&mut self, key: &'static str) {
        self.status = Some(StatusNote::Message(key));
    }

    /// Puts the full-screen hint, the localization key of a sentence naming the terminal's own
    /// key, in the event slot until the next action.
    pub fn announce_full_screen_hint(&mut self, key: &'static str) {
        self.set_message(key);
    }

    /// Records the event of the last action, unless the board already says why it stopped.
    /// A won game records none: the win dialog and the achievement notices take the slot.
    pub(super) fn announce_event(&mut self, key: &'static str) {
        self.announce_note(StatusNote::Message(key));
    }

    /// Records a status note, unless the board already says why it stopped or the game is won.
    pub(super) fn announce_note(&mut self, note: StatusNote) {
        if self.status.is_none() && !self.is_won() {
            self.status = Some(note);
        }
    }

    /// Announces `note` for the change that led to `effect`, unless it opened the dead-end window.
    pub(super) fn announce_change_note(&mut self, effect: &Effect, note: StatusNote) {
        if !matches!(effect, Effect::Open(DialogRequest::NoMoves { .. })) {
            self.announce_note(note);
        }
    }
}
