//! The winnable check on the board: the key `w` and its refusal, the answers the facts show and
//! the status line that tells an answer when the facts have no room for it. The questions are
//! asked and answered by the application; the board only shows what it is told.

use std::time::Instant;

use super::BoardScreen;
use super::header::Answers;
use crate::audio::SoundCue;
use crate::glyphs::Glyphs;
use crate::i18n::tf;
use crate::screens::Effect;
use crate::solver::{DealCheck, Proof, solver_covers};
use crate::widgets::solver_work::SolverWorkWidget;

pub(super) const NO_CHECK: &str = "board.status.winnable_off";
pub(super) const ASKED: &str = "board.status.winnable_asked";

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

/// The fact about one question: a sign and a word, or the solver work widget while it works.
fn fact(
    question: Question,
    check: DealCheck,
    glyphs: &Glyphs,
    reduced_motion: bool,
    frame: usize,
) -> Option<String> {
    let answer = match check {
        DealCheck::Unchecked => return None,
        DealCheck::Checking => {
            SolverWorkWidget::new(frame, reduced_motion, "board.header.answer_checking")
                .text(glyphs.unicode)
        }
        DealCheck::Known(proof) => tf(word_key(proof), &[("sign", glyphs.proof_mark(Some(proof)))]),
    };
    Some(tf(fact_key(question), &[("answer", &answer)]))
}

impl BoardScreen {
    /// Whether the solver can answer for the running game: it models the variant, the game keeps
    /// the default rules and it is not won yet.
    pub(crate) fn winnable_available(&self) -> bool {
        self.session.as_ref().is_some_and(|session| {
            !session.game().is_won() && solver_covers(session.variant(), session.options())
        })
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
    pub(crate) fn answers(&self, glyphs: &Glyphs) -> Answers {
        let (reduced_motion, frame) = (self.drawn.reduced_motion, self.work_frame);
        Answers {
            deal: fact(Question::Deal, self.deal, glyphs, reduced_motion, frame),
            here: fact(Question::Here, self.here, glyphs, reduced_motion, frame),
        }
    }

    /// Keeps the solver work animation at `now`: starts it when a check is shown and stops it when
    /// no check is shown.
    pub(super) fn sync_work_clock(&mut self, now: Instant) {
        if !self.checking() {
            self.work_started = None;
            self.work_frame = 0;
            return;
        }
        let started = *self.work_started.get_or_insert(now);
        self.work_frame = SolverWorkWidget::frame_at(now, started);
    }

    /// Tells the facts what is known about the position; `Unchecked` while nobody asked.
    pub fn set_here(&mut self, here: DealCheck) {
        self.here = here;
    }

    /// What the facts say about the position.
    pub fn here(&self) -> DealCheck {
        self.here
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

    /// Puts the status line to work for an answer that has just arrived, but only when the facts
    /// have no room for it, so the answer is told once and never lost.
    pub fn announce_answer(
        &mut self,
        question: Question,
        proof: Proof,
        now: Instant,
        glyphs: &Glyphs,
    ) {
        let check = DealCheck::Known(proof);
        let shown = fact(
            question,
            check,
            glyphs,
            self.drawn.reduced_motion,
            self.work_frame,
        )
        .is_some_and(|text| self.fact_visible(&text, now, glyphs));
        if !shown {
            self.set_message(answer_key(question, proof));
        } else if self.status == Some(super::status::StatusNote::Message(ASKED)) && !self.checking()
        {
            self.status = None;
        }
    }

    fn checking(&self) -> bool {
        [self.deal, self.here].contains(&DealCheck::Checking)
    }

    /// Puts "checking" in the status line when `w` was pressed and the facts cannot show it.
    pub fn announce_asked(&mut self, now: Instant, glyphs: &Glyphs) {
        let sample = fact(
            Question::Here,
            DealCheck::Checking,
            glyphs,
            self.drawn.reduced_motion,
            self.work_frame,
        );
        if !sample.is_some_and(|text| self.fact_visible(&text, now, glyphs)) {
            self.set_message(ASKED);
        }
    }

    /// Repeats an answer in the status line, which is what `w` does at a position it already
    /// knows.
    pub fn repeat_answer(&mut self, question: Question, proof: Proof) {
        self.set_message(answer_key(question, proof));
    }
}
