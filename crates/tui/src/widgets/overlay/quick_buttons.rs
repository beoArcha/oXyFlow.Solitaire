//! The action buttons at the end of the quick options dialog: New game, Restart, Winnable? and
//! Close, in that order. A button does exactly what its board key does, through
//! [`Effect::Board`], so the board keeps the only copy of that logic.

use std::time::Instant;

use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::dialog::{self, Button, Geometry};
use super::quick_options::{AID_START, BODY_ROWS, QuickOptions};
use crate::action::{Action, BoardCommand, BoardInput, Nav};
use crate::glyphs::Glyphs;
use crate::i18n::{t, tf};
use crate::input::{binding_for, primary_key};
use crate::layout::{InterfaceSize, Scale};
use crate::screens::board::BoardScreen;
use crate::screens::{Effect, ViewCtx};
use crate::settings::Aid;
use crate::theme::Token;

/// The ring index of the first button, right after the aid rows.
pub(super) const BUTTON_START: usize = AID_START + Aid::ALL.len();

const FRAME_COLUMNS: u16 = 2;

/// One of the four buttons of the dialog, in the order they are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum QuickButton {
    NewGame,
    Restart,
    Winnable,
    Close,
}

impl QuickButton {
    /// Every button, in the order they are drawn.
    pub(super) const ALL: [Self; 4] = [Self::NewGame, Self::Restart, Self::Winnable, Self::Close];

    /// The index of this button in the focus ring of the dialog.
    pub(super) const fn index(self) -> usize {
        BUTTON_START
            + match self {
                Self::NewGame => 0,
                Self::Restart => 1,
                Self::Winnable => 2,
                Self::Close => 3,
            }
    }

    /// The button at a ring index, when the index is one of the buttons.
    pub(super) fn at(index: usize) -> Option<Self> {
        Self::ALL.into_iter().find(|button| button.index() == index)
    }

    /// The button of a board command, when the command has one.
    pub(super) fn from_command(command: BoardCommand) -> Option<Self> {
        match command {
            BoardCommand::NewGame => Some(Self::NewGame),
            BoardCommand::Restart => Some(Self::Restart),
            BoardCommand::Winnable => Some(Self::Winnable),
            BoardCommand::Stock
            | BoardCommand::QuickMove
            | BoardCommand::WasteQuickMove
            | BoardCommand::RunMore
            | BoardCommand::RunLess
            | BoardCommand::ZoomIn
            | BoardCommand::ZoomOut
            | BoardCommand::ZoomAuto
            | BoardCommand::Undo
            | BoardCommand::Redo
            | BoardCommand::Hint
            | BoardCommand::Finish
            | BoardCommand::Guide
            | BoardCommand::Moves
            | BoardCommand::Options
            | BoardCommand::Pause
            | BoardCommand::Menu
            | BoardCommand::CopySeed
            | BoardCommand::Export => None,
        }
    }

    const fn command(self) -> Option<BoardCommand> {
        match self {
            Self::NewGame => Some(BoardCommand::NewGame),
            Self::Restart => Some(BoardCommand::Restart),
            Self::Winnable => Some(BoardCommand::Winnable),
            Self::Close => None,
        }
    }

    /// The effect of the board command behind `action`, when that command has a button here.
    pub(super) fn effect_for(action: Option<Action>) -> Option<Effect> {
        match action {
            Some(Action::Board(command)) => Self::from_command(command).map(Self::effect),
            Some(
                Action::Nav(_)
                | Action::Dock(_)
                | Action::GameSelect(_)
                | Action::Settings(_)
                | Action::Stats(_)
                | Action::Work(_),
            )
            | None => None,
        }
    }

    /// The button under `cell` in `geometry`, when the cell lies on one.
    pub(super) fn at_point(geometry: &Geometry, cell: (u16, u16)) -> Option<Self> {
        dialog::button_at(geometry, cell).and_then(|offset| Self::ALL.get(offset).copied())
    }

    /// What pressing this button does, the same as pressing its key on the board.
    pub(super) fn effect(self) -> Effect {
        match self.command() {
            Some(command) => Effect::Board(BoardInput::Command(command)),
            None => Effect::None,
        }
    }

    const fn word_key(self) -> &'static str {
        match self {
            Self::NewGame => "board.moves.label.new_game",
            Self::Restart => "board.moves.label.restart",
            Self::Winnable => "board.moves.label.winnable",
            Self::Close => "help.rules.close",
        }
    }

    fn key_text(self) -> String {
        match self.command() {
            Some(command) => binding_for(command)
                .and_then(|binding| binding.keys.first())
                .map_or_else(String::new, |spec| match spec.code {
                    KeyCode::Char(c) => c.to_string(),
                    _ => spec.display(),
                }),
            None => primary_key(Nav::Back).unwrap_or_default(),
        }
    }

    /// The label of the button, with its key in brackets.
    pub(super) fn label(self) -> String {
        let key = self.key_text();
        match self {
            Self::Close => tf(self.word_key(), &[("key", &key)]),
            Self::NewGame | Self::Restart | Self::Winnable => tf(
                "board.options.button",
                &[("label", &t(self.word_key())), ("key", &key)],
            ),
        }
    }

    /// The four buttons as drawn, the focused one marked.
    pub(super) fn buttons(focus: usize) -> Vec<Button> {
        Self::ALL
            .iter()
            .map(|button| Button {
                label: button.label(),
                focused: focus == button.index(),
            })
            .collect()
    }

    /// The ring index of the neighbouring button in `forward` direction, stopping at the ends.
    pub(super) fn sideways(self, forward: bool) -> usize {
        let last = Self::ALL.len() - 1;
        let offset = self.index() - BUTTON_START;
        let next = if forward {
            offset.saturating_add(1).min(last)
        } else {
            offset.saturating_sub(1)
        };
        BUTTON_START + next
    }
}

/// The width of the dialog box at `scale`: the configured width, widened to what the button row
/// needs, so no button is cut off in any language.
pub(super) fn box_width(scale: &Scale) -> u16 {
    let dialog = scale.dialog;
    let count = u16::try_from(QuickButton::ALL.len()).unwrap_or(u16::MAX);
    let labels: u16 = QuickButton::ALL
        .iter()
        .map(|button| u16::try_from(button.label().chars().count()).unwrap_or(u16::MAX))
        .sum();
    let row = labels
        .saturating_add(count.saturating_mul(dialog.marker_columns))
        .saturating_add(dialog.button_gap.saturating_mul(count.saturating_sub(1)));
    scale
        .quick_options
        .box_width
        .max(row.saturating_add(FRAME_COLUMNS))
}

/// The box of the dialog, centered in `area` at `size`.
pub(super) fn geometry_for(area: Rect, state: &QuickOptions, size: InterfaceSize) -> Geometry {
    let resolved = size.fit(|scale| box_width(scale) <= area.width);
    let width = box_width(resolved.scale()).min(area.width);
    dialog::boxed_for(
        area,
        width,
        BODY_ROWS,
        &QuickButton::buttons(state.focus),
        resolved,
    )
}

fn answers_text(board: &BoardScreen, glyphs: &Glyphs, now: Instant) -> String {
    if !board.winnable_available() {
        return t("board.status.winnable_off").into_owned();
    }
    let answers = board.answers(glyphs, now);
    let separator = t("board.action.separator");
    match (answers.deal, answers.here) {
        (Some(deal), Some(here)) => format!("{deal}{separator}{here}"),
        (Some(deal), None) => deal,
        (None, Some(here)) => here,
        (None, None) => String::new(),
    }
}

/// Draws the answers of the winnable check in their reserved row.
pub(super) fn draw_answers(frame: &mut Frame, area: Rect, board: &BoardScreen, ctx: &ViewCtx<'_>) {
    frame.render_widget(
        Paragraph::new(Line::styled(
            answers_text(board, ctx.glyphs, ctx.now),
            ctx.theme.style(Token::Text, Token::Surface),
        )),
        area,
    );
}
