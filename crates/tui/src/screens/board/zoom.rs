//! Zoom on the board: the keys `]`, `[` and `0`, and Ctrl+mouse wheel where the terminal delivers
//! it, change the card size setting. The step is decided by the pure `settings::zoom_step` from the
//! size on the board now and the largest size that fits, so a key always changes what the player
//! sees or says why it cannot.

use ratatui::crossterm::event::{KeyModifiers, MouseEvent, MouseEventKind};

use super::{BoardScreen, status};
use crate::action::{BoardCommand, BoardInput};
use crate::game_ui::family_ui;
use crate::i18n::{t, tf};
use crate::layout::{self, CardSize};
use crate::screens::Effect;
use crate::settings::{CardSizeSetting, Zoom, Zoomed, zoom_step};

impl BoardScreen {
    /// The zoom key action of a wheel turn with Ctrl held: up zooms in, down zooms out.
    pub(super) fn wheel_zoom(&self, event: &MouseEvent) -> Option<BoardInput> {
        if !event.modifiers.contains(KeyModifiers::CONTROL) {
            return None;
        }
        match event.kind {
            MouseEventKind::ScrollUp => Some(BoardInput::Command(BoardCommand::ZoomIn)),
            MouseEventKind::ScrollDown => Some(BoardInput::Command(BoardCommand::ZoomOut)),
            _ => None,
        }
    }

    /// Handles a zoom action. The setting changes through [`Effect::CardSize`]; at the limit of what
    /// the window allows the event slot says so and nothing changes.
    pub(super) fn zoom(&mut self, action: BoardCommand) -> Effect {
        let zoom = match action {
            BoardCommand::ZoomIn => Zoom::In,
            BoardCommand::ZoomOut => Zoom::Out,
            BoardCommand::ZoomAuto => return self.zoom_auto(),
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
            | BoardCommand::Menu
            | BoardCommand::CopySeed
            | BoardCommand::Export => return Effect::None,
        };
        let Some((shown, largest)) = self.card_sizes() else {
            return Effect::None;
        };
        match zoom_step(shown, largest, zoom) {
            Zoomed::To(size) => Effect::CardSize(size),
            Zoomed::AtLimit => {
                self.set_message(match zoom {
                    Zoom::In => status::ZOOM_LARGEST,
                    Zoom::Out => status::ZOOM_SMALLEST,
                });
                Effect::None
            }
        }
    }

    fn zoom_auto(&mut self) -> Effect {
        self.set_message(status::ZOOM_AUTO);
        if self.drawn.card_size == CardSizeSetting::Auto {
            Effect::None
        } else {
            Effect::CardSize(CardSizeSetting::Auto)
        }
    }

    /// The card size on the board now and the largest size that fits the window.
    fn card_sizes(&self) -> Option<(CardSize, CardSize)> {
        let session = self.session.as_ref()?;
        let piles = session.game().piles();
        let room = layout::Room {
            area: self.chrome().body,
            margin: self.drawn.aura_rings,
        };
        let shown = layout::compute_for_scale(
            family_ui(session.variant().family()).board,
            session.variant(),
            &piles,
            room,
            self.drawn.card_size.size(),
            self.drawn.low_vision,
            self.drawn.interface_size,
        );
        let largest = layout::compute_for_scale(
            family_ui(session.variant().family()).board,
            session.variant(),
            &piles,
            room,
            None,
            self.drawn.low_vision,
            self.drawn.interface_size,
        );
        Some((shown.card, largest.card))
    }

    /// The game information about the card size: the size on the board when the player chose one,
    /// marked `(auto)` when the window is too small for it and a smaller one is shown. The flag
    /// says whether the size shown fell back from the chosen one.
    pub(super) fn card_size_note(&self) -> Option<(String, bool)> {
        let chosen = self.drawn.card_size.size()?;
        let (shown, _) = self.card_sizes()?;
        let name = t(CardSizeSetting::of(shown).label_key()).into_owned();
        let fell_back = shown != chosen;
        let key = if fell_back {
            "board.header.card_size_auto"
        } else {
            "board.header.card_size"
        };
        Some((tf(key, &[("size", &name)]), fell_back))
    }
}
