//! Read-only, serializable UI state snapshot for the headless dev bridge.

mod screen;
mod screen_targets;
mod targets;
mod types;

use super::persist::millis;
use super::{App, Modal};
use crate::action::Screen;
use crate::i18n::t;
use crate::widgets::overlay;
use crate::widgets::overlay::TextDialog;
use crate::widgets::too_small;
use screen::{action_name, modal_focus};

pub use types::{
    CellPos, DockSnapshot, FocusSnapshot, GameStats, LegalAction, OverlayKind, RectSnapshot,
    ScreenAction, ScreenKind, UiSnapshot, WinPieceSnapshot, WinSnapshot,
};
pub(crate) use types::{MENU_AREA, SETTINGS_AREA};

impl App {
    /// Read-only snapshot of the current UI state. Never mutates application state.
    pub fn snapshot(&self) -> UiSnapshot {
        let area = self.screen_rect();
        let question = self
            .overlays
            .quit_asked
            .map(|focus| self.quit_question(focus));
        let above = question.as_ref().or(self.overlays.modal.as_ref());
        let overlay_rect = above
            .and_then(|m| {
                overlay::rect_for(
                    area,
                    m,
                    self.settings.help_dock,
                    self.settings.interface_size,
                )
            })
            .map(RectSnapshot::from)
            .or_else(|| {
                question
                    .as_ref()
                    .map(|_| RectSnapshot::from(too_small::quit_question_rect(area)))
            });
        let data = self.screen_snapshot();
        let focus = if question.is_some() {
            question.as_ref().map(modal_focus)
        } else if self.modal_takes_keys() {
            self.overlays.modal.as_ref().map(modal_focus)
        } else {
            data.focus
        };
        let last_error = data.last_error.or_else(|| match &self.overlays.modal {
            Some(Modal::Text(TextDialog::Alert { message })) => Some(t(message).into_owned()),
            Some(
                Modal::Help(_)
                | Modal::Guide(_)
                | Modal::Moves(_)
                | Modal::Quick(_)
                | Modal::Player(_)
                | Modal::Win(_)
                | Modal::Text(
                    TextDialog::Pause { .. }
                    | TextDialog::Confirm { .. }
                    | TextDialog::GraphicsCheck(_)
                    | TextDialog::Search(_)
                    | TextDialog::NoMoves { .. }
                    | TextDialog::NoWin { .. },
                ),
            )
            | None => None,
        });
        UiSnapshot {
            screen: self.active().snapshot_kind(),
            mode: data.mode,
            active_overlay: above.map(OverlayKind::of),
            overlay_rect,
            dock_mode: self.dock_snapshot(),
            focus,
            hover: self.view.pointer().map(|(x, y)| CellPos { x, y }),
            tooltip_visible: above.is_none() && data.tooltip_visible,
            status_line: data.status_line,
            last_error,
            game_stats: self.game_stats_snapshot(),
            legal_actions: self.legal_actions_snapshot(),
            actions: data.actions,
            win: self.win_snapshot(),
        }
    }

    fn win_snapshot(&self) -> Option<WinSnapshot> {
        let Some(Modal::Win(dialog)) = &self.overlays.modal else {
            return None;
        };
        Some(WinSnapshot {
            id: dialog.celebration.id().to_owned(),
            frame: dialog.win.frame,
            frames: dialog.win.frames.len(),
            done: dialog.win.anim_done,
            sound: dialog.win.audio_status.is_ready(),
            piece: None,
        })
    }

    fn dock_snapshot(&self) -> Option<DockSnapshot> {
        let modal = self.overlays.modal.as_ref()?;
        if !overlay::dock::dock_view::is_dockable(modal) {
            return None;
        }
        let docked = self.dock_split().is_some();
        Some(DockSnapshot {
            side: self.settings.help_dock,
            docked,
            focused: docked && self.overlays.dock.focused,
        })
    }

    fn game_stats_snapshot(&self) -> Option<GameStats> {
        let session = (self.screen == Screen::Board)
            .then(|| self.screens.board.session())
            .flatten()?;
        let elapsed_ms = millis(self.screens.board.elapsed(self.now));
        Some(GameStats {
            variant: session.variant(),
            seed: session.seed(),
            moves: session.moves_made(),
            elapsed_ms,
            undo_allowed: self.screens.board.undo_allowed(),
            restarts: self.screens.board.restarts(),
            won: self.screens.board.is_won(),
        })
    }

    fn legal_actions_snapshot(&self) -> Option<Vec<LegalAction>> {
        (self.screen == Screen::Board).then(|| {
            self.screens
                .board
                .move_entries()
                .into_iter()
                .map(|e| LegalAction {
                    action: action_name(e.action.into()).to_owned(),
                    label: e.label,
                    key: e.key,
                    active: e.active,
                    reason: e.reason,
                })
                .collect()
        })
    }
}
