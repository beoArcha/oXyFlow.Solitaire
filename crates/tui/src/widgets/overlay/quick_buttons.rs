//! The action buttons at the end of the quick options dialog: New game, Restart, Winnable? and
//! Close, in that order. A button does exactly what its board key does, through
//! [`Effect::Board`], so the board keeps the only copy of that logic.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::dialog::{self, Geometry};
use super::quick_options::{AID_START, BODY_ROWS, QuickOptions, WinnableAnswers};
use crate::action::{Action, BoardCommand, BoardInput};
use crate::effect::Effect;
use crate::i18n::t;
use crate::layout::{InterfaceSize, Scale};
use crate::settings::Aid;
use crate::text::width as text_width;
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::controls::{Ground, button};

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
                | Action::Menu(_)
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
            Self::NewGame => crate::board_entries::NEW_GAME_LABEL_KEY,
            Self::Restart => crate::board_entries::RESTART_LABEL_KEY,
            Self::Winnable => crate::board_entries::WINNABLE_LABEL_KEY,
            Self::BestMove => "board.moves.label.best_move",
            Self::Close => super::CLOSE_KEY,
        }
    }

    /// The word on the button, without its key.
    pub(super) fn word(self) -> String {
        t(self.word_key()).into_owned()
    }

    /// The key of the button and its word, as the button shows them.
    #[cfg(test)]
    pub(super) fn label(self) -> String {
        self.button().label()
    }

    fn button(self) -> button::Button {
        match self.command() {
            Some(command) => button::Button::with_key(command, self.word()),
            None => super::help::close_button_of(BoardCommand::Options, false).face,
        }
    }

    /// The columns of the visible buttons.
    fn widths(best_move: bool) -> Vec<u16> {
        let visible = Self::visible(best_move).iter();
        visible.map(|shown| shown.button().width()).collect()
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

/// Columns beside a row of buttons: the border and one free column on each side.
const ROW_FRAME_COLUMNS: u16 = dialog::BORDER_COLUMNS + 2;
/// Rows reserved for the border (top and bottom).
const FRAME_BORDER_ROWS: u16 = 2;
/// The empty row above the buttons.
const BUTTON_GAP_ROWS: u16 = 1;

/// The width of the dialog box at `scale` for buttons of `widths`. While the buttons take two rows
/// the box keeps the width of one row as far as `max_width` goes, so that the values of the
/// options are not cut.
pub(super) fn box_width_for(scale: &Scale, widths: &[u16], max_width: u16) -> u16 {
    let gap = scale.dialog.button_gap;
    let framed = |row: &[u16]| button::row_width(row, gap).saturating_add(ROW_FRAME_COLUMNS);
    let rows = button::split_rows(widths, gap, max_width.saturating_sub(ROW_FRAME_COLUMNS));
    let widest = rows.into_iter().map(framed).max().unwrap_or(0);
    scale
        .quick_options
        .box_width
        .max(widest)
        .max(framed(widths).min(max_width))
}

/// The box of the dialog, centered in `area` at `size`. The buttons take two rows when one row
/// would be wider than `area` (e.g. long translations at 100 columns).
pub(super) fn geometry_for(area: Rect, state: &QuickOptions, size: InterfaceSize) -> Geometry {
    let widths = QuickButton::widths(state.aids.best_move);
    let resolved = size.fit(|scale| box_width_for(scale, &widths, area.width) <= area.width);
    let scale = resolved.scale();
    let gap = scale.dialog.button_gap;
    let room = area.width.saturating_sub(ROW_FRAME_COLUMNS);
    let rows = button::split_rows(&widths, gap, room);
    let button_rows = u16::try_from(rows.len()).unwrap_or(1);
    let below_body = BUTTON_GAP_ROWS + button_rows;
    let frame = dialog::centered(
        area,
        box_width_for(scale, &widths, area.width),
        BODY_ROWS + FRAME_BORDER_ROWS + below_body,
    );
    let inner = Rect::new(
        frame.x + 1,
        frame.y + 1,
        frame.width.saturating_sub(dialog::BORDER_COLUMNS),
        frame.height.saturating_sub(FRAME_BORDER_ROWS),
    );
    let body_rows = inner.height.saturating_sub(below_body);
    let bar = Rect {
        y: inner.bottom().saturating_sub(button_rows),
        height: button_rows,
        ..inner
    };
    Geometry {
        frame,
        body: Rect {
            height: body_rows,
            ..inner
        },
        buttons: button::place(bar, &rows, gap),
    }
}

/// Both answers in one row of `width` columns; when they do not fit in full, each says its level and
/// leaves the word for a win to its sign.
fn answers_text(answers: Option<&WinnableAnswers>, width: usize) -> String {
    match answers {
        None => t("board.status.winnable_off").into_owned(),
        Some(answers) if text_width(&answers.full) <= width => answers.full.clone(),
        Some(answers) => answers.short.clone(),
    }
}

/// Draws the answers of the winnable check in their reserved row.
pub(super) fn draw_answers(
    frame: &mut Frame,
    area: Rect,
    answers: Option<&WinnableAnswers>,
    ctx: &ViewCtx<'_>,
) {
    frame.render_widget(
        Paragraph::new(Line::styled(
            answers_text(answers, usize::from(area.width)),
            ctx.theme.style(Token::Text, Token::Surface),
        )),
        area,
    );
}

/// Draws the buttons in the places `geometry` gives them.
pub(super) fn draw_buttons(
    frame: &mut Frame,
    geometry: &Geometry,
    state: &QuickOptions,
    ctx: &ViewCtx<'_>,
) {
    let buttons = QuickButton::visible(state.aids.best_move);
    for (shown, rect) in buttons.iter().zip(&geometry.buttons) {
        let focus = button::Focus::given(state.focus == shown.index());
        shown
            .button()
            .draw(frame, *rect, focus, Ground::Window, ctx);
    }
}
