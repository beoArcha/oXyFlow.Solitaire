//! The building blocks of board guidance: `Part`, `Guidance`, the fixed tail, and the closed
//! states (won, no win, stuck).

use oxysol_core::Session;

use super::priority;
use crate::action::{Action, BoardCommand, BoardInput, Nav};
use crate::i18n::{t, tf};
use crate::input::primary_key;
use crate::widgets::footer::Segment;
use crate::widgets::text::clip;

/// Separator between facts on the header row and between segments of the `Do:` row.
pub(super) const SEPARATOR_KEY: &str = "board.action.separator";
pub(super) const NEW_GAME_KEY: &str = "board.action.new_game";
pub(super) const RESTART_KEY: &str = "board.action.restart";
pub(super) const UNDO_KEY: &str = "board.action.undo";
pub(super) const HINT_KEY: &str = "board.action.hint";
pub(super) const OPTIONS_KEY: &str = "board.action.options";
pub(super) const PAUSE_KEY: &str = "board.action.pause";
pub(super) const MOVES_KEY: &str = "board.action.moves";
pub(super) const HELP_KEY: &str = "board.action.help";
pub(super) const MOVE_KEY: &str = "board.action.move";
pub(super) const RUN_KEY: &str = "board.action.run";
const DO_TEMPLATE_KEY: &str = "board.action.possible";
const STUCK_KEY: &str = "board.action.stuck";

/// One thing the player can do, as a short text with its key; the part with the highest
/// `drop_order` goes first when the line is too wide.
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

fn join(parts: &[Part]) -> String {
    parts
        .iter()
        .map(|part| part.text.as_str())
        .collect::<Vec<_>>()
        .join(&t(SEPARATOR_KEY))
}

impl Guidance {
    /// The `Now:` row text for `width` columns: the first wording that fits, else the shortest one
    /// cut to `width`.
    pub(super) fn now_line(&self, width: usize) -> String {
        let lines: Vec<String> = std::iter::once(&self.now)
            .chain(&self.shorter)
            .map(|text| tf("board.action.now", &[("text", text)]))
            .collect();
        let fitting = lines.iter().find(|line| line.chars().count() <= width);
        match (fitting, lines.last()) {
            (Some(line), _) | (None, Some(line)) => clip(line, width),
            (None, None) => String::new(),
        }
    }

    /// The `Do:` row as segments: the prefix, the parts that fit `width` columns (highest
    /// `drop_order` dropped first, including tail parts) with their separators, and the suffix.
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

    fn visible_parts(&self, width: usize) -> Vec<Part> {
        let mut parts = self.possible.clone();
        parts.extend(self.tail.iter().cloned());
        while !self.do_row_fits(&parts, width) {
            let Some(index) = parts
                .iter()
                .enumerate()
                .max_by_key(|(_, part)| part.drop_order)
                .map(|(index, _)| index)
            else {
                break;
            };
            parts.remove(index);
        }
        parts
    }

    fn do_row_fits(&self, parts: &[Part], width: usize) -> bool {
        tf(DO_TEMPLATE_KEY, &[("text", &join(parts))])
            .chars()
            .count()
            <= width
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

/// The parts that end every `Do:` row: restart (unless moved to `possible` on a known loss),
/// options, pause and moves, the key list, and unless Esc is taken by a pick, the way to the menu,
/// which is kept longest of the tail.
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
    let mut possible = Vec::new();
    let mut usable = Vec::new();
    if undo_allowed && session.can_undo() {
        possible.push(part(BoardCommand::Undo, UNDO_KEY, priority::PRIMARY));
        usable.push(BoardInput::Command(BoardCommand::Undo));
    }
    possible.push(part(BoardCommand::NewGame, NEW_GAME_KEY, priority::PRIMARY));
    possible.push(part(BoardCommand::Restart, RESTART_KEY, priority::PRIMARY));
    let mut guidance = Guidance::closed("board.no_win.title", possible, usable);
    guidance
        .tail
        .retain(|part| part.action != Some(Action::Board(BoardCommand::Restart)));
    guidance
}

/// Guidance for a stuck board without legal moves.
pub(super) fn stuck(session: &Session, undo_allowed: bool, no_moves_dialog: bool) -> Guidance {
    let mut possible = Vec::new();
    let mut usable = Vec::new();
    if undo_allowed && session.can_undo() {
        possible.push(part(BoardCommand::Undo, UNDO_KEY, priority::UNDO));
        usable.push(BoardInput::Command(BoardCommand::Undo));
    }
    if !no_moves_dialog {
        possible.push(part(BoardCommand::Hint, HINT_KEY, priority::HINT));
        usable.push(BoardInput::Command(BoardCommand::Hint));
    }
    possible.push(part(BoardCommand::NewGame, NEW_GAME_KEY, priority::PRIMARY));
    let now_key = if no_moves_dialog {
        STUCK_KEY
    } else {
        "board.action.stuck_no_dialog"
    };
    let mut guidance = Guidance::closed(now_key, possible, usable);
    if !no_moves_dialog {
        guidance.shorter = vec![t(STUCK_KEY).into_owned()];
    }
    guidance
}
