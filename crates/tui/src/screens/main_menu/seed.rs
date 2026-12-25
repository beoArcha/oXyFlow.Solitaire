//! The typing page of the seed screen (after a game is chosen): a field for a decimal seed typed
//! as digits, the validation of what was typed, and the two buttons that submit or leave it. Tab
//! visits the field, Continue and Back in that order and wraps. Typed characters go to the field
//! only while the field has the focus.

#[cfg(feature = "dev")]
mod targets;

use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent};
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::BUTTON_GAP;
use crate::action::Nav;
use crate::i18n::{t, t_keys};
use crate::mouse::{contains, left_press};
use crate::screens::ViewCtx;
use crate::text::{columns_of, pad_right};
use crate::theme::Token;
use crate::widgets::focus::{button_style, marker, step, tab_forward};

/// Columns the seed field pads its text to; a longer text widens the field.
const FIELD_WIDTH: usize = 22;
/// Longest seed text the field accepts, in characters.
const MAX_SEED_LENGTH: usize = 32;
/// Marker drawn after the seed text while the field has the focus.
const CARET: &str = "_";

/// Why typed text is not a seed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedError {
    Empty,
    NotNumeric,
    OutOfRange,
}

impl SeedError {
    /// Localization key of the message shown under the field.
    pub const fn message_key(self) -> &'static str {
        match self {
            SeedError::Empty => "menu.seed.error_empty",
            SeedError::NotNumeric => "menu.seed.error_not_numeric",
            SeedError::OutOfRange => "menu.seed.error_out_of_range",
        }
    }
}

/// Parses typed text as a decimal `u64`.
pub fn parse_seed(text: &str) -> Result<u64, SeedError> {
    if text.is_empty() {
        return Err(SeedError::Empty);
    }
    if !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(SeedError::NotNumeric);
    }
    text.parse::<u64>().map_err(|_| SeedError::OutOfRange)
}

/// What the seed stage asks the menu to do after an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Stay,
    Back,
    Submit(u64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Continue,
    Back,
}

/// An element of the seed stage that can have the focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stop {
    Field,
    Button(Button),
}

/// The focus ring of the stage, in the order Tab visits it.
const STOPS: [Stop; 3] = [
    Stop::Field,
    Stop::Button(Button::Continue),
    Stop::Button(Button::Back),
];
/// Index of Continue in [`STOPS`].
const CONTINUE: usize = 1;
/// Index of Back in [`STOPS`].
const BACK: usize = 2;

/// The seed text, the message about the last rejected input, the focus (an index into [`STOPS`])
/// and the button rectangles of the last frame.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SeedField {
    text: String,
    error: Option<SeedError>,
    focus: usize,
    field: Option<Rect>,
    buttons: Vec<(Button, Rect)>,
}

impl SeedField {
    /// Whether the field has the focus, so that typed characters are its text.
    pub fn captures_text(&self) -> bool {
        self.stop() == Stop::Field
    }

    /// The stop with the focus: the field is row 0, Continue row 1 and Back row 2.
    pub(super) fn focus_row(&self) -> usize {
        match self.stop() {
            Stop::Field => 0,
            Stop::Button(Button::Continue) => 1,
            Stop::Button(Button::Back) => 2,
        }
    }

    #[cfg(feature = "dev")]
    pub(super) fn dev_focus(&self) -> (&'static str, Option<&'static str>) {
        let target = match self.stop() {
            Stop::Field => "field",
            Stop::Button(Button::Continue) => "continue",
            Stop::Button(Button::Back) => "back",
        };
        (target, self.error.map(SeedError::message_key))
    }

    fn stop(&self) -> Stop {
        STOPS.get(self.focus).copied().unwrap_or(Stop::Field)
    }

    /// Handles a key press. Tab and Shift+Tab move the focus. With the field focused, characters
    /// are typed, Backspace or Delete deletes and Enter submits; with a button focused, Enter or
    /// Space presses it and Left and Right switch between the two buttons.
    pub fn handle_key(&mut self, key: &KeyEvent, action: Option<Nav>) -> Step {
        if let Some(forward) = action.and_then(tab_forward) {
            self.focus = step(self.focus, STOPS.len(), forward);
            return Step::Stay;
        }
        match self.stop() {
            Stop::Field => self.type_key(key),
            Stop::Button(button) => match action {
                Some(Nav::Select) => self.press(button),
                Some(Nav::Left | Nav::Right) => {
                    self.focus = if self.focus == CONTINUE {
                        BACK
                    } else {
                        CONTINUE
                    };
                    Step::Stay
                }
                Some(
                    Nav::Up
                    | Nav::Down
                    | Nav::FocusNext
                    | Nav::FocusPrevious
                    | Nav::Back
                    | Nav::PageUp
                    | Nav::PageDown
                    | Nav::Home
                    | Nav::End
                    | Nav::Quit
                    | Nav::ForceQuit
                    | Nav::Help
                    | Nav::Rules,
                )
                | None => Step::Stay,
            },
        }
    }

    fn type_key(&mut self, key: &KeyEvent) -> Step {
        match key.code {
            KeyCode::Enter => self.submit(),
            KeyCode::Backspace | KeyCode::Delete => {
                self.text.pop();
                self.error = None;
                Step::Stay
            }
            KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                if self.text.chars().count() < MAX_SEED_LENGTH {
                    self.text.push(c);
                }
                self.error = None;
                Step::Stay
            }
            _ => Step::Stay,
        }
    }

    /// Handles a click on the field or one of the buttons: the field takes the focus, the button
    /// takes the focus and is pressed.
    pub fn handle_mouse(&mut self, event: &MouseEvent) -> Step {
        let Some(cell) = left_press(event) else {
            return Step::Stay;
        };
        if self.field.is_some_and(|area| contains(area, cell)) {
            self.focus_on(Stop::Field);
            return Step::Stay;
        }
        let Some(button) = self
            .buttons
            .iter()
            .find(|(_, area)| contains(*area, cell))
            .map(|(button, _)| *button)
        else {
            return Step::Stay;
        };
        self.focus_on(Stop::Button(button));
        self.press(button)
    }

    fn focus_on(&mut self, stop: Stop) {
        if let Some(index) = STOPS.iter().position(|candidate| *candidate == stop) {
            self.focus = index;
        }
    }

    fn press(&mut self, button: Button) -> Step {
        match button {
            Button::Continue => self.submit(),
            Button::Back => Step::Back,
        }
    }

    fn submit(&mut self) -> Step {
        match parse_seed(&self.text) {
            Ok(seed) => Step::Submit(seed),
            Err(error) => {
                self.error = Some(error);
                Step::Stay
            }
        }
    }

    /// Draws the title, the prompt, the field, the message, the buttons and the key line. While
    /// `muted` (a docked pane holds the focus) the field and the buttons keep their markers but
    /// lose the focus style.
    pub fn draw(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        ctx: &ViewCtx<'_>,
        title: &str,
        muted: bool,
    ) {
        let [
            _,
            title_area,
            _,
            prompt_area,
            field_area,
            error_area,
            _,
            buttons_area,
            _,
            keys_area,
        ] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Fill(2),
            Constraint::Length(1),
        ])
        .areas(area);
        let accent = ctx.theme.style(Token::Accent, Token::Background);
        draw_line(frame, title_area, title, accent);
        draw_line(frame, prompt_area, &t("menu.seed.prompt"), ctx.theme.base());
        self.draw_field(frame, field_area, ctx, muted);
        let message = self.error.map(|error| t(error.message_key()).into_owned());
        draw_line(
            frame,
            error_area,
            message.as_deref().unwrap_or(""),
            ctx.theme.style(Token::Error, Token::Background),
        );
        self.draw_buttons(frame, buttons_area, ctx, muted);
        if !ctx.keys_covered {
            draw_line(
                frame,
                keys_area,
                &t_keys("menu.seed.keys"),
                ctx.theme.style(Token::TextMuted, Token::Background),
            );
        }
    }

    fn draw_field(&mut self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>, muted: bool) {
        let focused = self.stop() == Stop::Field;
        let caret = if focused { CARET } else { "" };
        let shown = format!("{}{caret}", self.text);
        let field = format!(
            "{} [ {}]",
            marker(ctx, focused),
            pad_right(&shown, FIELD_WIDTH)
        );
        let width = columns_of(&field);
        let x = area.x + area.width.saturating_sub(width) / 2;
        self.field = Some(Rect::new(x, area.y, width, 1));
        let style = if focused && !muted {
            ctx.theme.focus()
        } else if focused {
            ctx.theme.style(Token::TextMuted, Token::Background)
        } else {
            ctx.theme.base()
        };
        draw_line(frame, area, &field, style);
    }

    fn draw_buttons(&mut self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>, muted: bool) {
        let labels = [
            (Button::Continue, t("menu.seed.continue")),
            (Button::Back, t("menu.seed.back")),
        ];
        let texts: Vec<(Button, String)> = labels
            .iter()
            .map(|(button, label)| {
                let focused = self.stop() == Stop::Button(*button);
                (*button, format!("{} [ {label} ]", marker(ctx, focused)))
            })
            .collect();
        let widths: Vec<u16> = texts.iter().map(|(_, text)| columns_of(text)).collect();
        let gap_width = columns_of(BUTTON_GAP);
        let total = widths.iter().sum::<u16>() + gap_width;
        let mut x = area.x + area.width.saturating_sub(total) / 2;
        self.buttons.clear();
        for ((button, _), width) in texts.iter().zip(&widths) {
            self.buttons
                .push((*button, Rect::new(x, area.y, *width, 1)));
            x = x.saturating_add(width + gap_width);
        }
        let spans: Vec<Span> = texts
            .iter()
            .enumerate()
            .flat_map(|(index, (button, text))| {
                let gap = if index == 0 { "" } else { BUTTON_GAP };
                let focused = self.stop() == Stop::Button(*button);
                [
                    Span::raw(gap),
                    Span::styled(text.clone(), button_style(ctx, focused && !muted)),
                ]
            })
            .collect();
        frame.render_widget(
            Paragraph::new(Line::from(spans)).alignment(Alignment::Center),
            area,
        );
    }
}

fn draw_line(frame: &mut Frame, area: Rect, text: &str, style: Style) {
    let line = Line::styled(text.to_owned(), style);
    frame.render_widget(Paragraph::new(line).alignment(Alignment::Center), area);
}
