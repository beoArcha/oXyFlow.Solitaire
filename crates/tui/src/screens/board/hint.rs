//! What the board does with one hint answer: the move it marks, the guide's no-win state, the
//! dialog or status line, and the sound cue.

use oxysol_core::{HintAnswer, Move};

use super::BoardScreen;
use super::status::{self, StatusNote};
use crate::audio::SoundCue;
use crate::dialog::DialogRequest;
use crate::screens::Effect;

/// The board state the hint answer is read against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct HintContext {
    pub undo_allowed: bool,
    pub can_undo: bool,
    pub no_moves_dialog: bool,
    pub no_legal_moves: bool,
    pub won: bool,
}

impl HintContext {
    const fn offers_undo(self) -> bool {
        self.undo_allowed && self.can_undo
    }
}

/// The effect of one hint answer on the board.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct HintReaction {
    pub hint: Option<Move>,
    pub no_win: bool,
    pub effect: Effect,
    pub cue: Option<SoundCue>,
    pub status: Option<StatusNote>,
    pub counted: bool,
    pub hint_note: bool,
}

/// Turns a hint answer into the board's effect, message and marks.
pub(super) fn react(answer: HintAnswer, ctx: HintContext, current: Option<Move>) -> HintReaction {
    match answer {
        HintAnswer::Move(mv) => {
            let fresh = current != Some(mv);
            HintReaction {
                hint: Some(mv),
                no_win: false,
                effect: Effect::None,
                cue: fresh.then_some(SoundCue::Hint),
                status: None,
                counted: fresh,
                hint_note: true,
            }
        }
        HintAnswer::NoMove if !ctx.no_moves_dialog && !ctx.won && ctx.no_legal_moves => {
            HintReaction {
                hint: None,
                no_win: false,
                effect: Effect::Open(DialogRequest::NoMoves {
                    can_undo: ctx.offers_undo(),
                }),
                cue: None,
                status: None,
                counted: false,
                hint_note: false,
            }
        }
        HintAnswer::NoMove => HintReaction {
            hint: None,
            no_win: false,
            effect: Effect::None,
            cue: Some(SoundCue::Illegal),
            status: Some(StatusNote::Message(status::NO_HINT)),
            counted: false,
            hint_note: false,
        },
        HintAnswer::NoWinPossible => HintReaction {
            hint: None,
            no_win: true,
            effect: Effect::Open(DialogRequest::NoWin {
                can_undo: ctx.offers_undo(),
            }),
            cue: Some(SoundCue::Illegal),
            status: None,
            counted: false,
            hint_note: false,
        },
    }
}

impl BoardScreen {
    /// Applies the answer to the hint command: the hint mark, the guide's no-win state, the
    /// dialog or status line, and the sound cue.
    pub(super) fn apply_hint_answer(&mut self, answer: HintAnswer) -> Effect {
        let Some(session) = self.session.as_ref() else {
            self.set_message(status::NO_HINT);
            self.cue(SoundCue::Illegal);
            return Effect::None;
        };
        let ctx = HintContext {
            undo_allowed: self.undo_allowed,
            can_undo: session.can_undo(),
            no_moves_dialog: self.drawn.aids.no_moves_dialog,
            no_legal_moves: session.legal_moves().is_empty(),
            won: session.game().is_won(),
        };
        let reaction = react(answer, ctx, self.hint);
        self.hint = reaction.hint;
        self.no_win = reaction.no_win;
        self.hint_note = reaction.hint_note;
        self.status = reaction.status;
        if let Some(cue) = reaction.cue {
            self.cue(cue);
        }
        if reaction.counted {
            self.count_hint();
        }
        reaction.effect
    }

    #[cfg(test)]
    pub(crate) fn shown_hint(&self) -> Option<Move> {
        self.hint
    }

    /// Marks the solver's best move like a hint, counting it as a hint and noting that it sees
    /// hidden cards.
    pub(crate) fn show_best_move(&mut self, mv: Move) {
        self.apply_hint_answer(HintAnswer::Move(mv));
        self.set_message(status::BEST_MOVE_HIDDEN);
    }

    /// Shows the proven no-win answer for a best-move search, opening the no-win dialog.
    pub(crate) fn show_best_move_no_win(&mut self) -> Effect {
        self.apply_hint_answer(HintAnswer::NoWinPossible)
    }

    /// Reports that the solver budget ran out before finding a win and offers the normal rule
    /// hint without starting another search.
    pub(crate) fn show_best_move_not_found(&mut self) -> Effect {
        let rule_hint = self
            .session
            .as_ref()
            .and_then(|session| session.rule_hint());
        let effect = match rule_hint {
            Some(mv) => self.apply_hint_answer(HintAnswer::Move(mv)),
            None => {
                let no_moves = self.session.as_ref().is_some_and(|session| {
                    !self.drawn.aids.no_moves_dialog
                        && !session.game().is_won()
                        && session.legal_moves().is_empty()
                });
                if no_moves {
                    self.apply_hint_answer(HintAnswer::NoMove)
                } else {
                    self.hint = None;
                    self.hint_note = false;
                    self.cue(SoundCue::Illegal);
                    Effect::None
                }
            }
        };
        if matches!(effect, Effect::None) {
            self.set_message(status::BEST_MOVE_NOT_FOUND);
        }
        effect
    }
}
