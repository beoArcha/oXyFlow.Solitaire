//! What the board tells about a win the solver found: how hard it is and how long it is. The level
//! of the deal is that of the whole game, the level of the position that of the rest of it, so each
//! has words of its own.

use oxysol_core::curated::Difficulty;

use super::BoardScreen;
use super::status::StatusNote;
use super::winnable::Question;
use crate::i18n::{t, tf};
use crate::solver::Win;

/// The moves of a win are told in steps of this many: the solver does not look for the shortest win,
/// so an exact number would claim too much.
const LENGTH_STEP: usize = 5;

/// Which half of what is known about a win the status line tells; it has no room for both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum WinPart {
    Level,
    Length,
}

/// A win as the status line tells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct WinNote {
    pub question: Question,
    pub part: WinPart,
    pub win: Win,
}

const fn level_key(question: Question, level: Option<Difficulty>) -> &'static str {
    match (question, level) {
        (Question::Deal, None) => "board.level.not_rated",
        (Question::Deal, Some(Difficulty::VeryEasy)) => "board.level.very_easy",
        (Question::Deal, Some(Difficulty::Easy)) => "board.level.easy",
        (Question::Deal, Some(Difficulty::Medium)) => "board.level.medium",
        (Question::Deal, Some(Difficulty::Hard)) => "board.level.hard",
        (Question::Deal, Some(Difficulty::VeryHard)) => "board.level.very_hard",
        (Question::Here, None) => "board.level_rest.not_rated",
        (Question::Here, Some(Difficulty::VeryEasy)) => "board.level_rest.very_easy",
        (Question::Here, Some(Difficulty::Easy)) => "board.level_rest.easy",
        (Question::Here, Some(Difficulty::Medium)) => "board.level_rest.medium",
        (Question::Here, Some(Difficulty::Hard)) => "board.level_rest.hard",
        (Question::Here, Some(Difficulty::VeryHard)) => "board.level_rest.very_hard",
    }
}

/// The words for the level of `win`, or that the rules in play are not rated.
pub(super) fn level_text(question: Question, win: Win) -> String {
    t(level_key(question, win.level)).into_owned()
}

fn about(length: usize) -> String {
    let steps = (length + LENGTH_STEP / 2) / LENGTH_STEP;
    (steps.max(1) * LENGTH_STEP).to_string()
}

impl WinNote {
    /// The text of the status line.
    pub(super) fn text(&self) -> String {
        let level = level_text(self.question, self.win);
        let moves = about(self.win.length);
        match (self.question, self.part) {
            (Question::Deal, WinPart::Level) => {
                tf("board.status.winnable_deal_level", &[("level", &level)])
            }
            (Question::Here, WinPart::Level) => {
                tf("board.status.winnable_here_level", &[("level", &level)])
            }
            (Question::Deal, WinPart::Length) => {
                tf("board.status.winnable_deal_length", &[("moves", &moves)])
            }
            (Question::Here, WinPart::Length) => {
                tf("board.status.winnable_here_length", &[("moves", &moves)])
            }
        }
    }
}

impl BoardScreen {
    /// What is told about the win from the deal or from the position, when there is one.
    pub fn win(&self, question: Question) -> Option<Win> {
        match question {
            Question::Deal => self.deal_win,
            Question::Here => self.here_win,
        }
    }

    /// Tells the board about the win from the deal or from the position.
    pub fn set_win(&mut self, question: Question, win: Option<Win>) {
        match question {
            Question::Deal => self.deal_win = win,
            Question::Here => self.here_win = win,
        }
    }

    /// Puts in the status line what the facts do not say about a new win: its level when they have
    /// no room for the answer, its length otherwise.
    pub(super) fn announce_win(&mut self, question: Question, win: Win, in_facts: bool) {
        let part = if in_facts {
            WinPart::Length
        } else {
            WinPart::Level
        };
        self.tell_win(question, part, win);
    }

    /// Tells the length of a win, or its level when the length was told last.
    pub(super) fn repeat_win(&mut self, question: Question, win: Win) {
        let part = if self.win_told == Some((question, WinPart::Length)) {
            WinPart::Level
        } else {
            WinPart::Length
        };
        self.tell_win(question, part, win);
    }

    fn tell_win(&mut self, question: Question, part: WinPart, win: Win) {
        self.win_told = Some((question, part));
        self.status = Some(StatusNote::Win(WinNote {
            question,
            part,
            win,
        }));
    }

    /// Everything known about the wins from the deal and from the position, for the guide window.
    pub(super) fn win_lines(&self) -> Vec<String> {
        [
            (Question::Deal, "board.guide.win_deal"),
            (Question::Here, "board.guide.win_here"),
        ]
        .into_iter()
        .filter_map(|(question, key)| {
            let win = self.win(question)?;
            let level = level_text(question, win);
            Some(tf(key, &[("level", &level), ("moves", &about(win.length))]))
        })
        .collect()
    }
}
