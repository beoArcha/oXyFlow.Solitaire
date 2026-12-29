//! A button: `[ Yes ]`, and `► Yes ◄` in bold reverse video while it has the focus. Both forms have
//! the same width, so nothing moves with the focus. `( Yes )` cannot be used now.

use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Rect};
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Widget};

use super::Ground;
use super::keys::{labelled, names};
use crate::action::Action;
use crate::input::KeySpec;
use crate::text::columns_of;
use crate::theme::Token;
use crate::view::ViewCtx;

/// Columns a button adds to its label.
const FRAME_COLUMNS: u16 = 4;
/// Buttons in the first row when one row is too narrow for all of them.
const FIRST_ROW_BUTTONS: usize = 3;

/// Where the focus is, seen from one button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    /// On this button.
    Here,
    /// On this button once the window that has the keys gives them back.
    Waiting,
    /// On something else.
    Elsewhere,
}

impl Focus {
    /// The focus of a button that has it or does not.
    pub const fn given(focused: bool) -> Self {
        if focused { Self::Here } else { Self::Elsewhere }
    }

    /// The focus while a window above takes the keys.
    const fn covered(self) -> Self {
        match self {
            Self::Here | Self::Waiting => Self::Waiting,
            Self::Elsewhere => Self::Elsewhere,
        }
    }
}

/// The word on a button and the key that presses it without the focus, if it has one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Button {
    word: String,
    key: Option<String>,
}

impl Button {
    /// A button that only the focus and the mouse press.
    pub fn new(word: impl Into<String>) -> Self {
        Self {
            word: word.into(),
            key: None,
        }
    }

    /// A button that the key of `action` presses too.
    pub fn with_key(action: impl Into<Action>, word: impl Into<String>) -> Self {
        Self::with_keys(&[action.into()], word)
    }

    /// A button that the key of each of `actions` presses.
    pub fn with_keys(actions: &[Action], word: impl Into<String>) -> Self {
        Self {
            word: word.into(),
            key: names(actions),
        }
    }

    /// A button with a `key` that only its own window knows, so the key table does not name it.
    pub fn with_own_key(key: KeySpec, word: impl Into<String>) -> Self {
        Self {
            word: word.into(),
            key: Some(key.display()),
        }
    }

    /// The word on the button, without its key.
    pub fn word(&self) -> &str {
        &self.word
    }

    /// The key and the word, as the button shows them.
    pub fn label(&self) -> String {
        self.key
            .as_ref()
            .map_or_else(|| self.word.clone(), |key| labelled(key, &self.word))
    }

    /// Columns the button takes.
    pub fn width(&self) -> u16 {
        columns_of(&self.label()).saturating_add(FRAME_COLUMNS)
    }

    /// Draws the button in `rect`, which is [`Button::width`] columns wide. While a window above
    /// takes the keys, the button keeps its width, does not name its key and waits for the focus.
    pub fn draw(
        &self,
        frame: &mut Frame,
        rect: Rect,
        focus: Focus,
        ground: Ground,
        ctx: &ViewCtx<'_>,
    ) {
        self.draw_to(frame.buffer_mut(), rect, focus, ground, ctx);
    }

    /// Like [`Button::draw`] but writes directly to `buf`.
    pub fn draw_to(
        &self,
        buf: &mut Buffer,
        rect: Rect,
        focus: Focus,
        ground: Ground,
        ctx: &ViewCtx<'_>,
    ) {
        let label = self.label();
        let (shown, focus) = if ctx.keys_covered {
            (
                centred(&self.word, crate::text::width(&label)),
                focus.covered(),
            )
        } else {
            (label, focus)
        };
        let style = match focus {
            Focus::Here => ctx.theme.focused_button(),
            Focus::Waiting | Focus::Elsewhere => ctx.theme.style(Token::Accent, ground.token()),
        };
        let line = Line::styled(framed(&shown, focus, ctx), style);
        Paragraph::new(line)
            .alignment(Alignment::Center)
            .render(rect, buf);
    }

    /// Draws the button as one that cannot be used now, centred in the `rect` it has when it can.
    pub fn draw_unavailable(
        &self,
        frame: &mut Frame,
        rect: Rect,
        ground: Ground,
        ctx: &ViewCtx<'_>,
    ) {
        let style = ctx.theme.style(Token::TextMuted, ground.token());
        let line = Line::styled(self.unavailable(), style);
        frame.render_widget(Paragraph::new(line), self.unavailable_place(rect));
    }

    /// The cells of `rect` that [`Button::draw_unavailable`] fills.
    pub fn unavailable_place(&self, rect: Rect) -> Rect {
        centred_in(rect, columns_of(&self.unavailable()))
    }

    /// What [`Button::draw_unavailable`] shows.
    pub fn unavailable(&self) -> String {
        format!("( {} )", self.word)
    }
}

/// Columns that buttons of `widths` take in one row with `gap` columns between them.
pub fn row_width(widths: &[u16], gap: u16) -> u16 {
    let gaps = u16::try_from(widths.len().saturating_sub(1)).unwrap_or(0);
    widths.iter().sum::<u16>().saturating_add(gap * gaps)
}

/// `widths` in one row, or in two when one row is wider than `max_width`.
pub fn split_rows(widths: &[u16], gap: u16, max_width: u16) -> Vec<&[u16]> {
    if row_width(widths, gap) <= max_width || widths.len() <= FIRST_ROW_BUTTONS {
        return vec![widths];
    }
    let (first, second) = widths.split_at(FIRST_ROW_BUTTONS);
    vec![first, second]
}

/// The places of the buttons in `area`, one centred row of them under the other.
pub fn place(area: Rect, rows: &[&[u16]], gap: u16) -> Vec<Rect> {
    let mut places = Vec::new();
    for (y, widths) in (area.y..area.bottom()).zip(rows) {
        let spare = area.width.saturating_sub(row_width(widths, gap));
        let mut x = area.x.saturating_add(spare / 2);
        for width in *widths {
            places.push(Rect::new(x, y, *width, 1).intersection(area));
            x = x.saturating_add(*width).saturating_add(gap);
        }
    }
    places
}

/// The middle `columns` of `rect`.
pub fn centred_in(rect: Rect, columns: u16) -> Rect {
    let width = columns.min(rect.width);
    let x = rect.x.saturating_add((rect.width - width) / 2);
    Rect { x, width, ..rect }
}

fn centred(word: &str, columns: usize) -> String {
    let spare = columns.saturating_sub(crate::text::width(word));
    let left = spare / 2;
    format!("{}{word}{}", " ".repeat(left), " ".repeat(spare - left))
}

fn framed(label: &str, focus: Focus, ctx: &ViewCtx<'_>) -> String {
    match focus {
        Focus::Here | Focus::Waiting => {
            let (left, right) = (ctx.glyphs.focus_left, ctx.glyphs.focus_right);
            format!("{left} {label} {right}")
        }
        Focus::Elsewhere => format!("[ {label} ]"),
    }
}
