//! Overlay layer state for [`App`](super::App): the open modal, queued alerts, the quit question
//! layer, dock focus/drag state, and the clickable footer map of the open modal.

use std::collections::VecDeque;

use ratatui::layout::Rect;

use crate::dialog::QUIT_PROMPT;
use crate::effect::Effect;
use crate::settings::{DockSide, InterfaceSize};
use crate::widgets::footer::FooterMap;
use crate::widgets::overlay::{self, Modal, TextDialog};

/// The modal, alert queue, quit question, and docked help state owned by `App`.
#[derive(Default)]
pub(super) struct Overlays {
    pub(super) modal: Option<Modal>,
    /// The focused button of the quit question opened by `q` or Ctrl+C, while it is open. It is
    /// a layer of its own, so the screen, the modal and the board below it stay untouched.
    pub(super) quit_asked: Option<usize>,
    pub(super) dock: overlay::dock::DockState,
    pub(super) modal_footer: FooterMap,
    pending_alerts: VecDeque<Modal>,
}

impl Overlays {
    /// Queues an alert unless it is already open or waiting. Returns `true` when the caller should
    /// open `modal` immediately.
    pub(super) fn queue_unless_free(&mut self, modal: &Modal, modal_takes_keys: bool) -> bool {
        if self.modal.as_ref() == Some(modal) || self.pending_alerts.contains(modal) {
            return false;
        }
        if !modal_takes_keys && self.pending_alerts.is_empty() {
            return true;
        }
        self.pending_alerts.push_back(modal.clone());
        false
    }

    pub(super) fn take_next_alert(&mut self, modal_takes_keys: bool) -> Option<Modal> {
        (!modal_takes_keys)
            .then(|| self.pending_alerts.pop_front())
            .flatten()
    }

    /// The docked window's rectangle and the screen beside it, when the open modal is a help
    /// window that docks at `area`.
    pub(super) fn dock_split(
        &self,
        area: Rect,
        side: DockSide,
        size: InterfaceSize,
    ) -> Option<(Rect, Rect)> {
        let modal = self.modal.as_ref()?;
        if !overlay::dock::dock_view::is_dockable(modal) {
            return None;
        }
        overlay::dock::split_for(area, side, size)
    }

    /// Whether the open modal takes the keys: a centred modal always does, a docked one only
    /// while it has the focus.
    pub(super) fn modal_takes_keys(&self, area: Rect, side: DockSide, size: InterfaceSize) -> bool {
        self.modal.is_some() && (self.dock_split(area, side, size).is_none() || self.dock.focused)
    }

    /// Whether another dialog or the quit question covers the screen; a search then waits with its
    /// own dialog.
    pub(super) fn search_covered(&self) -> bool {
        self.quit_asked.is_some()
            || (self.modal.is_some()
                && !matches!(self.modal, Some(Modal::Text(TextDialog::Search(_)))))
    }

    /// Whether the player sees a dialog that asks whether to quit; the size notice hides it.
    pub(super) fn asks_to_quit(&self, too_small: bool) -> bool {
        !too_small
            && matches!(
                &self.modal,
                Some(Modal::Text(TextDialog::Confirm { prompt, .. })) if *prompt == QUIT_PROMPT
            )
    }

    /// The quit question as a confirm dialog, built for the layer without touching `modal`.
    pub(super) fn quit_question(focus: usize) -> Modal {
        let mut modal = Modal::confirm(QUIT_PROMPT, Effect::Quit);
        if let Modal::Text(TextDialog::Confirm { yes_focused, .. }) = &mut modal {
            *yes_focused = focus == super::quit::YES;
        }
        modal
    }
}
