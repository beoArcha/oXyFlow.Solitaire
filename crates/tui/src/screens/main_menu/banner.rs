//! The inline box under the list of the main menu: a question with a button to agree and one to
//! decline, reachable by keyboard and mouse and marked without relying on colour. `offer.rs` says
//! what it asks.

use ratatui::Frame;
use ratatui::crossterm::event::MouseEvent;
use ratatui::layout::{Alignment, Margin, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::symbols::border;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};

use super::BUTTON_GAP;
use crate::action::Nav;
use crate::mouse::{contains, left_press};
use crate::screens::ViewCtx;
use crate::text::{columns_of as width_of, wrap};
use crate::theme::Token;
use crate::widgets::focus::marker;

/// Rows of the framed banner without its words (top border, buttons, bottom border).
const BASE_HEIGHT: u16 = 3;
/// Narrowest area in which the banner is drawn.
const MIN_WIDTH: u16 = 24;
/// Maximum width of the banner box.
const MAX_WIDTH: u16 = 78;
/// Minimum empty columns kept between the banner box and each edge of its area.
const EDGE_MARGIN: u16 = 2;
/// The border and one empty column on each side of the words.
const WORDS_MARGIN: u16 = 2;

const ASCII_BORDER: border::Set<'static> = border::Set {
    top_left: "+",
    top_right: "+",
    bottom_left: "+",
    bottom_right: "+",
    vertical_left: "|",
    vertical_right: "|",
    horizontal_top: "-",
    horizontal_bottom: "-",
};

/// What the banner says.
#[derive(Debug)]
pub(super) struct BannerText {
    /// Optional strip of season pictures centred on the top border.
    pub(super) title_strip: Option<String>,
    pub(super) prompt: String,
    /// More words under the question.
    pub(super) detail: Option<String>,
    pub(super) yes: String,
    pub(super) not_now: String,
}

fn box_width(area_width: u16) -> u16 {
    area_width.saturating_sub(EDGE_MARGIN * 2).min(MAX_WIDTH)
}

impl BannerText {
    /// The rows of the question and those of the detail, wrapped to the inside of the box.
    fn words(&self, area_width: u16) -> (Vec<String>, Vec<String>) {
        let inside = usize::from(box_width(area_width).saturating_sub(WORDS_MARGIN * 2));
        let detail = self.detail.as_deref().unwrap_or_default();
        (wrap(&self.prompt, inside), wrap(detail, inside))
    }

    /// Rows of the framed banner in an area of `area_width` columns.
    pub(super) fn height(&self, area_width: u16) -> u16 {
        let (prompt, detail) = self.words(area_width);
        let words = u16::try_from(prompt.len() + detail.len()).unwrap_or(u16::MAX);
        BASE_HEIGHT.saturating_add(words)
    }
}

/// One of the two buttons of the banner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BannerButton {
    Yes,
    NotNow,
}

impl BannerButton {
    pub(super) const fn toggled(self) -> Self {
        match self {
            Self::Yes => Self::NotNow,
            Self::NotNow => Self::Yes,
        }
    }
}

/// Hit rectangles and drawing of the banner.
#[derive(Debug, Default)]
pub(super) struct Banner {
    pub(super) yes: Rect,
    pub(super) not_now: Rect,
}

fn button_label(label: &str, focused: bool, ctx: &ViewCtx<'_>) -> String {
    format!("{} [ {} ]", marker(ctx, focused), label)
}

fn button_style(focused: bool, ctx: &ViewCtx<'_>) -> Style {
    if focused {
        ctx.theme.focused_button()
    } else {
        ctx.theme.style(Token::Accent, Token::Surface)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum BannerOutcome {
    Stay,
    Answer(bool),
    LeaveToMenu,
    LeaveAbove,
    LeaveBelow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BannerInput {
    Toggle,
    Tab(bool),
    Select,
    Leave(LeaveTarget),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LeaveTarget {
    Menu,
    Above,
    Below,
}

impl BannerInput {
    fn from_nav(action: Nav) -> Option<Self> {
        match action {
            Nav::Left | Nav::Right => Some(Self::Toggle),
            Nav::FocusNext => Some(Self::Tab(true)),
            Nav::FocusPrevious => Some(Self::Tab(false)),
            Nav::Select => Some(Self::Select),
            Nav::Up => Some(Self::Leave(LeaveTarget::Above)),
            Nav::Down => Some(Self::Leave(LeaveTarget::Below)),
            Nav::Back => Some(Self::Leave(LeaveTarget::Menu)),
            Nav::PageUp
            | Nav::PageDown
            | Nav::Home
            | Nav::End
            | Nav::Quit
            | Nav::ForceQuit
            | Nav::Help
            | Nav::Rules => None,
        }
    }
}

fn handle_input(
    focused: &mut Option<BannerButton>,
    current: BannerButton,
    input: BannerInput,
) -> BannerOutcome {
    match input {
        BannerInput::Toggle => {
            *focused = Some(current.toggled());
            BannerOutcome::Stay
        }
        BannerInput::Tab(forward) => match (current, forward) {
            (BannerButton::Yes, true) => {
                *focused = Some(BannerButton::NotNow);
                BannerOutcome::Stay
            }
            (BannerButton::NotNow, false) => {
                *focused = Some(BannerButton::Yes);
                BannerOutcome::Stay
            }
            (BannerButton::Yes, false) => {
                *focused = None;
                BannerOutcome::LeaveToMenu
            }
            (BannerButton::NotNow, true) => {
                *focused = None;
                BannerOutcome::LeaveBelow
            }
        },
        BannerInput::Select => {
            *focused = None;
            BannerOutcome::Answer(current == BannerButton::Yes)
        }
        BannerInput::Leave(target) => {
            *focused = None;
            match target {
                LeaveTarget::Menu => BannerOutcome::LeaveToMenu,
                LeaveTarget::Above => BannerOutcome::LeaveAbove,
                LeaveTarget::Below => BannerOutcome::LeaveBelow,
            }
        }
    }
}

/// Keyboard input while the banner holds focus.
pub(super) fn handle_action(
    focused: &mut Option<BannerButton>,
    action: Nav,
) -> Option<BannerOutcome> {
    let current = (*focused)?;
    let input = BannerInput::from_nav(action)?;
    Some(handle_input(focused, current, input))
}

impl Banner {
    pub(super) fn clear(&mut self) {
        self.yes = Rect::default();
        self.not_now = Rect::default();
    }

    pub(super) fn hit(&self, event: &MouseEvent) -> Option<BannerButton> {
        let cell = left_press(event)?;
        if contains(self.yes, cell) {
            Some(BannerButton::Yes)
        } else if contains(self.not_now, cell) {
            Some(BannerButton::NotNow)
        } else {
            None
        }
    }

    pub(super) fn draw(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        text: &BannerText,
        focused: Option<BannerButton>,
        ctx: &ViewCtx<'_>,
    ) {
        if area.height < text.height(area.width) || area.width < MIN_WIDTH {
            self.clear();
            return;
        }
        let width = box_width(area.width);
        let x = area.x + (area.width - width) / 2;
        let box_rect = Rect::new(x, area.y, width, text.height(area.width));
        let border_style = if focused.is_some() {
            ctx.theme
                .style(Token::BorderFocus, Token::Surface)
                .add_modifier(Modifier::BOLD)
        } else {
            ctx.theme.style(Token::Border, Token::Surface)
        };
        frame.render_widget(Clear, box_rect);
        let block = Block::bordered()
            .border_style(border_style)
            .style(ctx.theme.surface());
        let block = if ctx.glyphs.unicode {
            block.border_type(ctx.glyphs.border)
        } else {
            block.border_set(ASCII_BORDER)
        };
        let block = match text.title_strip.as_deref() {
            Some(strip) if width_of(strip).saturating_add(WORDS_MARGIN * 2) <= width => block
                .title_top(
                    Line::styled(strip, ctx.theme.style(Token::Accent, Token::Surface)).centered(),
                ),
            _ => block,
        };
        frame.render_widget(block, box_rect);
        let inner = box_rect.inner(Margin::new(1, 1));
        let (prompt, detail) = text.words(area.width);
        let muted = ctx.theme.style(Token::TextMuted, Token::Surface);
        let prompt = prompt
            .into_iter()
            .map(|line| Line::styled(line, ctx.theme.surface()));
        let detail = detail.into_iter().map(|line| Line::styled(line, muted));
        let lines: Vec<Line> = prompt.chain(detail).collect();
        let words = Rect {
            height: inner.height.saturating_sub(1),
            ..inner
        };
        frame.render_widget(Paragraph::new(lines).alignment(Alignment::Center), words);

        let yes_text = button_label(&text.yes, focused == Some(BannerButton::Yes), ctx);
        let not_now_text = button_label(&text.not_now, focused == Some(BannerButton::NotNow), ctx);
        let yes_w = width_of(&yes_text);
        let not_now_w = width_of(&not_now_text);
        let gap_w = width_of(BUTTON_GAP);
        let total = yes_w + gap_w + not_now_w;
        let buttons_y = words.bottom();
        let start_x = inner.x + inner.width.saturating_sub(total) / 2;
        self.yes = Rect::new(start_x, buttons_y, yes_w, 1).intersection(inner);
        self.not_now =
            Rect::new(start_x + yes_w + gap_w, buttons_y, not_now_w, 1).intersection(inner);

        let line = Line::from(vec![
            Span::styled(
                yes_text,
                button_style(focused == Some(BannerButton::Yes), ctx),
            ),
            Span::styled(BUTTON_GAP, ctx.theme.surface()),
            Span::styled(
                not_now_text,
                button_style(focused == Some(BannerButton::NotNow), ctx),
            ),
        ]);
        frame.render_widget(
            Paragraph::new(line).alignment(Alignment::Center),
            Rect::new(inner.x, buttons_y, inner.width, 1),
        );
    }
}
