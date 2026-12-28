use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Margin, Rect};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::items::entries;
use super::resume;
use super::season_art;
use super::{
    BANNER_FOOTER, FOOTER, FOOTER_MARGIN, LANGUAGE_FOOTER, MainMenu, MenuFocus, SELECTOR_FOOTER,
    Stage,
};
use crate::action::{Action, Nav};
use crate::events::Notice;
use crate::i18n::{t, tf};
use crate::screens::ViewCtx;
use crate::text::{clip_end, width as text_width};
use crate::theme::Token;
use crate::widgets::footer::{self, KeyHint, Segment};
use crate::widgets::logo::logo;
use crate::widgets::menu_list::{MenuList, Row};

/// Draws a notice too long to share the row of the keys in the free row above `footer`.
fn draw_notice_above(frame: &mut Frame, footer: Rect, notice: &Notice, ctx: &ViewCtx<'_>) {
    let row = Rect {
        y: footer.y.saturating_sub(1),
        ..footer
    };
    let text = clip_end(
        &notice.formatted(ctx.glyphs.unicode),
        usize::from(row.width),
        ctx.glyphs.unicode,
    );
    let style = ctx.theme.style(Token::Success, Token::Background);
    frame.render_widget(
        Paragraph::new(Line::styled(text, style)).alignment(Alignment::Center),
        row,
    );
}

impl MainMenu {
    /// Draws the current stage: the logo and items, the game picker, or the seed screen.
    pub fn draw(&mut self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        match &mut self.stage {
            Stage::Items => self.draw_items(frame, area, ctx),
            Stage::Games(picker) => {
                picker.set_other_pane_focused(self.other_pane_focused);
                picker.draw(frame, area, ctx);
            }
            Stage::Seed(screen) => {
                screen.set_other_pane_focused(self.other_pane_focused);
                screen.draw(frame, area, ctx);
            }
        }
    }

    fn key_line(&self, ctx: &ViewCtx<'_>) -> Vec<Segment> {
        if self.picker.is_open() {
            return footer::key_segments(&LANGUAGE_FOOTER);
        }
        if self.focus != MenuFocus::Language {
            let source = match self.focus {
                MenuFocus::Banner(_) => BANNER_FOOTER,
                MenuFocus::Items | MenuFocus::Language => FOOTER,
            };
            let hints: Vec<KeyHint> = source
                .into_iter()
                .filter(|(action, _)| {
                    *action != Action::Nav(Nav::FocusNext) || self.tab_reaches_language(ctx)
                })
                .collect();
            return footer::key_segments(&hints);
        }
        let mut segments = vec![footer::arrows(ctx), Segment::plain(footer::SEGMENT_GAP)];
        segments.extend(footer::key_segments(&SELECTOR_FOOTER));
        segments
    }

    fn draw_items(&mut self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        let rows = logo(ctx.glyphs.unicode);
        let entries = entries(ctx.saved.is_some());
        let list_rows: Vec<Row> = entries
            .iter()
            .map(|item| {
                if item.resumes()
                    && let Some(saved) = ctx.saved
                {
                    resume::row(saved, area.width)
                } else {
                    Row::new(t(item.label_key()).into_owned())
                }
            })
            .collect();
        let logo_height = u16::try_from(rows.len()).unwrap_or(0);
        let list_height = MenuList::height(&list_rows);
        let mut constraints = vec![
            Constraint::Fill(1),
            Constraint::Length(logo_height),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(list_height),
        ];
        let offer = self
            .offer(ctx.settings)
            .map(|offer| offer.text(ctx.glyphs.mode()));
        if let Some(text) = &offer {
            constraints.extend([
                Constraint::Length(1),
                Constraint::Length(text.height(area.width)),
                Constraint::Fill(1),
                Constraint::Length(1),
            ]);
        } else {
            constraints.extend([Constraint::Fill(1), Constraint::Length(1)]);
        }
        let rows_layout = Layout::vertical(constraints).split(area);
        let (logo_area, tagline_area, list_area) = (rows_layout[1], rows_layout[2], rows_layout[4]);
        let footer_row = rows_layout[rows_layout.len() - 1];
        let footer_area = footer_row.inner(Margin::new(FOOTER_MARGIN, 0));
        let lines: Vec<Line> = rows
            .iter()
            .map(|row| Line::styled(*row, ctx.theme.style(Token::Accent, Token::Background)))
            .collect();
        frame.render_widget(
            Paragraph::new(lines).alignment(Alignment::Center),
            logo_area,
        );
        let logo_width = rows.first().map_or(0, |row| crate::text::columns_of(row));
        season_art::draw_beside_logo(frame, area, logo_area, logo_width, ctx);
        let tagline = Line::styled(
            t("common.app.tagline").into_owned(),
            ctx.theme.style(Token::TextMuted, Token::Background),
        );
        frame.render_widget(
            Paragraph::new(tagline).alignment(Alignment::Center),
            tagline_area,
        );
        self.list
            .draw(frame, list_area, &list_rows, ctx, self.highlight());
        if let Some(text) = &offer {
            let focused = self.banner_focus();
            self.banner.draw(frame, rows_layout[6], text, focused, ctx);
        } else {
            self.banner.clear();
        }
        let segments = self.key_line(ctx);
        let keys_width: usize = segments.iter().map(|s| text_width(&s.text)).sum();
        let beside_keys = ctx
            .notice
            .and_then(|notice| notice.fit_right(footer_area.width, keys_width, ctx.glyphs.unicode));
        if let Some(notice) = ctx.notice.filter(|_| beside_keys.is_none()) {
            draw_notice_above(frame, footer_area, notice, ctx);
        }
        let (keys_w, align, right_line) = match beside_keys {
            Some((shown, area_w, centered)) => {
                let align = if centered {
                    Alignment::Center
                } else {
                    Alignment::Left
                };
                let style = ctx.theme.style(Token::Success, Token::Background);
                (area_w, align, Line::styled(shown, style))
            }
            None => {
                let ver = tf("menu.version", &[("version", self.version)]);
                let style = ctx.theme.style(Token::TextMuted, Token::Background);
                (
                    footer_area.width,
                    Alignment::Center,
                    Line::styled(ver, style),
                )
            }
        };
        let keys_area = Rect {
            width: keys_w,
            ..footer_area
        };
        self.footer = footer::draw(
            frame,
            keys_area,
            &segments,
            align,
            footer::key_style(ctx),
            ctx,
        );
        frame.render_widget(
            Paragraph::new(right_line).alignment(Alignment::Right),
            footer_area,
        );
        crate::screens::latest::draw_right(
            frame,
            Rect::new(area.x, area.y, area.width, 1),
            ctx.theme.style(Token::Success, Token::Background),
            ctx,
        );
        self.picker.draw(
            frame,
            area,
            ctx.settings.locale,
            self.focus == MenuFocus::Language,
            ctx,
        );
    }
}
