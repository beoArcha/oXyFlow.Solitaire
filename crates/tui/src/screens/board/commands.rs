//! The commands of the board: what each [`BoardInput`] does to the controller.

use oxysol_core::{MerciState, Move, PileRef, PileSnapshot, PyramidKind, RestoreError};

use super::cursor::{
    Cursor, Dir, closest, focusable, free_pyramid_target, max_depth, needs_free_pyramid_focus,
    step_target, target_piles,
};
use super::rows::beside;
use super::{BoardScreen, status};
use crate::action::{BoardCommand, BoardInput, Nav, Screen};
use crate::audio::SoundCue;
use crate::dialog::DialogRequest;
use crate::effect::Effect;
use crate::layout::{self, BoardGeometry};
use crate::settings::{CarryNavigation, HintMode};

fn is_pyramid_game(variant: oxysol_core::Variant) -> bool {
    variant.rules().facts().pyramid == PyramidKind::Pyramid
}

fn uses_row_arrows(variant: oxysol_core::Variant) -> bool {
    variant.rules().facts().pyramid != PyramidKind::None
}

impl BoardScreen {
    pub(super) fn dispatch(&mut self, action: BoardInput) -> Effect {
        if self.session.is_none() {
            return match action {
                BoardInput::Nav(Nav::Back) | BoardInput::Command(BoardCommand::Menu) => {
                    Effect::Goto(Screen::MainMenu)
                }
                BoardInput::Nav(
                    Nav::Up
                    | Nav::Down
                    | Nav::Left
                    | Nav::Right
                    | Nav::FocusNext
                    | Nav::FocusPrevious
                    | Nav::Select
                    | Nav::PageUp
                    | Nav::PageDown
                    | Nav::Home
                    | Nav::End
                    | Nav::Quit
                    | Nav::ForceQuit
                    | Nav::Help
                    | Nav::Rules,
                )
                | BoardInput::Command(
                    BoardCommand::Stock
                    | BoardCommand::Redeal
                    | BoardCommand::QuickMove
                    | BoardCommand::WasteQuickMove
                    | BoardCommand::RunMore
                    | BoardCommand::RunLess
                    | BoardCommand::RowUp
                    | BoardCommand::RowDown
                    | BoardCommand::RowStart
                    | BoardCommand::RowEnd
                    | BoardCommand::ZoomIn
                    | BoardCommand::ZoomOut
                    | BoardCommand::ZoomAuto
                    | BoardCommand::Undo
                    | BoardCommand::Redo
                    | BoardCommand::Hint
                    | BoardCommand::BestMove
                    | BoardCommand::Winnable
                    | BoardCommand::Finish
                    | BoardCommand::Guide
                    | BoardCommand::Moves
                    | BoardCommand::Options
                    | BoardCommand::Restart
                    | BoardCommand::NewGame
                    | BoardCommand::Pause
                    | BoardCommand::CopySeed
                    | BoardCommand::Export,
                ) => Effect::None,
            };
        }
        self.status = None;
        self.hint_note = false;
        match action {
            BoardInput::Nav(nav) => match nav {
                Nav::Up | Nav::Down | Nav::Left | Nav::Right => {
                    self.navigate(nav);
                    Effect::None
                }
                Nav::FocusNext | Nav::FocusPrevious => {
                    self.cycle_focus(nav == Nav::FocusNext);
                    Effect::None
                }
                Nav::Select => self.select(),
                Nav::Back => self.back(),
                Nav::PageUp
                | Nav::PageDown
                | Nav::Home
                | Nav::End
                | Nav::Quit
                | Nav::ForceQuit
                | Nav::Help
                | Nav::Rules => Effect::None,
            },
            BoardInput::Command(cmd) => match cmd {
                BoardCommand::RunMore | BoardCommand::RunLess => {
                    self.adjust_depth(cmd == BoardCommand::RunMore);
                    Effect::None
                }
                BoardCommand::RowUp | BoardCommand::RowDown => {
                    self.step_row(cmd == BoardCommand::RowDown);
                    Effect::None
                }
                BoardCommand::RowStart | BoardCommand::RowEnd => {
                    self.go_to_row_end(cmd == BoardCommand::RowEnd);
                    Effect::None
                }
                BoardCommand::ZoomIn | BoardCommand::ZoomOut | BoardCommand::ZoomAuto => {
                    self.zoom(cmd)
                }
                BoardCommand::Menu => Effect::Goto(Screen::MainMenu),
                BoardCommand::Stock => self.play(self.stock_or_redeal()),
                BoardCommand::Redeal => self.play(Move::Redeal),
                BoardCommand::QuickMove => self.quick_move(),
                BoardCommand::WasteQuickMove => self.waste_quick_move(),
                BoardCommand::Undo => self.undo(),
                BoardCommand::Redo => self.redo(),
                BoardCommand::Hint => self.hint(),
                BoardCommand::BestMove => self.best_move(),
                BoardCommand::Winnable => self.winnable(),
                BoardCommand::Finish => self.finish_key(),
                BoardCommand::Pause => Effect::Open(DialogRequest::Pause),
                BoardCommand::Restart => self.restart_or_ask(),
                BoardCommand::NewGame => self.new_game(),
                BoardCommand::CopySeed => {
                    self.session
                        .as_ref()
                        .map_or(Effect::None, |session| Effect::CopySeed {
                            variant: session.variant(),
                            seed: session.seed(),
                        })
                }
                BoardCommand::Export => Effect::Export,
                BoardCommand::Guide | BoardCommand::Moves | BoardCommand::Options => Effect::None,
            },
        }
    }

    fn stock_or_redeal(&self) -> Move {
        let redeals_without_stock = self.session.as_ref().is_some_and(|session| {
            let spec = session.variant().spec();
            !spec.stock.is_present() && spec.has_redeal
        });
        if redeals_without_stock {
            Move::Redeal
        } else {
            Move::Stock
        }
    }

    pub(super) fn piles(&self) -> Vec<PileSnapshot> {
        self.session
            .as_ref()
            .map(|session| session.game().piles())
            .unwrap_or_default()
    }

    /// The piles of the running game as the last draw placed them.
    pub fn placed(&self) -> Option<&BoardGeometry> {
        self.drawn.geometry.as_ref()
    }

    /// The parts of the screen as the last draw split them.
    pub(crate) fn chrome(&self) -> layout::Chrome {
        self.drawn.chrome
    }

    pub(super) fn cue(&mut self, cue: SoundCue) {
        self.cues.push(cue);
    }

    /// Whether the running game is solved.
    pub fn is_won(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.game().is_won())
    }

    /// Moves the focus inside its pile or to the nearest pile. While carrying, `Left` and `Right`
    /// step between legal targets in screen reading order. `Down` on the last card of a column
    /// with nothing below it takes the whole run, the quickest way to pick one up. `Left` and
    /// `Right` go round the ends of a row when nothing is carried.
    fn navigate(&mut self, action: Nav) {
        let Some(dir) = Dir::from_nav(action) else {
            return;
        };
        if matches!(dir, Dir::Left | Dir::Right)
            && self.pick.is_some()
            && self.drawn.carry_navigation == CarryNavigation::TargetsOnly
        {
            self.step_carried_target(dir == Dir::Right);
            return;
        }
        let piles = self.piles();
        let Some(current) = piles.iter().find(|s| s.pile == self.cursor.pile) else {
            return;
        };
        self.cursor.clamp_to_face_up(current);
        let can_step_inside = self.session.as_ref().is_some_and(|session| {
            !session.variant().has_redeal()
                || session
                    .game()
                    .redeal_status()
                    .and_then(|status| status.merci)
                    == Some(MerciState::Available)
        });
        let steps_inside = self.pick.is_none() && can_step_inside;
        let inside = steps_inside
            && match dir {
                Dir::Up => self.cursor.deeper(current),
                Dir::Down => self.cursor.shallower(),
                Dir::Left | Dir::Right => false,
            };
        if inside {
            return;
        }
        let Some(variant) = self.session.as_ref().map(|session| session.variant()) else {
            return;
        };
        if matches!(dir, Dir::Up | Dir::Down) && uses_row_arrows(variant) {
            self.step_row(dir == Dir::Down);
            return;
        }
        let target = self
            .placed()
            .and_then(|geometry| beside(variant, &piles, geometry, self.cursor.pile, dir));
        if let Some(pile) = target {
            self.cursor = Cursor { pile, depth: 1 };
        } else if steps_inside && dir == Dir::Down {
            self.cursor.run_less(current);
        }
    }

    pub(super) fn step_carried_target(&mut self, forward: bool) {
        let Some(pick) = self.pick.as_ref() else {
            return;
        };
        let targets = target_piles(&pick.choices, pick.source, self.placed());
        let Some((pile, _)) = step_target(&targets, self.cursor.pile, self.placed(), forward)
        else {
            self.no_targets();
            return;
        };
        self.cursor = Cursor { pile, depth: 1 };
    }

    fn adjust_depth(&mut self, deeper: bool) {
        if self.pick.is_some() {
            return;
        }
        let piles = self.piles();
        if let Some(current) = piles.iter().find(|s| s.pile == self.cursor.pile) {
            self.cursor.clamp_to_face_up(current);
            if deeper {
                self.cursor.run_more(current);
            } else {
                self.cursor.run_less(current);
            }
        }
    }

    pub(super) fn keep_cursor_valid(&mut self) {
        let Some(variant) = self.session.as_ref().map(|session| session.variant()) else {
            return;
        };
        let piles = self.piles();
        let current = piles.iter().find(|s| s.pile == self.cursor.pile);
        if let Some(snapshot) = current.filter(|s| focusable(variant, s)) {
            self.cursor.depth = self.cursor.depth.min(max_depth(snapshot));
            return;
        }
        let moved = self.placed().and_then(|geometry| {
            let session = self.session.as_ref()?;
            if is_pyramid_game(variant) {
                free_pyramid_target(session, &piles, geometry, self.cursor.pile)
            } else {
                closest(variant, &piles, geometry, self.cursor.pile)
            }
        });
        if let Some(pile) = moved {
            self.cursor = Cursor { pile, depth: 1 };
            self.pointer.row_walk = None;
        }
    }

    pub(super) fn focus_after_pyramid_removal(&mut self, mv: Move) {
        let Some(session) = self.session.as_ref() else {
            return;
        };
        if !is_pyramid_game(session.variant()) {
            return;
        }
        let piles = self.piles();
        if self.cursor.pile.is_pyramid()
            && !needs_free_pyramid_focus(session, &piles, self.cursor.pile)
        {
            return;
        }
        let origin = match mv {
            Move::Remove {
                first: pile @ PileRef::Pyramid { .. },
                ..
            }
            | Move::Remove {
                second: Some(pile @ PileRef::Pyramid { .. }),
                ..
            } => pile,
            Move::Stock
            | Move::Redeal
            | Move::Transfer { .. }
            | Move::Extract { .. }
            | Move::Remove { .. } => self.cursor.pile,
        };
        let moved = self
            .placed()
            .and_then(|geometry| free_pyramid_target(session, &piles, geometry, origin));
        if let Some(pile) = moved {
            self.cursor = Cursor { pile, depth: 1 };
            self.pointer.row_walk = None;
        }
    }

    pub(super) fn focus_valid_pyramid(&mut self) {
        let Some(session) = self.session.as_ref() else {
            return;
        };
        if !is_pyramid_game(session.variant()) {
            return;
        }
        let piles = self.piles();
        if !needs_free_pyramid_focus(session, &piles, self.cursor.pile) {
            return;
        }
        let moved = self
            .placed()
            .and_then(|geometry| free_pyramid_target(session, &piles, geometry, self.cursor.pile));
        if let Some(pile) = moved {
            self.cursor = Cursor { pile, depth: 1 };
            self.pointer.row_walk = None;
        }
    }

    fn back(&mut self) -> Effect {
        if self.pick.take().is_some() {
            self.status = None;
            return Effect::None;
        }
        Effect::Goto(Screen::MainMenu)
    }

    fn undo_refused(&mut self) -> Effect {
        self.set_message(status::UNDO_OFF);
        self.cue(SoundCue::Illegal);
        Effect::None
    }

    fn undo(&mut self) -> Effect {
        if self.is_won() {
            self.set_message(status::WON_NO_UNDO);
            self.cue(SoundCue::Illegal);
            return Effect::None;
        }
        if !self.undo_allowed {
            return self.undo_refused();
        }
        let undone_move = self.session.as_ref().and_then(|session| {
            let rec = session.record();
            (session.can_undo() && rec.cursor > 0)
                .then(|| rec.moves.get(rec.cursor - 1).copied())
                .flatten()
        });
        let outcome = match self.session.as_mut() {
            Some(session) if session.can_undo() => session.undo(),
            _ => Ok(false),
        };
        let note = match (&outcome, undone_move, self.session.as_ref()) {
            (Ok(true), Some(mv), Some(session)) => super::now::move_note(
                session.variant(),
                &session.game().piles(),
                mv,
                super::now::MoveKind::Undone,
            ),
            _ => status::StatusNote::Message(status::UNDONE),
        };
        if matches!(outcome, Ok(true)) {
            self.count_undo();
        }
        self.after_history_note(outcome, status::NOTHING_TO_UNDO, note)
    }

    fn redo(&mut self) -> Effect {
        if !self.undo_allowed {
            return self.undo_refused();
        }
        let note = self
            .session
            .as_ref()
            .and_then(|session| {
                let rec = session.record();
                let mv = session
                    .can_redo()
                    .then(|| rec.moves.get(rec.cursor).copied())
                    .flatten()?;
                Some(super::now::move_note(
                    session.variant(),
                    &session.game().piles(),
                    mv,
                    super::now::MoveKind::Redone,
                ))
            })
            .unwrap_or(status::StatusNote::Message(status::REDONE));
        let outcome = match self.session.as_mut() {
            Some(session) if session.can_redo() => session.redo(),
            _ => Ok(false),
        };
        self.after_history_note(outcome, status::NOTHING_TO_REDO, note)
    }

    #[cfg(test)]
    pub(super) fn after_history(
        &mut self,
        outcome: Result<bool, RestoreError>,
        refusal: &'static str,
        success: &'static str,
    ) -> Effect {
        self.after_history_note(outcome, refusal, status::StatusNote::Message(success))
    }

    fn after_history_note(
        &mut self,
        outcome: Result<bool, RestoreError>,
        refusal: &'static str,
        success: status::StatusNote,
    ) -> Effect {
        match outcome {
            Ok(false) => {
                self.set_message(refusal);
                self.cue(SoundCue::Illegal);
                Effect::None
            }
            Ok(true) => {
                self.cue(SoundCue::Undo);
                let effect = self.settle();
                self.focus_valid_pyramid();
                self.announce_change_note(&effect, success);
                effect
            }
            Err(error) => {
                tracing::warn!(
                    error = &error as &dyn std::error::Error,
                    "the history could not be replayed"
                );
                self.cue(SoundCue::Illegal);
                Effect::Open(DialogRequest::alert(status::RESUME_FAILED))
            }
        }
    }

    fn hint(&mut self) -> Effect {
        if self.hint_cycle.is_empty()
            && self.drawn.aids.hint_mode == HintMode::Full
            && self.winnable_available()
        {
            return Effect::FullHint;
        }
        self.step_hint()
    }

    /// Asks before the moves of an unfinished game are thrown away; without any there is nothing to
    /// ask about.
    fn restart_or_ask(&self) -> Effect {
        if self.is_won() || self.moves_made() == 0 {
            return Effect::Restart;
        }
        let prompt = if self.undo_allowed {
            "board.confirm.restart"
        } else {
            "board.confirm.restart_no_undo"
        };
        Effect::Open(DialogRequest::confirm(prompt, Effect::Restart))
    }

    /// A new game of the same variant; the application asks first when moves would be lost.
    fn new_game(&self) -> Effect {
        self.session
            .as_ref()
            .map_or(Effect::None, |session| Effect::Start {
                variant: session.variant(),
                seed: None,
                undo_allowed: self.undo_allowed,
            })
    }
}
