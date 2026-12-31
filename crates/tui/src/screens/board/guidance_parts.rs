//! The building blocks of board guidance: `Part`, `Guidance`, the fixed tail, and the closed
//! states (won, no win, stuck).

use oxysol_core::Session;

use crate::action::{Action, BoardCommand, BoardInput, Nav};
use crate::board_entries::{
    HELP_KEY, HINT_KEY, MOVES_KEY, NEW_GAME_KEY, OPTIONS_KEY, PAUSE_KEY, RESTART_KEY, RUN_KEY,
    UNDO_KEY, priority,
};
use crate::i18n::{t, tf};
use crate::input::primary_key;
use crate::text::{clip, width as text_width};
use crate::widgets::footer::Segment;

/// Separator between facts on the header row and between segments of the `Do:` row.
pub(super) const SEPARATOR_KEY: &str = "board.action.separator";
const DO_TEMPLATE_KEY: &str = "board.action.possible";
const STUCK_KEY: &str = "board.action.stuck";

/// One thing the player can do, as a short text with its key; the parts with the lowest
/// `drop_order` are kept when the line is too wide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Part {
    pub text: String,
    pub drop_order: u8,
    /// The action this part runs when clicked; `None` for display-only parts like `Arrows: move`.
    pub action: Option<Action>,
}

/// The moment on the board: what is in progress, what can be done, and which actions work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Guidance {
    pub now: String,
    /// Shorter wordings of `now`, longest first, for when the row is narrow.
    pub shorter: Vec<String>,
    pub possible: Vec<Part>,
    /// Parts after the possible ones: restart, options, the key list and the way out. They are
    /// dropped by `drop_order` like the others.
    pub tail: Vec<Part>,
    pub usable: Vec<BoardInput>,
}

pub(super) const ALWAYS: [BoardInput; 15] = [
    BoardInput::Nav(Nav::Up),
    BoardInput::Nav(Nav::Down),
    BoardInput::Nav(Nav::Left),
    BoardInput::Nav(Nav::Right),
    BoardInput::Nav(Nav::Help),
    BoardInput::Nav(Nav::Rules),
    BoardInput::Command(BoardCommand::Guide),
    BoardInput::Command(BoardCommand::Moves),
    BoardInput::Command(BoardCommand::Options),
    BoardInput::Command(BoardCommand::Export),
    BoardInput::Command(BoardCommand::Restart),
    BoardInput::Command(BoardCommand::NewGame),
    BoardInput::Command(BoardCommand::Pause),
    BoardInput::Command(BoardCommand::Menu),
    BoardInput::Nav(Nav::Quit),
];

/// Builds a clickable `Do:` segment for `action` from its localized template.
pub(super) fn part(action: impl Into<Action> + Copy, key: &str, drop_order: u8) -> Part {
    let action = action.into();
    let name = primary_key(action).unwrap_or_default();
    Part {
        text: tf(key, &[("key", &name)]),
        drop_order,
        action: Some(action),
    }
}

/// Builds a display-only `Do:` segment from its localized key.
pub(super) fn plain(key: &str, drop_order: u8) -> Part {
    Part {
        text: t(key).into_owned(),
        drop_order,
        action: None,
    }
}

/// Builds the `Do:` segment for changing the run depth.
pub(super) fn run_part(drop_order: u8) -> Part {
    let keys = [BoardCommand::RunMore, BoardCommand::RunLess]
        .into_iter()
        .filter_map(primary_key)
        .collect::<Vec<_>>()
        .join("/");
    Part {
        text: tf(RUN_KEY, &[("keys", &keys)]),
        drop_order,
        action: None,
    }
}

fn do_row_fits(parts: &[(usize, &Part)], width: usize) -> bool {
    let texts: Vec<&str> = parts.iter().map(|(_, part)| part.text.as_str()).collect();
    let text = texts.join(&t(SEPARATOR_KEY));
    text_width(&tf(DO_TEMPLATE_KEY, &[("text", &text)])) <= width
}

pub(super) const NOW_KEY: &str = "board.action.now";

impl Guidance {
    /// The `Now:` row text for `width` columns: the first wording that fits, else the shortest one
    /// cut to `width`.
    pub(super) fn now_line(&self, width: usize) -> String {
        let lines: Vec<String> = std::iter::once(&self.now)
            .chain(&self.shorter)
            .map(|text| tf(NOW_KEY, &[("text", text)]))
            .collect();
        let fitting = lines.iter().find(|line| text_width(line) <= width);
        match (fitting, lines.last()) {
            (Some(line), _) | (None, Some(line)) => clip(line, width),
            (None, None) => String::new(),
        }
    }

    /// The `Do:` row as segments: the prefix, the parts that fit `width` columns (lowest
    /// `drop_order` first, including tail parts) with their separators, and the suffix.
    /// Parts with an action are buttons.
    pub(super) fn do_segments(&self, width: usize) -> Vec<Segment> {
        let template = t(DO_TEMPLATE_KEY);
        let (before, after) = template.split_once("{text}").unwrap_or(("", ""));
        let separator = t(SEPARATOR_KEY);
        let mut segments = vec![Segment::plain(before)];
        for (index, part) in self.visible_parts(width).iter().enumerate() {
            if index > 0 {
                segments.push(Segment::plain(separator.as_ref()));
            }
            segments.push(match part.action {
                Some(action) => Segment::button(action, part.text.as_str()),
                None => Segment::plain(part.text.as_str()),
            });
        }
        segments.push(Segment::plain(after));
        segments
    }

    /// The parts that fit `width` columns together, in the order of the row. They are chosen by
    /// `drop_order`: a wide part that does not fit leaves its place to the next ones that do.
    fn visible_parts(&self, width: usize) -> Vec<&Part> {
        let mut candidates: Vec<(usize, &Part)> =
            self.possible.iter().chain(&self.tail).enumerate().collect();
        candidates.sort_by_key(|(_, part)| part.drop_order);
        let mut kept: Vec<(usize, &Part)> = Vec::new();
        for (position, part) in candidates {
            let place = kept.partition_point(|(other, _)| *other < position);
            kept.insert(place, (position, part));
            if !do_row_fits(&kept, width) {
                kept.remove(place);
            }
        }
        kept.into_iter().map(|(_, part)| part).collect()
    }

    /// Guidance for a board that cannot go on: Undo, when it can run, and a new game are the ways
    /// out that stay in the row however narrow it is.
    fn ended(now_key: &str, can_undo: bool) -> Self {
        let mut possible = Vec::new();
        let mut usable = Vec::new();
        if can_undo {
            possible.push(part(BoardCommand::Undo, UNDO_KEY, priority::UNDO_ENDED));
            usable.push(BoardInput::Command(BoardCommand::Undo));
        }
        possible.push(part(BoardCommand::NewGame, NEW_GAME_KEY, priority::PRIMARY));
        possible.push(part(
            BoardCommand::Restart,
            RESTART_KEY,
            priority::RESTART_ENDED,
        ));
        let mut guidance = Self::closed(now_key, possible, usable);
        guidance
            .tail
            .retain(|part| part.action != Some(Action::Board(BoardCommand::Restart)));
        guidance
    }

    fn closed(now_key: &str, possible: Vec<Part>, mut usable: Vec<BoardInput>) -> Self {
        usable.extend(ALWAYS);
        Self {
            now: t(now_key).into_owned(),
            shorter: Vec::new(),
            possible,
            tail: tail(true),
            usable,
        }
    }
}

/// The parts that end every `Do:` row: restart (unless moved to `possible` on a board that cannot
/// go on), options, pause and moves, the key list, and unless Esc is taken by a pick, the way to
/// the menu, which is kept longest of the tail.
pub(super) fn tail(with_menu: bool) -> Vec<Part> {
    let mut parts = vec![
        part(BoardCommand::Restart, RESTART_KEY, priority::RESTART),
        part(BoardCommand::Options, OPTIONS_KEY, priority::OPTIONS),
        part(BoardCommand::Pause, PAUSE_KEY, priority::PAUSE),
        part(BoardCommand::Moves, MOVES_KEY, priority::MOVES),
        part(Nav::Help, HELP_KEY, priority::HELP),
    ];
    if with_menu {
        parts.push(part(Nav::Back, "board.action.menu", priority::MENU));
    }
    parts
}

/// Guidance for a won board.
pub(super) fn won() -> Guidance {
    Guidance::closed(
        "board.action.won",
        vec![part(BoardCommand::NewGame, NEW_GAME_KEY, priority::PRIMARY)],
        Vec::new(),
    )
}

/// Guidance for a board whose position is known to have no winning move left.
pub(super) fn no_win(session: &Session, undo_allowed: bool) -> Guidance {
    Guidance::ended(
        crate::widgets::overlay::NO_WIN_TITLE_KEY,
        undo_allowed && session.can_undo(),
    )
}

/// Guidance for a stuck board without legal moves.
pub(super) fn stuck(session: &Session, undo_allowed: bool, no_moves_dialog: bool) -> Guidance {
    let can_undo = undo_allowed && session.can_undo();
    if no_moves_dialog {
        return Guidance::ended(STUCK_KEY, can_undo);
    }
    let mut guidance = Guidance::ended("board.action.stuck_no_dialog", can_undo);
    guidance
        .possible
        .push(part(BoardCommand::Hint, HINT_KEY, priority::HINT));
    guidance
        .usable
        .push(BoardInput::Command(BoardCommand::Hint));
    guidance.shorter = vec![t(STUCK_KEY).into_owned()];
    guidance
}
