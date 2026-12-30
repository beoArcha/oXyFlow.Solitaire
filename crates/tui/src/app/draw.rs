//! Drawing of the application: the current screen, then the modal layer on top, docked or centred.

use ratatui::Frame;
use ratatui::widgets::Block;

use super::{App, Modal};
use crate::action::Screen;
use crate::glyphs;
use crate::screens::board::BoardScreen;
use crate::settings::MousePointer;
use crate::view::ViewCtx;
use crate::widgets::block_pointer;
use crate::widgets::overlay::{self, BoardView, TextDialog};
use crate::widgets::too_small::{self, is_too_small};

/// What `modal` shows of `board` anew in every frame.
fn view_for(modal: &Modal, board: &BoardScreen, ctx: &ViewCtx<'_>) -> BoardView {
    match modal {
        Modal::Guide(_) => board
            .guide_content(ctx)
            .map_or(BoardView::None, BoardView::Guide),
        Modal::Quick(_) => BoardView::Quick(board.quick_view(ctx)),
        Modal::Help(_) | Modal::Moves(_) | Modal::Player(_) | Modal::Win(_) | Modal::Text(_) => {
            BoardView::None
        }
    }
}

impl App {
    /// Draws the whole frame. In ASCII mode the signs inside the texts are plain too, but not under
    /// the graphics check: its samples are signs of the card font for the player to judge.
    pub fn draw(&mut self, frame: &mut Frame) {
        self.draw_layers(frame);
        let shows_samples = matches!(
            &self.overlays.modal,
            Some(Modal::Text(TextDialog::GraphicsCheck(_)))
        );
        if !self.view.glyphs.unicode && !shows_samples {
            glyphs::make_signs_plain(frame.buffer_mut());
        }
        if self.settings.mouse_pointer == MousePointer::Block {
            block_pointer::draw(frame.buffer_mut(), self.view.mouse_cell);
        }
    }

    /// Draws the current screen, then the modal on top. Below the minimum size only the notice
    /// is drawn.
    fn draw_layers(&mut self, frame: &mut Frame) {
        let area = frame.area();
        self.set_area(area.width, area.height);
        let mut ctx = self.view.ctx(
            &self.settings,
            &self.services,
            &self.saves,
            &self.events,
            self.now,
        );
        frame.render_widget(Block::new().style(ctx.theme.base()), area);
        if is_too_small(area) {
            too_small::draw(frame, area, &ctx, self.overlays.quit_asked);
            return;
        }
        let split =
            self.overlays
                .dock_split(area, self.settings.help_dock, self.settings.interface_size);
        let screen = split.map_or(area, |(_, rest)| rest);
        if self.screen == Screen::Settings {
            let board_scale = self
                .screens
                .board
                .scale_at(screen, &ctx)
                .map(|used| (self.settings.interface_size, used));
            self.screens.settings.set_board_scale(board_scale);
        }
        ctx.keys_covered = self.overlays.quit_asked.is_some()
            || self.overlays.modal_takes_keys(
                area,
                self.settings.help_dock,
                self.settings.interface_size,
            );
        let other_focused = split.is_some() && self.overlays.dock.focused;
        self.screens
            .active_mut(self.screen)
            .draw(frame, screen, other_focused, &ctx);
        ctx.keys_covered = self.overlays.quit_asked.is_some();
        if let Some(modal) = &self.overlays.modal {
            match split {
                Some((rect, _)) => {
                    self.overlays.modal_footer = overlay::dock::dock_view::draw(
                        frame,
                        rect,
                        modal,
                        &self.overlays.dock,
                        self.settings.help_dock,
                        &ctx,
                    );
                }
                None => {
                    let view = view_for(modal, &self.screens.board, &ctx);
                    self.overlays.modal_footer = overlay::draw(frame, area, modal, &view, &ctx);
                    overlay::dock::dock_view::draw_placement(
                        frame,
                        area,
                        modal,
                        &self.overlays.dock,
                        self.settings.help_dock,
                        &ctx,
                    );
                }
            }
        }
        if let Some(focus) = self.overlays.quit_asked {
            let question = self.quit_question(focus);
            ctx.keys_covered = false;
            self.overlays.modal_footer =
                overlay::draw(frame, area, &question, &BoardView::None, &ctx);
        }
    }
}
