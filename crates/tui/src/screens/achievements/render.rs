//! The achievements frame: the title row, the progress or failure line, the table, the Back
//! button and the footer.

use oxysol_core::achievements::REGISTRY;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};

use super::super::ViewCtx;
use super::{AchievementsScreen, Stop, centered};
use crate::action::Nav;
use crate::i18n::{t, tf};
use crate::theme::Token;
use crate::widgets::controls::Ground;
use crate::widgets::controls::button::{Button, Focus, centred_in};
use crate::widgets::controls::heading::draw_screen_title;
use crate::widgets::controls::keys::{CHOOSE_KEY, KeyLine};

const TITLE_ROWS: u16 = 1;
const SUBTITLE_ROWS: u16 = 1;
const GAP_ROWS: u16 = 1;
const HEADER_ROWS: u16 = 1;
const BUTTON_ROWS: u16 = 1;
const FOOTER_ROWS: u16 = 1;
const BACK_KEY: &str = "achievements.button.back";
/// The keys of the screen that the Back button does not name. When they do not fit, the choosing hint
/// goes first and the Tab hint second; both are listed in the help window.
fn key_line(stop: Stop) -> KeyLine {
    let (other, press) = match stop {
        Stop::List => ("achievements.footer.button", None),
        Stop::Back => ("achievements.footer.list", Some(BACK_KEY)),
    };
    let line = KeyLine::default()
        .several(&[Nav::Up, Nav::Down], &t(CHOOSE_KEY))
        .one(Nav::FocusNext, &t(other))
        .may_drop();
    let line = match press {
        Some(word) => line.one(Nav::Select, &t(word)),
        None => line,
    };
    line.one(Nav::Help, &t("help.action.help"))
}

impl AchievementsScreen {
    /// Draws the title, progress/error line, table, scrollbar, Back button and footer.
    pub fn draw(&mut self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        let [
            title_area,
            subtitle_area,
            _,
            header_area,
            list_area,
            _,
            button_area,
            footer_area,
        ] = Layout::vertical([
            Constraint::Length(TITLE_ROWS),
            Constraint::Length(SUBTITLE_ROWS),
            Constraint::Length(GAP_ROWS),
            Constraint::Length(HEADER_ROWS),
            Constraint::Fill(1),
            Constraint::Length(GAP_ROWS),
            Constraint::Length(BUTTON_ROWS),
            Constraint::Length(FOOTER_ROWS),
        ])
        .areas(area);
        draw_screen_title(frame, title_area, &t("achievements.title"), ctx);
        self.draw_subtitle(frame, subtitle_area, ctx);
        self.draw_table(frame, header_area, list_area, ctx);
        self.draw_back_button(frame, button_area, ctx);
        self.footer = key_line(self.stop).draw(frame, footer_area, Ground::Screen, ctx);
        #[cfg(feature = "dev")]
        crate::trace::record(
            crate::trace::TraceEntry::new(
                crate::trace::TraceRole::Pane,
                area,
                area.width,
                !self.other_pane_focused,
            )
            .with_tag("achievements"),
        );
    }

    fn draw_subtitle(&self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        let (text, style) = if self.load_failed {
            (
                t("achievements.load_failed").into_owned(),
                ctx.theme.style(Token::Error, Token::Background),
            )
        } else {
            let earned = REGISTRY
                .iter()
                .filter(|entry| self.earned.contains_key(entry.id()))
                .count();
            let text = tf(
                "achievements.earned_count",
                &[
                    ("earned", &earned.to_string()),
                    ("total", &REGISTRY.len().to_string()),
                ],
            );
            (text, ctx.theme.style(Token::TextMuted, Token::Background))
        };
        centered(frame, area, text, style);
    }

    fn draw_back_button(&mut self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        let button = Button::with_key(Nav::Back, t(BACK_KEY));
        let rect = centred_in(area, button.width());
        self.back_rect = Some(rect);
        let focus = Focus::given(self.stop == Stop::Back);
        button.draw(frame, rect, focus, Ground::Screen, ctx);
    }
}
