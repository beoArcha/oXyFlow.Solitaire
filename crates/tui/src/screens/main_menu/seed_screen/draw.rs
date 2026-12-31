//! Drawing of the seed screen: the title, the prompt, the page's list, the message under it and the
//! key line.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::super::list::{self, Item};
use super::{CHOICES, Choice, Page, SeedScreen};
use crate::action::Nav;
use crate::game_ui::variant_label_key;
use crate::i18n::{t, tf};
use crate::screens::main_menu::{OPEN_KEY, seed_levels};
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::controls::Ground;
use crate::widgets::controls::heading::draw_screen_title;
use crate::widgets::controls::keys::{CHOOSE_KEY, KeyLine};
use crate::widgets::menu_list::{Highlight, MenuList, Row};

/// Localization key of what Enter does where it starts a game.
pub(crate) const PLAY_KEY: &str = "menu.footer.play";

const TITLE_ROWS: u16 = 1;
const PROMPT_ROWS: u16 = 1;
const GAP_ROWS: u16 = 1;
const NOTICE_ROWS: u16 = 1;
const FOOTER_ROWS: u16 = 1;
/// Rows a seed list page spends besides its list: title, prompt, notice, footer and the two gaps.
const CHROME_ROWS: u16 = TITLE_ROWS + PROMPT_ROWS + NOTICE_ROWS + FOOTER_ROWS + 2 * GAP_ROWS;

/// The keys of a page with `rows` rows, whose focused row Enter answers with `press`.
fn key_line(rows: usize, press: Option<&str>) -> KeyLine {
    let mut line = KeyLine::default();
    if rows > 1 {
        line = line
            .several(&[Nav::Up, Nav::Down], &t(CHOOSE_KEY))
            .may_drop();
    }
    if let Some(label) = press {
        line = line.one(Nav::Select, &t(label));
    }
    line.one(Nav::Back, &t(Nav::Back.label_key()))
        .one(Nav::Help, &t(Nav::Help.label_key()))
}

/// The title, the prompt and the message above and below a list.
struct Heading<'a> {
    title: &'a str,
    prompt: &'a str,
    notice: &'a str,
}

/// The row of one entry of the options. The levels, when they are not offered, are drawn as the
/// muted detail of an empty row: the list draws a detail muted unless the row has the focus, as the
/// unavailable rows of the settings screen are drawn.
fn choice_row(choice: Choice, offered: bool) -> Item {
    let label = t(choice.label_key()).into_owned();
    match choice {
        Choice::Levels if !offered => Item::new("").with_detail(label),
        Choice::Levels | Choice::Type | Choice::Played | Choice::Random => Item::new(label),
    }
}

impl SeedScreen {
    fn title(&self) -> String {
        let key = variant_label_key(self.variant);
        let game = t(&key);
        tf("menu.seed.title_game", &[("game", game.as_ref())])
    }

    /// Draws the current page.
    pub fn draw(&mut self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        let title = self.title();
        let options = ctx.settings.game_options;
        let notice = self
            .notice
            .map(|key| t(key).into_owned())
            .unwrap_or_default();
        match &mut self.page {
            Page::Typing(field) => {
                self.footer = field.draw(frame, area, ctx, &title, self.other_pane_focused);
                #[cfg(feature = "dev")]
                crate::trace::record(
                    crate::trace::TraceEntry::new(
                        crate::trace::TraceRole::Pane,
                        area,
                        area.width,
                        !self.other_pane_focused,
                    )
                    .with_tag("seed_typing"),
                );
            }
            Page::Options => {
                let refusal = self.levels_refusal(options);
                let items: Vec<Item> = CHOICES
                    .iter()
                    .map(|choice| choice_row(*choice, refusal.is_none()))
                    .collect();
                let rows = list::rows(items);
                let prompt = t("menu.seed.options_prompt").into_owned();
                let reason = self.options_notice(refusal);
                let heading = Heading {
                    title: &title,
                    prompt: &prompt,
                    notice: &reason,
                };
                let press = match CHOICES.get(self.list.focus()) {
                    Some(Choice::Levels) if refusal.is_some() => None,
                    Some(Choice::Random) => Some(PLAY_KEY),
                    Some(Choice::Levels | Choice::Type | Choice::Played) | None => Some(OPEN_KEY),
                };
                self.draw_list(frame, area, ctx, &heading, &rows, press);
            }
            Page::Played => {
                let rows = self.played.rows();
                let prompt = t("menu.seed.played_prompt").into_owned();
                let heading = Heading {
                    title: &title,
                    prompt: &prompt,
                    notice: &notice,
                };
                let press = (!rows.is_empty()).then_some(PLAY_KEY);
                self.draw_list(frame, area, ctx, &heading, &rows, press);
            }
            Page::Levels { entries, marks } => {
                let rows = seed_levels::rows(entries, marks, ctx.glyphs);
                let prompt = t("menu.seed.levels_prompt").into_owned();
                let legend = if notice.is_empty() && !rows.is_empty() {
                    tf(
                        "menu.seed.levels_legend",
                        &[
                            ("won", ctx.glyphs.proof_winnable),
                            ("played", ctx.glyphs.entry_on),
                        ],
                    )
                } else {
                    notice
                };
                let heading = Heading {
                    title: &title,
                    prompt: &prompt,
                    notice: &legend,
                };
                let press = (!rows.is_empty()).then_some(PLAY_KEY);
                self.draw_list(frame, area, ctx, &heading, &rows, press);
            }
        }
    }

    fn draw_list(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        ctx: &ViewCtx<'_>,
        heading: &Heading<'_>,
        rows: &[Row],
        press: Option<&str>,
    ) {
        let available = area.height.saturating_sub(CHROME_ROWS);
        let list_height = MenuList::height(rows).max(1).min(available.max(1));
        let spare = available.saturating_sub(list_height);
        let [
            title_area,
            _,
            prompt_area,
            _,
            list_area,
            _,
            notice_area,
            _,
            footer_area,
        ] = Layout::vertical([
            Constraint::Length(TITLE_ROWS),
            Constraint::Length(spare / 2),
            Constraint::Length(PROMPT_ROWS),
            Constraint::Length(GAP_ROWS),
            Constraint::Length(list_height),
            Constraint::Length(GAP_ROWS),
            Constraint::Length(NOTICE_ROWS),
            Constraint::Fill(1),
            Constraint::Length(FOOTER_ROWS),
        ])
        .areas(area);
        draw_screen_title(frame, title_area, heading.title, ctx);
        draw_line(frame, prompt_area, heading.prompt, ctx.theme.base());
        if rows.is_empty() {
            draw_line(
                frame,
                list_area,
                &t("menu.seed.levels_none"),
                ctx.theme.style(Token::TextMuted, Token::Background),
            );
        } else {
            let highlight = if self.other_pane_focused {
                Highlight::Muted
            } else {
                Highlight::Focused
            };
            self.list.draw(frame, list_area, rows, ctx, highlight);
        }
        draw_line(
            frame,
            notice_area,
            heading.notice,
            ctx.theme.style(Token::TextMuted, Token::Background),
        );
        self.footer = key_line(rows.len(), press).draw(frame, footer_area, Ground::Screen, ctx);
    }
}

fn draw_line(frame: &mut Frame, area: Rect, text: &str, style: Style) {
    let line = Line::styled(text.to_owned(), style);
    frame.render_widget(Paragraph::new(line).alignment(Alignment::Center), area);
}
