//! Turning a [`DialogRequest`] from a screen or dialog into a [`Modal`].

use super::{App, Modal};
use crate::dialog::DialogRequest;
use crate::effect::Effect;
use crate::widgets::overlay::{self, GuideWindow, MovesWindow, PlayerWindow, QuickOptions};

impl App {
    /// Builds the concrete [`Modal`] for a screen or dialog's [`DialogRequest`].
    pub(in crate::app) fn build_modal(&self, request: DialogRequest<Effect>) -> Modal {
        match request {
            DialogRequest::Help => Modal::help_for(self.input_scope()),
            DialogRequest::Guide => {
                let ctx = self.view.ctx(
                    &self.settings,
                    &self.services,
                    &self.saves,
                    &self.events,
                    self.now,
                );
                let size = self.settings.interface_size;
                let screen = self.screens.board.screen();
                let content = self.screens.board.guide_content(&ctx);
                let total = overlay::guide_window::line_count(content.as_ref(), screen, &ctx);
                let mut window = GuideWindow::new(total);
                window.set_view(overlay::guide_window::text_rows_in(screen, size));
                Modal::Guide(window)
            }
            DialogRequest::Moves => {
                Modal::Moves(MovesWindow::new(self.screens.board.window_entries()))
            }
            DialogRequest::QuickOptions => Modal::Quick(QuickOptions::new(
                &self.settings,
                self.services.audio.status().is_ready(),
            )),
            DialogRequest::Player => Modal::Player(PlayerWindow::default()),
            DialogRequest::Win => Modal::win(self.screens.board.win_summary(self.now)),
            DialogRequest::Pause => Modal::pause(),
            DialogRequest::Confirm { prompt, on_yes } => Modal::confirm(prompt, *on_yes),
            DialogRequest::Alert { message } => Modal::alert(message),
            DialogRequest::NoMoves { can_undo } => Modal::no_moves(can_undo),
            DialogRequest::NoWin { can_undo } => Modal::no_win(can_undo),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Screen;
    use crate::test_support::Harness;
    use crate::widgets::overlay::HelpTab;

    #[test]
    fn every_dialog_request_builds_its_matching_modal() {
        let mut h = Harness::new();
        h.start_first_game();
        h.lines();

        assert!(matches!(
            h.app.build_modal(DialogRequest::Help),
            Modal::Help(help) if help.tab == HelpTab::Keys && help.keys.scope == Screen::Board
        ));
        assert!(matches!(
            h.app.build_modal(DialogRequest::Guide),
            Modal::Guide(_)
        ));
        assert!(matches!(
            h.app.build_modal(DialogRequest::Moves),
            Modal::Moves(window) if !window.entries.is_empty()
        ));
        assert!(matches!(
            h.app.build_modal(DialogRequest::QuickOptions),
            Modal::Quick(_)
        ));
        assert!(matches!(
            h.app.build_modal(DialogRequest::Player),
            Modal::Player(_)
        ));
        assert!(matches!(
            h.app.build_modal(DialogRequest::Win),
            Modal::Win(_)
        ));
        assert_eq!(h.app.build_modal(DialogRequest::Pause), Modal::pause());
        assert_eq!(
            h.app.build_modal(DialogRequest::confirm(
                "board.confirm.restart",
                Effect::Restart
            )),
            Modal::confirm("board.confirm.restart", Effect::Restart)
        );
        assert_eq!(
            h.app
                .build_modal(DialogRequest::alert("settings.graphics.declined")),
            Modal::alert("settings.graphics.declined")
        );
        assert_eq!(
            h.app.build_modal(DialogRequest::NoMoves { can_undo: true }),
            Modal::no_moves(true)
        );
        assert_eq!(
            h.app.build_modal(DialogRequest::NoWin { can_undo: false }),
            Modal::no_win(false)
        );
    }
}
