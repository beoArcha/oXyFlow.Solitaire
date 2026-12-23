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
use crate::screens::board::{Answers, BoardScreen};
use crate::screens::{Effect, ViewCtx};
use crate::settings::Aid;
use crate::theme::Token;
use crate::widgets::text::width as text_width;

/// The ring index of the first button, right after the aid rows.
pub(super) const BUTTON_START: usize = AID_START + Aid::ALL.len();

/// One of the action buttons of the dialog, in the order they are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum QuickButton {
    NewGame,
    Restart,
    Winnable,
    BestMove,
    Close,
}

impl QuickButton {
    /// Every button, in the order they are drawn.
    pub(super) const ALL: [Self; 5] = [
        Self::NewGame,
        Self::Restart,
        Self::Winnable,
        Self::BestMove,
        Self::Close,
    ];

    const WITHOUT_BEST_MOVE: [Self; 4] =
        [Self::NewGame, Self::Restart, Self::Winnable, Self::Close];

    /// The buttons shown for the current `best_move` switch.
    pub(super) const fn visible(best_move: bool) -> &'static [Self] {
        if best_move {
            &Self::ALL
        } else {
            &Self::WITHOUT_BEST_MOVE
        }
    }

    /// The index of this button in the focus ring of the dialog.
    pub(super) const fn index(self) -> usize {
        BUTTON_START
            + match self {
                Self::NewGame => 0,
                Self::Restart => 1,
                Self::Winnable => 2,
                Self::BestMove => 3,
                Self::Close => 4,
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
            BoardCommand::BestMove => Some(Self::BestMove),
            BoardCommand::Stock
            | BoardCommand::Redeal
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
            Self::BestMove => Some(BoardCommand::BestMove),
            Self::Close => None,
        }
    }

    /// The effect of the board command behind `action`, when that button is visible.
    pub(super) fn effect_for(action: Option<Action>, best_move: bool) -> Option<Effect> {
        match action {
            Some(Action::Board(command)) => {
                let button = Self::from_command(command)?;
                if button == Self::BestMove && !best_move {
                    return None;
                }
                Some(button.effect())
            }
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
    pub(super) fn at_point(geometry: &Geometry, cell: (u16, u16), best_move: bool) -> Option<Self> {
        dialog::button_at(geometry, cell)
            .and_then(|offset| Self::visible(best_move).get(offset).copied())
    }

    /// What pressing this button does, the same as pressing its key on the board.
    pub(super) fn effect(self) -> Effect {
        match self.command() {
            Some(command) => Effect::Board(BoardInput::Command(command)),
            None => Effect::None,
        }
    }

    #[cfg(feature = "dev")]
    pub(super) const fn dev_id(self) -> &'static str {
        match self {
            Self::NewGame => "new_game",
            Self::Restart => "restart",
            Self::Winnable => "winnable",
            Self::BestMove => "best_move",
            Self::Close => "close",
        }
    }

    const fn word_key(self) -> &'static str {
        match self {
            Self::NewGame => "board.moves.label.new_game",
            Self::Restart => "board.moves.label.restart",
            Self::Winnable => "board.moves.label.winnable",
            Self::BestMove => "board.moves.label.best_move",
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
            Self::NewGame | Self::Restart | Self::Winnable | Self::BestMove => tf(
                "board.options.button",
                &[("label", &t(self.word_key())), ("key", &key)],
            ),
        }
    }

    /// The visible buttons as drawn, the focused one marked.
    pub(super) fn buttons(focus: usize, best_move: bool) -> Vec<Button> {
        Self::visible(best_move)
            .iter()
            .map(|button| Button {
                label: button.label(),
                focused: focus == button.index(),
            })
            .collect()
    }

    /// The ring index of the neighbouring visible button in `forward` direction, stopping at the
    /// ends.
    pub(super) fn sideways(self, forward: bool, best_move: bool) -> usize {
        let visible = Self::visible(best_move);
        let Some(offset) = visible.iter().position(|button| *button == self) else {
            return self.index();
        };
        let last = visible.len() - 1;
        let next = if forward {
            offset.saturating_add(1).min(last)
        } else {
            offset.saturating_sub(1)
        };
        visible.get(next).copied().unwrap_or(self).index()
    }
}

/// Buttons kept on the top row when the button bar wraps onto two rows on narrow terminals.
const TOP_ROW_BUTTONS: usize = 3;
/// Rows reserved for the border (top and bottom).
const FRAME_BORDER_ROWS: u16 = 2;
/// Rows reserved for a single button row and its gap above.
const SINGLE_BUTTON_ROWS: u16 = 2;
/// Rows reserved for two button rows and their gap above.
const DOUBLE_BUTTON_ROWS: u16 = 3;

fn row_rects(
    inner: Rect,
    y: u16,
    buttons: &[Button],
    scale: crate::layout::DialogScale,
) -> Vec<Rect> {
    let row_width = dialog::buttons_width(buttons, scale);
    let spare = inner.width.saturating_sub(row_width);
    let mut x = inner.x.saturating_add(spare / 2);
    buttons
        .iter()
        .map(|button| {
            let width = dialog::columns_of(&button.label).saturating_add(scale.marker_columns);
            let rect = Rect::new(x, y, width, 1).intersection(inner);
            x = x.saturating_add(width).saturating_add(scale.button_gap);
            rect
        })
        .collect()
}

/// The width of the dialog box at `scale` for `buttons`, wrapping to two rows when one row does
/// not fit `max_width`.
pub(super) fn box_width_for(scale: &Scale, buttons: &[Button], max_width: u16) -> (u16, bool) {
    let single =
        dialog::buttons_width(buttons, scale.dialog).saturating_add(dialog::BORDER_COLUMNS);
    if single <= max_width || buttons.len() <= TOP_ROW_BUTTONS {
        return (scale.quick_options.box_width.max(single), false);
    }
    let (top, bottom) = buttons.split_at(TOP_ROW_BUTTONS);
    let top_w = dialog::buttons_width(top, scale.dialog).saturating_add(dialog::BORDER_COLUMNS);
    let bottom_w =
        dialog::buttons_width(bottom, scale.dialog).saturating_add(dialog::BORDER_COLUMNS);
    (scale.quick_options.box_width.max(top_w).max(bottom_w), true)
}

/// The box of the dialog, centered in `area` at `size`. Wraps the button bar cleanly onto two
/// rows when the single row would exceed `area.width` (e.g. long translations at 100 columns).
pub(super) fn geometry_for(area: Rect, state: &QuickOptions, size: InterfaceSize) -> Geometry {
    let best_move = state.aids.best_move;
    let buttons = QuickButton::buttons(state.focus, best_move);
    let resolved = size.fit(|scale| {
        let (width, _) = box_width_for(scale, &buttons, area.width);
        width <= area.width
    });
    let scale = resolved.scale();
    let (wanted, wrapped) = box_width_for(scale, &buttons, area.width);
    if !wrapped {
        return dialog::boxed_for(area, wanted.min(area.width), BODY_ROWS, &buttons, resolved);
    }
    let button_rows = DOUBLE_BUTTON_ROWS;
    let frame = dialog::centered(
        area,
        wanted.min(area.width),
        BODY_ROWS + FRAME_BORDER_ROWS + button_rows,
    );
    let inner = Rect::new(
        frame.x + 1,
        frame.y + 1,
        frame.width.saturating_sub(dialog::BORDER_COLUMNS),
        frame.height.saturating_sub(FRAME_BORDER_ROWS),
    );
    let body = Rect::new(
        inner.x,
        inner.y,
        inner.width,
        inner.height.saturating_sub(button_rows),
    );
    let (top, bottom) = buttons.split_at(TOP_ROW_BUTTONS);
    let mut rects = row_rects(
        inner,
        inner.bottom().saturating_sub(SINGLE_BUTTON_ROWS),
        top,
        scale.dialog,
    );
    rects.extend(row_rects(
        inner,
        inner.bottom().saturating_sub(1),
        bottom,
        scale.dialog,
    ));
    Geometry {
        frame,
        body,
        buttons: rects,
    }
}

/// Both answers in one row of `width` columns; when they do not fit in full, each says its level and
/// leaves the word for a win to its sign.
fn answers_text(board: &BoardScreen, glyphs: &Glyphs, now: Instant, width: usize) -> String {
    if !board.winnable_available() {
        return t("board.status.winnable_off").into_owned();
    }
    let full = joined(board.answers(glyphs, now));
    if text_width(&full) <= width {
        full
    } else {
        joined(board.short_answers(glyphs, now))
    }
}

fn joined(answers: Answers) -> String {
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
            answers_text(board, ctx.glyphs, ctx.now, usize::from(area.width)),
            ctx.theme.style(Token::Text, Token::Surface),
        )),
        area,
    );
}
