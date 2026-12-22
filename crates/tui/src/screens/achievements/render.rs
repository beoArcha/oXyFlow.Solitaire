//! The achievements frame: the title row, the progress or failure line, the table, the Back
//! button and the footer.

use oxysol_core::achievements::REGISTRY;
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::super::ViewCtx;
use super::super::focus::{button_style, marker};
use super::table::text_width;
use super::{AchievementsScreen, Stop, centered};
use crate::action::Nav;
use crate::i18n::{t, t_keys, tf};
use crate::theme::Token;
use crate::widgets::footer::{self, Segment};

const TITLE_ROWS: u16 = 1;
const SUBTITLE_ROWS: u16 = 1;
const GAP_ROWS: u16 = 1;
const HEADER_ROWS: u16 = 1;
const BUTTON_ROWS: u16 = 1;
const FOOTER_ROWS: u16 = 1;
/// The gap between two footer segments: three columns.
const SEGMENT_GAP: &str = "   ";

/// The key line of the achievements footer: the scrolling hint, the Tab hint, the action buttons
/// and Esc. When the whole row does not fit in `width` columns, the scrolling hint goes first and
/// the Tab hint second; the actions and Esc always stay, and their keys remain listed in the help
/// window.
fn footer_segments(stop: Stop, width: u16) -> Vec<Segment> {
    let focus_label = match stop {
        Stop::List => "achievements.footer.button",
        Stop::Back => "achievements.footer.list",
    };
    let mut entries: Vec<Segment> = vec![Segment::plain(t_keys("achievements.footer.scroll"))];
    let mut droppable = 1;
    if let Some(tab) = footer::key_button(Nav::FocusNext, focus_label) {
        entries.push(tab);
        droppable += 1;
    }
    if stop == Stop::Back
        && let Some(enter) = footer::key_button(Nav::Select, "achievements.footer.back")
    {
        entries.push(enter);
    }
    if let Some(back) = footer::key_button(Nav::Back, "achievements.footer.back") {
        entries.push(back);
    }
    if let Some(help) = footer::key_button(Nav::Help, "help.action.help") {
        entries.push(help);
    }
    footer::fit_row(entries, droppable, width, SEGMENT_GAP)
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
        let accent = ctx.theme.style(Token::Accent, Token::Background);
        centered(
            frame,
            title_area,
            t("achievements.title").into_owned(),
            accent,
        );
        self.draw_subtitle(frame, subtitle_area, ctx);
        self.draw_table(frame, header_area, list_area, ctx);
        self.draw_back_button(frame, button_area, ctx);
        self.footer = footer::draw(
            frame,
            footer_area,
            &footer_segments(self.stop, footer_area.width),
            Alignment::Center,
            footer::key_style(ctx),
            ctx,
        );
        #[cfg(feature = "dev")]
        crate::headless::trace::record(
            crate::headless::trace::TraceEntry::new(
                crate::headless::trace::TraceRole::Pane,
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
        let focused = self.stop == Stop::Back;
        let label = format!(
            "{} [ {} ]",
            marker(ctx, focused),
            t("achievements.button.back")
        );
        let width = u16::try_from(text_width(&label))
            .unwrap_or(u16::MAX)
            .min(area.width);
        let rect = Rect::new(
            area.x + area.width.saturating_sub(width) / 2,
            area.y,
            width,
            1,
        );
        self.back_rect = Some(rect);
        frame.render_widget(
            Paragraph::new(Line::styled(
                label,
                button_style(ctx, focused && !self.other_pane_focused),
            )),
            rect,
        );
    }
}
