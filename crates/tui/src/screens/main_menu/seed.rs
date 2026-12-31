//! The typing page of the seed screen (after a game is chosen): a field for a decimal seed typed
//! as digits, the validation of what was typed, and the two buttons that submit or leave it. Tab
//! visits the field, Continue and Back in that order and wraps. Typed characters go to the field
//! only while the field has the focus.

#[cfg(feature = "dev")]
mod targets;

mod field;

use std::time::Duration;

use oxysol_core::Variant;
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::BUTTON_GAP;
use crate::action::Nav;
use crate::clipboard::{DealError, MAX_DEAL_TEXT};
use crate::clock::Instant;
use crate::game_ui::variant_label_key;
use crate::i18n::{t, tf};
use crate::text::{columns_of, pad_right};
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::controls::heading::draw_screen_title;
use crate::widgets::controls::keys::{BUTTONS_KEY, CHOOSE_KEY, KeyLine, NEXT_FIELD_KEY};
use crate::widgets::controls::{Ground, button};
use crate::widgets::focus::marker;
use crate::widgets::footer::FooterMap;

/// Columns the seed field pads its text to; a longer text widens the field.
const FIELD_WIDTH: usize = 22;
/// Longest seed or copied-deal text the field accepts, in characters.
const MAX_FIELD_LENGTH: usize = MAX_DEAL_TEXT;
/// How long an incomplete single-key paste prefix waits for the next key.
const PASTE_PREFIX_TIMEOUT: Duration = Duration::from_millis(500);
/// Longest gap between keys that still belong to one key-by-key paste.
const KEY_PASTE_BURST: Duration = Duration::from_millis(100);
/// Marker drawn at the caret position while the field has the focus.
const CARET: &str = "_";

const TITLE_ROWS: u16 = 1;
const PROMPT_ROWS: u16 = 1;
const FIELD_ROWS: u16 = 1;
const ERROR_ROWS: u16 = 1;
const GAP_ROWS: u16 = 1;
const BUTTON_ROWS: u16 = 1;
const FOOTER_ROWS: u16 = 1;
/// Rows of the typing page besides the title and the footer: prompt, field, message, gap, buttons.
const CONTENT_ROWS: u16 = PROMPT_ROWS + FIELD_ROWS + ERROR_ROWS + GAP_ROWS + BUTTON_ROWS;

/// What the seed stage asks the menu to do after an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Stay,
    Back,
    Submit { variant: Option<Variant>, seed: u64 },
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
    error: Option<DealError>,
    pending: String,
    pending_at: Option<Instant>,
    pending_fast: bool,
    deal_before: Option<(String, usize)>,
    deal_at: Option<Instant>,
    refused_at: Option<Instant>,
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
        (target, self.error.map(DealError::message_key))
    }

    fn stop(&self) -> Stop {
        STOPS.get(self.focus).copied().unwrap_or(Stop::Field)
    }
}

impl SeedField {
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
        let spare = area
            .height
            .saturating_sub(TITLE_ROWS + CONTENT_ROWS + FOOTER_ROWS);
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
            Constraint::Length(TITLE_ROWS),
            Constraint::Length(spare / 2),
            Constraint::Length(PROMPT_ROWS),
            Constraint::Length(FIELD_ROWS),
            Constraint::Length(ERROR_ROWS),
            Constraint::Length(GAP_ROWS),
            Constraint::Length(BUTTON_ROWS),
            Constraint::Fill(1),
            Constraint::Length(FOOTER_ROWS),
        ])
        .areas(area);
        draw_screen_title(frame, title_area, title, ctx);
        draw_line(frame, prompt_area, &t("menu.seed.prompt"), ctx.theme.base());
        self.draw_field(frame, field_area, ctx, muted);
        let (message, style) = match self.error {
            Some(error) => (
                t(error.message_key()).into_owned(),
                ctx.theme.style(Token::Error, Token::Background),
            ),
            None => match self.deal_variant() {
                Some(variant) => {
                    let game = t(&variant_label_key(variant)).into_owned();
                    (
                        tf("menu.seed.pasted_deal", &[("game", game.as_str())]),
                        ctx.theme.base(),
                    )
                }
                None => (String::new(), ctx.theme.base()),
            },
        };
        draw_line(frame, error_area, &message, style);
        self.draw_buttons(frame, buttons_area, ctx);
        self.key_line().draw(frame, keys_area, Ground::Screen, ctx)
    }

    /// The keys of the page that the Back button does not name. In the field `?` is text, so help has
    /// another key there.
    fn key_line(&self) -> KeyLine {
        let help = t(Nav::Help.label_key());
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
