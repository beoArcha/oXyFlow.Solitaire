//! The winnable check on the board: the key `w` and its refusal, the answers the facts show and
//! the status line that tells an answer when the facts have no room for it. The questions are
//! asked and answered by the application; the board only shows what it is told.

use super::BoardScreen;
use super::header::Answers;
use super::win_told::level_text;
use crate::action::WorkCommand;
use crate::audio::SoundCue;
use crate::clock::Instant;
use crate::effect::Effect;
use crate::glyphs::Glyphs;
use crate::i18n::tf;
use crate::input::primary_key;
use crate::solver::{DealCheck, Proof, Win, solver_covers};
use crate::widgets::solver_work::{SolverWorkWidget, with_stop_hint};

pub(crate) const NO_CHECK: &str = "board.status.winnable_off";
pub(super) const ANSWER_CHECKING_KEY: &str = "board.header.answer_checking";
pub(super) const WORK_STOP_KEY: &str = "board.header.work_stop";
pub(super) const ASKED: &str = "board.status.winnable_asked";
pub(super) const BEST_MOVE_ASKED: &str = "board.status.best_move_asked";
pub(super) const BEST_MOVE_OFF: &str = "board.status.best_move_off";
pub(super) const BEST_MOVE_UNAVAILABLE: &str = "board.status.best_move_unavailable";

/// Which work line of the board a click asked to stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkTarget {
    /// The chosen-deal check ("This deal").
    Deal,
    /// The in-play position check ("From here").
    Here,
}

/// What an answer is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Question {
    /// Whether the deal can be won from its start.
    Deal,
    /// Whether the game can still be won from the position now.
    Here,
}

/// Localization key of the status line text of an answer.
pub(super) const fn answer_key(question: Question, proof: Proof) -> &'static str {
    match (question, proof) {
        (Question::Deal, Proof::Winnable) => "board.status.winnable_deal_yes",
        (Question::Deal, Proof::Unwinnable) => "board.status.winnable_deal_no",
        (Question::Deal, Proof::Unknown) => "board.status.winnable_deal_unknown",
        (Question::Here, Proof::Winnable) => "board.status.winnable_here_yes",
        (Question::Here, Proof::Unwinnable) => "board.status.winnable_here_no",
        (Question::Here, Proof::Unknown) => "board.status.winnable_here_unknown",
    }
}

const fn fact_key(question: Question) -> &'static str {
    match question {
        Question::Deal => "board.header.deal",
        Question::Here => "board.header.here",
    }
}

const fn word_key(proof: Proof) -> &'static str {
    match proof {
        Proof::Winnable => "board.header.answer_yes",
        Proof::Unwinnable => "board.header.answer_no",
        Proof::Unknown => "board.header.answer_unknown",
    }
}

/// How much an answer says about a win.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Detail {
    /// That it is one, and its level.
    Full,
    /// Its level alone beside the sign, for a place without room for more.
    LevelOnly,
}

fn known(
    question: Question,
    proof: Proof,
    win: Option<Win>,
    detail: Detail,
    glyphs: &Glyphs,
) -> String {
    let sign = glyphs.proof_mark(Some(proof));
    match win.filter(|_| proof == Proof::Winnable) {
        None => tf(word_key(proof), &[("sign", sign)]),
        Some(win) => {
            let level = level_text(question, win);
            match detail {
                Detail::Full => tf(
                    "board.header.answer_yes_level",
                    &[("sign", sign), ("level", &level)],
                ),
                Detail::LevelOnly => format!("{sign} {level}"),
            }
        }
    }
}

/// The fact about one question: a sign and a word with the level of a win, or the solver work
/// widget while it works.
fn fact(
    question: Question,
    (check, win): (DealCheck, Option<Win>),
    detail: Detail,
    glyphs: &Glyphs,
    reduced_motion: bool,
    frame: usize,
    seconds: Option<u64>,
) -> Option<String> {
    let answer = match check {
        DealCheck::Unchecked => return None,
        DealCheck::Checking => {
            let text = SolverWorkWidget::new(frame, reduced_motion, ANSWER_CHECKING_KEY)
                .text(glyphs.unicode);
            let key = primary_key(WorkCommand::Stop).unwrap_or_default();
            with_stop_hint(text, WORK_STOP_KEY, seconds, &key)
        }
        DealCheck::Known(proof) => known(question, proof, win, detail, glyphs),
    };
    Some(tf(fact_key(question), &[("answer", &answer)]))
}

impl BoardScreen {
    /// Whether the solver can answer for the running game: it covers the variant and its rules,
    /// and the game is not won yet.
    pub(crate) fn winnable_available(&self) -> bool {
        self.session.as_ref().is_some_and(|session| {
            !session.game().is_won() && solver_covers(session.variant(), session.options())
        })
    }

    /// Whether the best-move action is available now: its switch is on and the solver covers the
    /// running game.
    pub(crate) fn best_move_available(&self) -> bool {
        self.drawn.aids.best_move && self.winnable_available()
    }

    /// The key `b`, a click on its entry or its button: checks the switch and solver coverage, then
    /// asks the application to find or reuse the best move.
    pub(super) fn best_move(&mut self) -> Effect {
        if !self.drawn.aids.best_move {
            self.refuse_best_move_off();
            return Effect::None;
        }
        if !self.winnable_available() {
            self.refuse_best_move_unavailable();
            return Effect::None;
        }
        Effect::BestMove
    }

    pub(crate) fn refuse_best_move_off(&mut self) {
        self.set_message(BEST_MOVE_OFF);
        self.cue(SoundCue::Illegal);
    }

    pub(crate) fn refuse_best_move_unavailable(&mut self) {
        self.set_message(BEST_MOVE_UNAVAILABLE);
        self.cue(SoundCue::Illegal);
    }

    /// The key `w`, a click on its entry or its button: the application asks both questions, or
    /// the status line says why it cannot.
    pub(super) fn winnable(&mut self) -> Effect {
        if self.winnable_available() {
            return Effect::Winnable;
        }
        self.set_message(NO_CHECK);
        self.cue(SoundCue::Illegal);
        Effect::None
    }

    /// The texts of the two facts about winnability.
    pub(super) fn answers(&self, glyphs: &Glyphs, now: Instant) -> Answers {
        self.answers_in(Detail::Full, glyphs, now)
    }

    /// The two facts with the level of a win but without the word for it, which the sign says too.
    pub(super) fn short_answers(&self, glyphs: &Glyphs, now: Instant) -> Answers {
        self.answers_in(Detail::LevelOnly, glyphs, now)
    }

    fn answers_in(&self, detail: Detail, glyphs: &Glyphs, now: Instant) -> Answers {
        let (reduced_motion, frame) = (self.drawn.reduced_motion, self.work_frame);
        Answers {
            deal: fact(
                Question::Deal,
                (self.deal, self.deal_win),
                detail,
                glyphs,
                reduced_motion,
                frame,
                self.deal_seconds(now),
            ),
            here: fact(
                Question::Here,
                (self.here, self.here_win),
                detail,
                glyphs,
                reduced_motion,
                frame,
                self.here_seconds(now),
            ),
        }
    }

    /// Whole seconds the chosen-deal check has worked at `now`, once the stop hint is due.
    pub(super) fn deal_seconds(&self, now: Instant) -> Option<u64> {
        if self.deal != DealCheck::Checking {
            return None;
        }
        let started = self.deal_started.or(self.work_started)?;
        SolverWorkWidget::stop_seconds(now, started)
    }

    /// Whole seconds the position check has worked at `now`, once the stop hint is due.
    pub(super) fn here_seconds(&self, now: Instant) -> Option<u64> {
        if self.here != DealCheck::Checking {
            return None;
        }
        let started = self
            .here_started
            .or(self.deal_started)
            .or(self.work_started)?;
        SolverWorkWidget::stop_seconds(now, started)
    }

    /// Keeps the solver work animation at `now`: starts it when a check is shown and stops it when
    /// no check is shown.
    pub(super) fn sync_work_clock(&mut self, now: Instant) {
        self.work_now = now;
        if !self.checking() {
            self.work_started = None;
            self.work_frame = 0;
            return;
        }
        if self.deal == DealCheck::Checking {
            self.deal_started.get_or_insert(now);
        }
        if self.here == DealCheck::Checking {
            self.here_started.get_or_insert(now);
        }
        let started = *self.work_started.get_or_insert(now);
        self.work_frame = SolverWorkWidget::frame_at(now, started);
    }

    /// What the facts say about the position: `Unchecked` while nobody asked.
    pub fn here(&self) -> DealCheck {
        self.here
    }

    /// Tells the facts what is known about the position; what was told about an earlier win is
    /// forgotten.
    pub fn set_here(&mut self, here: DealCheck) {
        self.here = here;
        self.here_win = None;
        if here != DealCheck::Checking {
            self.here_started = None;
        }
    }

    /// Whether the deal check or the position check is currently running.
    pub(super) fn checking(&self) -> bool {
        [self.deal, self.here].contains(&DealCheck::Checking)
    }

    /// Whether the facts show `text` now: in the `Game` box of the side panel, or in the header
    /// row when the width of the screen leaves room for it.
    fn fact_visible(&self, text: &str, now: Instant, glyphs: &Glyphs) -> bool {
        let chrome = self.chrome();
        match (chrome.guide, chrome.header) {
            (Some(_), _) => true,
            (None, Some(header)) => self
                .facts(now, glyphs)
                .is_some_and(|facts| facts.shows(usize::from(header.width), text)),
            (None, None) => false,
        }
    }

    /// Puts the status line to work for an answer that has just arrived: for a win with a level
    /// always, because the facts leave its length out, and for any other answer only when the facts
    /// have no room for it, so the answer is told once and never lost.
    pub fn announce_answer(
        &mut self,
        question: Question,
        proof: Proof,
        now: Instant,
        glyphs: &Glyphs,
    ) {
        let check = DealCheck::Known(proof);
        let win = self.win(question).filter(|_| proof == Proof::Winnable);
        let shown = fact(
            question,
            (check, win),
            Detail::Full,
            glyphs,
            self.drawn.reduced_motion,
            self.work_frame,
            None,
        )
        .is_some_and(|text| self.fact_visible(&text, now, glyphs));
        if let Some(win) = win {
            self.announce_win(question, win, shown);
        } else if !shown {
            self.set_message(answer_key(question, proof));
        } else if matches!(
            self.status,
            Some(super::status::StatusNote::Message(ASKED | BEST_MOVE_ASKED))
        ) && !self.checking()
        {
            self.status = None;
        }
    }

    /// Puts "checking" in the status line when `w` was pressed and the facts cannot show it.
    pub fn announce_asked(&mut self, now: Instant, glyphs: &Glyphs) {
        let sample = fact(
            Question::Here,
            (DealCheck::Checking, None),
            Detail::Full,
            glyphs,
            self.drawn.reduced_motion,
            self.work_frame,
            self.here_seconds(now).or(Some(1)),
        );
        if !sample.is_some_and(|text| self.fact_visible(&text, now, glyphs)) {
            self.set_message(ASKED);
        }
    }

    /// Puts the animated best-move search line in the status slot while the solver thinks.
    pub fn announce_best_move_asked(&mut self, now: Instant, glyphs: &Glyphs) {
        let question = if self.deal == DealCheck::Checking && self.here != DealCheck::Checking {
            Question::Deal
        } else {
            Question::Here
        };
        let seconds = match question {
            Question::Deal => self.deal_seconds(now),
            Question::Here => self.here_seconds(now),
        };
        let sample = fact(
            question,
            (DealCheck::Checking, None),
            Detail::Full,
            glyphs,
            self.drawn.reduced_motion,
            self.work_frame,
            seconds.or(Some(1)),
        );
        if !sample.is_some_and(|text| self.fact_visible(&text, now, glyphs)) {
            self.set_message(BEST_MOVE_ASKED);
        }
    }

    /// Clears a waiting solver message from the status line when a search stops.
    pub fn clear_best_move_wait(&mut self) {
        if matches!(
            self.status,
            Some(super::status::StatusNote::Message(ASKED | BEST_MOVE_ASKED))
        ) {
            self.status = None;
        }
    }

    /// Repeats an answer in the status line, which is what `w` does at a position it already
    /// knows. Of a win with a level it tells the length and the level in turn.
    pub fn repeat_answer(&mut self, question: Question, proof: Proof) {
        match self.win(question).filter(|_| proof == Proof::Winnable) {
            Some(win) => self.repeat_win(question, win),
            None => self.set_message(answer_key(question, proof)),
        }
    }
}
