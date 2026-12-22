use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Margin, Rect};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::banner;
use super::items::entries;
use super::resume;
use super::{FOOTER, FOOTER_MARGIN, LANGUAGE_FOOTER, MainMenu, MenuFocus, Stage};
use crate::i18n::{t, tf};
use crate::screens::ViewCtx;
use crate::theme::Token;
use crate::widgets::footer;
use crate::widgets::logo::logo;
use crate::widgets::menu_list::{MenuList, Row};
use crate::widgets::text::width as text_width;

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
        if !ctx.settings.low_vision_offered {
            constraints.extend([
                Constraint::Length(1),
                Constraint::Length(banner::HEIGHT),
                Constraint::Fill(1),
                Constraint::Length(1),
            ]);
        } else {
            constraints.extend([Constraint::Fill(2), Constraint::Length(1)]);
        }
        let rows_layout = Layout::vertical(constraints).split(area);
        let (logo_area, tagline_area, list_area) = (rows_layout[1], rows_layout[2], rows_layout[4]);
        let banner_area = (!ctx.settings.low_vision_offered).then(|| rows_layout[6]);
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
        if let Some(banner_area) = banner_area {
            self.banner
                .draw(frame, banner_area, self.banner_focus(), ctx);
        } else {
            self.banner.clear();
        }
        let segments = if self.picker.is_open() {
            footer::key_segments(&LANGUAGE_FOOTER)
        } else {
            footer::key_segments(&FOOTER)
        };
        let (keys_w, align, right_line) = match ctx.notice {
            Some(notice) => {
                let kw: usize = segments.iter().map(|s| text_width(&s.text)).sum();
                let (shown, area_w, centered) =
                    notice.fit_right(footer_area.width, kw, ctx.glyphs.unicode);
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
