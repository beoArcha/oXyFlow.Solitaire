//! The commands of the board: what each [`Action`] does to the controller.

use oxysol_core::{Move, PileSnapshot};

use super::cursor::{Cursor, Dir, closest, focusable, max_depth, nearest};
use super::{BoardScreen, status};
use crate::action::Action;
use crate::app::{Modal, Screen};
use crate::audio::SoundCue;
use crate::layout::{self, BoardGeometry};
use crate::screens::Effect;

impl BoardScreen {
    pub(super) fn dispatch(&mut self, action: Action) -> Effect {
        if self.session.is_none() {
            return match action {
                Action::Back | Action::Menu => Effect::Goto(Screen::MainMenu),
                Action::Up
                | Action::Down
                | Action::Left
                | Action::Right
                | Action::FocusNext
                | Action::FocusPrevious
                | Action::Select
                | Action::PageUp
                | Action::PageDown
                | Action::Home
                | Action::End
                | Action::Quit
                | Action::ForceQuit
                | Action::Help
                | Action::Rules
                | Action::Dock
                | Action::DockFocus
                | Action::Guide
                | Action::Moves
                | Action::Options
                | Action::Stock
                | Action::QuickMove
                | Action::WasteQuickMove
                | Action::RunMore
                | Action::RunLess
                | Action::ZoomIn
                | Action::ZoomOut
                | Action::ZoomAuto
                | Action::Undo
                | Action::Redo
                | Action::Hint
                | Action::Winnable
                | Action::Finish
                | Action::Restart
                | Action::NewGame
                | Action::Pause
                | Action::CopySeed
                | Action::Search
                | Action::ToggleFavourite
                | Action::ToggleUndo
                | Action::ToggleWinnable
                | Action::NextTab
                | Action::PrevTab
                | Action::Listen
                | Action::CheckWinnable
                | Action::CheckAllWinnable => Effect::None,
            };
        }
        self.copy_note = None;
        self.status = None;
        self.hint_note = false;
        match action {
            Action::Up | Action::Down | Action::Left | Action::Right => {
                self.navigate(action);
                Effect::None
            }
            Action::FocusNext | Action::FocusPrevious => {
                self.cycle_focus(action == Action::FocusNext);
                Effect::None
            }
            Action::RunMore | Action::RunLess => {
                self.adjust_depth(action == Action::RunMore);
                Effect::None
            }
            Action::ZoomIn | Action::ZoomOut | Action::ZoomAuto => self.zoom(action),
            Action::Select => self.select(),
            Action::Back => self.back(),
            Action::Menu => Effect::Goto(Screen::MainMenu),
            Action::Stock => self.play(Move::Stock),
            Action::QuickMove => self.quick_move(),
            Action::WasteQuickMove => self.waste_quick_move(),
            Action::Undo => self.undo(),
            Action::Redo => self.redo(),
            Action::Hint => self.hint(),
            Action::Winnable => self.winnable(),
            Action::Finish => self.finish_key(),
            Action::Pause => Effect::Open(Modal::pause(self.undo_allowed)),
            Action::Restart => self.confirm_restart(),
            Action::NewGame => self.confirm_new_game(),
            Action::CopySeed => self
                .session
                .as_ref()
                .map_or(Effect::None, |session| Effect::CopySeed(session.seed())),
            Action::Quit
            | Action::ForceQuit
            | Action::Help
            | Action::Rules
            | Action::Dock
            | Action::DockFocus
            | Action::Guide
            | Action::Moves
            | Action::Options
            | Action::PageUp
            | Action::PageDown
            | Action::Home
            | Action::End
            | Action::Search
            | Action::ToggleFavourite
            | Action::ToggleUndo
            | Action::ToggleWinnable
            | Action::NextTab
            | Action::PrevTab
            | Action::Listen
            | Action::CheckWinnable
            | Action::CheckAllWinnable => Effect::None,
        }
    }

    pub(super) fn piles(&self) -> Vec<PileSnapshot> {
        self.session
            .as_ref()
            .map(|session| session.game().piles())
            .unwrap_or_default()
    }

    /// The piles of the running game as the last draw placed them.
    pub(super) fn placed(&self) -> Option<&BoardGeometry> {
        self.drawn.geometry.as_ref()
    }

    /// The parts of the screen as the last draw split them.
    pub(super) fn chrome(&self) -> layout::Chrome {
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

    fn navigate(&mut self, action: Action) {
        let Some(dir) = Dir::from_action(action) else {
            return;
        };
        let piles = self.piles();
        let Some(current) = piles.iter().find(|s| s.pile == self.cursor.pile) else {
            return;
        };
        self.cursor.clamp_to_face_up(current);
        let inside = self.pick.is_none()
            && match dir {
                Dir::Up => self.cursor.deeper(current),
                Dir::Down => self.cursor.run_less(current),
                Dir::Left | Dir::Right => false,
            };
        if inside {
            return;
        }
        let target = self
            .placed()
            .and_then(|geometry| nearest(&piles, geometry, self.cursor.pile, dir));
        if let Some(pile) = target {
            self.cursor = Cursor { pile, depth: 1 };
        }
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
        let piles = self.piles();
        let current = piles.iter().find(|s| s.pile == self.cursor.pile);
        if let Some(snapshot) = current.filter(|s| focusable(s)) {
            self.cursor.depth = self.cursor.depth.min(max_depth(snapshot));
            return;
        }
        let moved = self
            .placed()
            .and_then(|geometry| closest(&piles, geometry, self.cursor.pile));
        if let Some(pile) = moved {
            self.cursor = Cursor { pile, depth: 1 };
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
        self.status = Some(status::UNDO_OFF);
        self.cue(SoundCue::Illegal);
        Effect::None
    }

    fn undo(&mut self) -> Effect {
        if !self.undo_allowed {
            return self.undo_refused();
        }
        let done = self
            .session
            .as_mut()
            .is_some_and(|session| session.can_undo() && session.undo());
        self.after_history(done, status::NOTHING_TO_UNDO, status::UNDONE)
    }

    fn redo(&mut self) -> Effect {
        if !self.undo_allowed {
            return self.undo_refused();
        }
        let done = self
            .session
            .as_mut()
            .is_some_and(|session| session.can_redo() && session.redo());
        self.after_history(done, status::NOTHING_TO_REDO, status::REDONE)
    }

    fn after_history(
        &mut self,
        done: bool,
        refusal: &'static str,
        success: &'static str,
    ) -> Effect {
        if !done {
            self.status = Some(refusal);
            self.cue(SoundCue::Illegal);
            return Effect::None;
        }
        self.cue(SoundCue::Undo);
        let effect = self.settle();
        self.announce_event(success);
        effect
    }

    fn hint(&mut self) -> Effect {
        let hint = self.session.as_ref().and_then(|s| s.game().hint());
        let Some(mv) = hint else {
            self.status = Some(status::NO_HINT);
            self.cue(SoundCue::Illegal);
            return Effect::None;
        };
        if self.hint != Some(mv) {
            self.hint = Some(mv);
            self.cue(SoundCue::Hint);
        }
        self.status = None;
        self.hint_note = true;
        Effect::None
    }

    fn confirm_restart(&self) -> Effect {
        let prompt = if self.undo_allowed {
            "board.confirm.restart"
        } else {
            "board.confirm.restart_no_undo"
        };
        Effect::Open(Modal::confirm(prompt, Effect::Restart))
    }

    fn confirm_new_game(&self) -> Effect {
        let Some(session) = &self.session else {
            return Effect::None;
        };
        Effect::Open(Modal::confirm(
            "board.confirm.new_game",
            Effect::Start {
                variant: session.variant(),
                seed: None,
                undo_allowed: self.undo_allowed,
            },
        ))
    }
}
