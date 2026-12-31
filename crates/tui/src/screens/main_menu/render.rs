use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Margin, Rect};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::banner::BannerText;
use super::items::entries;
use super::list::{self, Item};
use super::resume;
use super::season_art;
use super::{FOOTER_MARGIN, MainMenu, MenuFocus, OPEN_KEY, Stage};
use crate::action::Nav;
use crate::i18n::{t, tf};
use crate::text::clip_end;
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::controls::Ground;
use crate::widgets::controls::keys::{CHOOSE_KEY, KeyLine, note_columns};
use crate::widgets::logo::logo;
use crate::widgets::menu_list::MenuList;

/// Draws a notice too long to share the row of the keys in the free row above `footer`.
fn draw_notice_above(frame: &mut Frame, footer: Rect, notice: &str, ctx: &ViewCtx<'_>) {
    let row = Rect {
        y: footer.y.saturating_sub(1),
        ..footer
    };
    let text = clip_end(notice, usize::from(row.width), ctx.glyphs.unicode);
    let style = ctx.theme.style(Token::Success, Token::Background);
    frame.render_widget(
        Paragraph::new(Line::styled(text, style)).alignment(Alignment::Center),
        row,
    );
}

const LANGUAGE_KEY: &str = "menu.footer.language";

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

    /// The keys of the item page that no button names. Tab is named only while it goes straight to the
    /// language selector or back.
    fn key_line(&self, offer: Option<&BannerText>, ctx: &ViewCtx<'_>) -> KeyLine {
        let line = KeyLine::default();
        let sideways = [Nav::Left, Nav::Right];
        if self.picker.is_open() {
            return line
                .several(&[Nav::Up, Nav::Down], &t(CHOOSE_KEY))
                .may_drop()
                .one(Nav::Select, &t(Nav::Select.label_key()))
                .one(Nav::Back, &t("menu.footer.close"));
        }
        let (moves, tab, press, back) = match (self.focus, offer) {
            (MenuFocus::Banner(button), Some(offer)) => (
                line.several(&sideways, &t(CHOOSE_KEY)),
                LANGUAGE_KEY,
                offer.button(button).word().to_owned(),
                Nav::Back.label_key(),
            ),
            (MenuFocus::Language, _) => (
                line.several(&sideways, &t("menu.footer.change")),
                "menu.footer.menu",
                t(OPEN_KEY).into_owned(),
                Nav::Quit.label_key(),
            ),
            (MenuFocus::Items | MenuFocus::Banner(_), _) => (
                line.several(&[Nav::Up, Nav::Down], &t(CHOOSE_KEY)),
                LANGUAGE_KEY,
                t(OPEN_KEY).into_owned(),
                Nav::Quit.label_key(),
            ),
        };
        let moves = if self.focus == MenuFocus::Language || self.tab_reaches_language(ctx) {
            moves.one(Nav::FocusNext, &t(tab))
        } else {
            moves
        };
        moves
            .may_drop()
            .one(Nav::Select, &press)
            .one(Nav::Back, &t(back))
            .one(Nav::Help, &t(Nav::Help.label_key()))
    }

    /// Draws the key line with the notice beside it, or with the version while there is no notice or
    /// no room for it there. A notice without room there takes the free row above.
    fn draw_footer(
        &mut self,
        frame: &mut Frame,
        row: Rect,
        offer: Option<&BannerText>,
        ctx: &ViewCtx<'_>,
    ) {
        let keys = self.key_line(offer, ctx);
        let notice = ctx
            .notice
            .map(|notice| notice.formatted(ctx.glyphs.unicode));
        let room = row.width.saturating_sub(keys.least_width());
        let note = match notice {
            Some(notice) if note_columns(&notice) <= room => notice,
            other => {
                if let Some(notice) = other {
                    draw_notice_above(frame, row, &notice, ctx);
                }
                tf("menu.version", &[("version", self.version)])
            }
        };
        self.footer = keys.draw_beside(frame, row, &note, Ground::Screen, ctx);
    }

    fn draw_items(&mut self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        let rows = logo(ctx.glyphs.unicode);
        let entries = entries(ctx.saved.is_some());
        let items: Vec<Item> = entries
            .iter()
            .map(|item| {
                if item.resumes()
                    && let Some(saved) = ctx.saved
                {
                    resume::item(saved, area.width)
                } else {
                    Item::new(t(item.label_key()).into_owned())
                }
            })
            .collect();
        let list_rows = list::rows(items);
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
        self.draw_footer(frame, footer_area, offer.as_ref(), ctx);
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
