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
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::BUTTON_GAP;
use crate::action::Nav;
use crate::i18n::t;
use crate::mouse::{contains, left_press};
use crate::text::{columns_of, pad_right};
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::controls::heading::draw_screen_title;
use crate::widgets::controls::keys::{BUTTONS_KEY, CHOOSE_KEY, KeyLine, NEXT_FIELD_KEY};
use crate::widgets::controls::{Ground, button};
use crate::widgets::focus::{marker, step, tab_forward};
use crate::widgets::footer::FooterMap;

/// Columns the seed field pads its text to; a longer text widens the field.
const FIELD_WIDTH: usize = 22;
/// Longest seed text the field accepts, in characters.
const MAX_SEED_LENGTH: usize = 32;
/// Marker drawn at the caret position while the field has the focus.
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

impl Button {
    fn word(self) -> String {
        let key = match self {
            Self::Continue => "menu.seed.continue",
            Self::Back => "menu.seed.back",
        };
        t(key).into_owned()
    }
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
    caret: usize,
    error: Option<SeedError>,
    focus: usize,
    field: Option<Rect>,
    text_x: u16,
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

    /// Handles a key press. Tab and Shift+Tab move the focus. With the field focused, digits are
    /// inserted at the caret, Left/Right/Home/End move it, Backspace and Delete remove around it
    /// and Enter submits; with a button focused, Enter or Space presses it and Left and Right
    /// switch between the two buttons.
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
        if key.code == KeyCode::Enter {
            return self.submit();
        }
        if self.move_caret(key.code) {
            return Step::Stay;
        }
        self.edit_key(key);
        Step::Stay
    }

    fn move_caret(&mut self, code: KeyCode) -> bool {
        match code {
            KeyCode::Left => self.caret = self.caret.saturating_sub(1),
            KeyCode::Right => self.caret = (self.caret + 1).min(self.text.len()),
            KeyCode::Home => self.caret = 0,
            KeyCode::End => self.caret = self.text.len(),
            _ => return false,
        }
        true
    }

    fn edit_key(&mut self, key: &KeyEvent) {
        match key.code {
            KeyCode::Backspace => self.delete_before(),
            KeyCode::Delete => self.delete_at(),
            KeyCode::Char(c) if is_typed_key(key) => {
                if c.is_ascii_digit() {
                    self.insert_digit(c);
                } else {
                    self.error = Some(SeedError::NotNumeric);
                }
            }
            _ => {}
        }
    }

    fn insert_digit(&mut self, c: char) {
        if self.text.len() < MAX_SEED_LENGTH {
            let pos = self.caret.min(self.text.len());
            self.text.insert(pos, c);
            self.caret = pos + 1;
            self.error = None;
        }
    }

    fn delete_before(&mut self) {
        let pos = self.caret.min(self.text.len());
        if pos > 0 {
            self.caret = pos - 1;
            self.text.remove(self.caret);
            self.error = None;
        }
    }

    fn delete_at(&mut self) {
        let pos = self.caret.min(self.text.len());
        if pos < self.text.len() {
            self.text.remove(pos);
            self.error = None;
        }
    }

    /// Handles a click on the field or one of the buttons: the field takes the focus and puts the
    /// caret at the clicked place; the button takes the focus and is pressed.
    pub fn handle_mouse(&mut self, event: &MouseEvent) -> Step {
        let Some(cell) = left_press(event) else {
            return Step::Stay;
        };
        if self.field.is_some_and(|area| contains(area, cell)) {
            let was_focused = self.stop() == Stop::Field;
            let raw = usize::from(cell.0.saturating_sub(self.text_x));
            let index = if was_focused && raw > self.caret {
                raw - 1
            } else {
                raw
            };
            self.caret = index.min(self.text.len());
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

    /// Draws the title, the prompt, the field, the message, the buttons and the key line, whose mouse
    /// targets it returns. While `muted` (a docked pane or a window has the keys) the field keeps its
    /// marker but loses the focus style.
    pub fn draw(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        ctx: &ViewCtx<'_>,
        title: &str,
        muted: bool,
    ) -> FooterMap {
        let [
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
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Fill(2),
            Constraint::Length(1),
        ])
        .areas(area);
        draw_screen_title(frame, title_area, title, ctx);
        draw_line(frame, prompt_area, &t("menu.seed.prompt"), ctx.theme.base());
        self.draw_field(frame, field_area, ctx, muted);
        let message = self.error.map(|error| t(error.message_key()).into_owned());
        draw_line(
            frame,
            error_area,
            message.as_deref().unwrap_or(""),
            ctx.theme.style(Token::Error, Token::Background),
        );
        self.draw_buttons(frame, buttons_area, ctx);
        self.key_line().draw(frame, keys_area, Ground::Screen, ctx)
    }

    /// The keys of the page that the Back button does not name. In the field `?` is text, so help has
    /// another key there.
    fn key_line(&self) -> KeyLine {
        let help = t("help.action.help");
        let line = KeyLine::default();
        match self.stop() {
            Stop::Field => line
                .one(Nav::FocusNext, &t(BUTTONS_KEY))
                .may_drop()
                .one(Nav::Select, &Button::Continue.word())
                .one_beside_text(Nav::Help, &help),
            Stop::Button(button) => line
                .several(&[Nav::Left, Nav::Right], &t(CHOOSE_KEY))
                .one(Nav::FocusNext, &t(NEXT_FIELD_KEY))
                .may_drop()
                .one(Nav::Select, &button.word())
                .one(Nav::Help, &help),
        }
    }

    fn draw_field(&mut self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>, muted: bool) {
        let focused = self.stop() == Stop::Field;
        let pos = self.caret.min(self.text.len());
        let (before, after) = self.text.split_at(pos);
        let shown = if focused {
            format!("{before}{CARET}{after}")
        } else {
            self.text.clone()
        };
        let prefix = format!("{} [ ", marker(ctx, focused));
        let field = format!(
            "{} [ {}]",
            marker(ctx, focused),
            pad_right(&shown, FIELD_WIDTH)
        );
        let width = columns_of(&field);
        let x = area.x + area.width.saturating_sub(width) / 2;
        let rect = Rect::new(x, area.y, width, 1);
        self.field = Some(rect);
        self.text_x = x + columns_of(&prefix);
        let style = field_style(ctx, focused, muted);
        frame.render_widget(Paragraph::new(Line::styled(field, style)), rect);
    }

    fn draw_buttons(&mut self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        let shown = [
            (
                Button::Continue,
                button::Button::new(Button::Continue.word()),
            ),
            (
                Button::Back,
                button::Button::with_key(Nav::Back, Button::Back.word()),
            ),
        ];
        let widths = shown.each_ref().map(|(_, button)| button.width());
        let places = button::place(area, &[&widths], BUTTON_GAP);
        self.buttons.clear();
        for ((id, button), rect) in shown.into_iter().zip(places) {
            let focus = button::Focus::given(self.stop() == Stop::Button(id));
            button.draw(frame, rect, focus, Ground::Screen, ctx);
            self.buttons.push((id, rect));
        }
    }
}

fn is_typed_key(key: &KeyEvent) -> bool {
    !key.modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
}

fn field_style(ctx: &ViewCtx<'_>, focused: bool, muted: bool) -> Style {
    if !focused {
        ctx.theme.base()
    } else if muted {
        ctx.theme.style(Token::TextMuted, Token::Background)
    } else {
        ctx.theme.focus()
    }
}

fn draw_line(frame: &mut Frame, area: Rect, text: &str, style: Style) {
    let line = Line::styled(text.to_owned(), style);
    frame.render_widget(Paragraph::new(line).alignment(Alignment::Center), area);
}
