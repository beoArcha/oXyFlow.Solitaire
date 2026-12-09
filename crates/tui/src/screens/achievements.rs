//! The achievements screen: lists every achievement with its sign, name, condition and earned
//! date (or "not yet"), supports keyboard and mouse navigation, and scrolls when the list is
//! taller than the viewport.

use std::collections::BTreeMap;
use std::ops::Range;

use oxysol_core::achievements::{AchievementEntry, REGISTRY};
use ratatui::Frame;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::Effect;
use super::focus::{button_style, marker, tab_forward};
use super::stats::format_date_time;
use crate::action::Action;
use crate::app::{Screen, Zone};
use crate::events::{achievement_condition_key, achievement_name_key};
use crate::i18n::{t, tf};
use crate::input::primary_key;
use crate::mouse::{contains, left_press, wheel_action};
use crate::storage::EarnedAchievement;
use crate::theme::Token;
use crate::widgets::footer::{self, FooterMap, Segment};
use crate::widgets::scrollbar::{self, Metrics};
use crate::widgets::text::clip;

const ICON_COLS: usize = 2;
const COL_GAP: usize = 2;
const MARKER_COLS: usize = 2;
const SCROLLBAR_COLS: usize = 2;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Stop {
    #[default]
    List,
    Back,
}

struct RowData {
    sign: &'static str,
    name: String,
    condition: String,
    status: String,
    earned: bool,
}

/// State of the achievements screen.
#[derive(Debug, Default)]
pub struct AchievementsScreen {
    earned: BTreeMap<String, i64>,
    load_failed: bool,
    refused: bool,
    stop: Stop,
    selected: usize,
    offset: usize,
    page: usize,
    rows: Vec<(usize, Rect)>,
    back_rect: Option<Rect>,
    track: Rect,
    footer: FooterMap,
    drag: Option<u16>,
    zone: Zone,
}

#[cfg(feature = "dev")]
#[derive(Debug, Clone)]
pub(crate) struct DevAchievements {
    pub focus_target: &'static str,
    pub focus_index: Option<usize>,
    pub focus_label: Option<String>,
    pub last_error: Option<String>,
}

fn text_width(text: &str) -> usize {
    text.chars().count()
}

fn pad_right(text: &str, width: usize) -> String {
    let clipped = clip(text, width);
    let used = text_width(&clipped);
    format!("{clipped}{}", " ".repeat(width.saturating_sub(used)))
}

fn col_max<'a>(rows: &'a [RowData], header: &str, pick: impl Fn(&'a RowData) -> &'a str) -> usize {
    rows.iter()
        .map(|r| text_width(pick(r)))
        .chain([text_width(header)])
        .max()
        .unwrap_or(0)
}

fn row_data(
    entry: &AchievementEntry,
    earned_at: Option<i64>,
    zone: Zone,
    ctx: &super::ViewCtx<'_>,
) -> RowData {
    let id = entry.id();
    let name = achievement_name_key(id).map_or_else(|| id.to_owned(), |key| t(key).into_owned());
    let condition =
        achievement_condition_key(id).map_or_else(String::new, |key| t(key).into_owned());
    let status = earned_at.map_or_else(
        || t("achievements.status.not_yet").into_owned(),
        |ms| format_date_time(ms, zone),
    );
    RowData {
        sign: ctx.glyphs.achievement_sign(entry.icon, earned_at.is_some()),
        name,
        condition,
        status,
        earned: earned_at.is_some(),
    }
}

fn row_styles(focused: bool, earned: bool, ctx: &super::ViewCtx<'_>) -> (Style, Style, Style) {
    if focused {
        let focus = ctx.theme.focus();
        return (focus, focus, focus);
    }
    if earned {
        (
            ctx.theme.style(Token::Success, Token::Background),
            ctx.theme.base(),
            ctx.theme.style(Token::Success, Token::Background),
        )
    } else {
        let muted = ctx.theme.style(Token::TextMuted, Token::Background);
        (muted, muted, muted)
    }
}

fn footer_segments(stop: Stop) -> Vec<Segment> {
    let focus_label = match stop {
        Stop::List => "achievements.footer.button",
        Stop::Back => "achievements.footer.list",
    };
    let mut segments = vec![Segment::plain(t("achievements.footer.scroll"))];
    let buttons = [
        Some((Action::FocusNext, focus_label)),
        (stop == Stop::Back).then_some((Action::Select, "achievements.footer.back")),
        Some((Action::Back, "achievements.footer.back")),
        Some((Action::Help, "help.action.help")),
    ];
    for (action, label) in buttons.into_iter().flatten() {
        if let Some(key) = primary_key(action) {
            segments.push(Segment::plain("   "));
            segments.push(Segment::button(action, format!("{key} {}", t(label))));
        }
    }
    segments
}

impl AchievementsScreen {
    /// Creates an empty screen formatting earned timestamps in `zone`.
    pub fn new(zone: Zone) -> Self {
        Self {
            zone,
            ..Self::default()
        }
    }

    /// Replaces the displayed earned timestamps and resets focus and scroll to the top.
    pub fn show(&mut self, earned: Vec<EarnedAchievement>) {
        self.earned = earned
            .into_iter()
            .map(|entry| (entry.id, entry.earned_at_ms))
            .collect();
        self.load_failed = false;
        self.refused = false;
        self.stop = Stop::List;
        self.selected = 0;
        self.offset = 0;
        self.drag = None;
        self.track = Rect::default();
    }

    /// Marks that reading earned achievements from storage failed.
    pub fn show_failure(&mut self) {
        self.show(Vec::new());
        self.load_failed = true;
    }

    /// Whether the last input asked for an inert action; reading clears the flag.
    pub(crate) fn take_refused(&mut self) -> bool {
        std::mem::take(&mut self.refused)
    }

    /// Current focus section and row for menu-cue comparison.
    pub(crate) fn focus_place(&self) -> (usize, usize) {
        match self.stop {
            Stop::List => (0, self.selected),
            Stop::Back => (1, 0),
        }
    }

    #[cfg(feature = "dev")]
    pub(crate) fn dev_state(&self) -> DevAchievements {
        let (focus_target, focus_index, focus_label) = match self.stop {
            Stop::List => {
                let label = REGISTRY.get(self.selected).map(|entry| {
                    achievement_name_key(entry.id())
                        .map_or_else(|| entry.id().to_owned(), |key| t(key).into_owned())
                });
                ("achievement_list", Some(self.selected), label)
            }
            Stop::Back => (
                "button_back",
                None,
                Some(t("achievements.button.back").into_owned()),
            ),
        };
        let last_error = self
            .load_failed
            .then(|| t("achievements.load_failed").into_owned());
        DevAchievements {
            focus_target,
            focus_index,
            focus_label,
            last_error,
        }
    }

    /// Returns the footer action under `cell`, if any.
    pub fn footer_action_at(&self, cell: (u16, u16)) -> Option<Action> {
        self.footer.action_at(cell)
    }

    fn select(&mut self, index: usize) {
        self.stop = Stop::List;
        self.selected = index.min(REGISTRY.len().saturating_sub(1));
    }

    fn step(&mut self, delta: isize) {
        self.select(self.selected.saturating_add_signed(delta));
    }

    fn page_by(&mut self, up: bool) {
        let page = isize::try_from(self.page.max(1)).unwrap_or(isize::MAX);
        self.step(if up { -page } else { page });
    }

    fn scroll_to_offset(&mut self, new_offset: usize) {
        let len = REGISTRY.len();
        let page = self.page.max(1);
        self.offset = new_offset.min(len.saturating_sub(page));
        let max_selected = (self.offset + page)
            .saturating_sub(1)
            .min(len.saturating_sub(1));
        self.selected = self.selected.clamp(self.offset, max_selected);
        self.stop = Stop::List;
    }

    fn visible(&mut self, height: usize) -> Range<usize> {
        let len = REGISTRY.len();
        self.page = height;
        self.selected = self.selected.min(len.saturating_sub(1));
        if height == 0 {
            return 0..0;
        }
        if self.selected < self.offset {
            self.offset = self.selected;
        } else if self.selected >= self.offset + height {
            self.offset = self.selected + 1 - height;
        }
        self.offset = self.offset.min(len.saturating_sub(height));
        self.offset..(self.offset + height).min(len)
    }

    /// Handles a key press mapped to `action`.
    pub fn handle(&mut self, _key: &KeyEvent, action: Option<Action>) -> Effect {
        if action.and_then(tab_forward).is_some() {
            self.stop = match self.stop {
                Stop::List => Stop::Back,
                Stop::Back => Stop::List,
            };
            return Effect::None;
        }
        let Some(action) = action else {
            return Effect::None;
        };
        match action {
            Action::Back => return Effect::Goto(Screen::MainMenu),
            Action::Select => {
                if self.stop == Stop::Back {
                    return Effect::Goto(Screen::MainMenu);
                }
                self.refused = true;
            }
            Action::Up => self.step(-1),
            Action::Down => self.step(1),
            Action::PageUp => self.page_by(true),
            Action::PageDown => self.page_by(false),
            Action::Home => self.select(0),
            Action::End => self.select(REGISTRY.len()),
            _ => {}
        }
        Effect::None
    }

    /// Handles mouse wheel, scrollbar dragging and clicks on rows or the Back button.
    pub fn handle_mouse(&mut self, event: &MouseEvent) -> Effect {
        if let Some(action) = wheel_action(event) {
            self.step(if action == Action::Up { -1 } else { 1 });
            return Effect::None;
        }
        let metrics = Metrics {
            total: REGISTRY.len(),
            view: usize::from(self.track.height),
            offset: self.offset,
        };
        if let Some(line) = scrollbar::handle_mouse(event, self.track, metrics, &mut self.drag) {
            self.scroll_to_offset(line);
            return Effect::None;
        }
        let Some(cell) = left_press(event) else {
            return Effect::None;
        };
        if self.back_rect.is_some_and(|rect| contains(rect, cell)) {
            self.stop = Stop::Back;
            return Effect::Goto(Screen::MainMenu);
        }
        if let Some((index, _)) = self.rows.iter().find(|(_, rect)| contains(*rect, cell)) {
            self.select(*index);
        }
        Effect::None
    }

    /// Draws the title, progress/error line, table, scrollbar, Back button and footer.
    pub fn draw(&mut self, frame: &mut Frame, area: Rect, ctx: &super::ViewCtx<'_>) {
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
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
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
            &footer_segments(self.stop),
            Alignment::Center,
            footer::key_style(ctx),
            ctx,
        );
    }

    fn draw_subtitle(&self, frame: &mut Frame, area: Rect, ctx: &super::ViewCtx<'_>) {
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

    fn draw_table(
        &mut self,
        frame: &mut Frame,
        header_area: Rect,
        list_area: Rect,
        ctx: &super::ViewCtx<'_>,
    ) {
        self.rows.clear();
        if REGISTRY.is_empty() {
            centered(
                frame,
                Rect {
                    height: 1,
                    ..list_area
                },
                t("achievements.empty").into_owned(),
                ctx.theme.base(),
            );
            return;
        }
        let items: Vec<RowData> = REGISTRY
            .iter()
            .map(|entry| row_data(entry, self.earned.get(entry.id()).copied(), self.zone, ctx))
            .collect();
        let status_key = match self.zone {
            Zone::Local { .. } => "achievements.header.status_local",
            Zone::Utc => "achievements.header.status_utc",
        };
        let headers = [
            t("achievements.header.achievement"),
            t("achievements.header.condition"),
            t(status_key),
        ];
        let name_w = col_max(&items, &headers[0], |r| &r.name);
        let status_w = col_max(&items, &headers[2], |r| &r.status);
        let fixed = MARKER_COLS + ICON_COLS + 1 + name_w + COL_GAP * 2 + status_w + SCROLLBAR_COLS;
        let cond_w = col_max(&items, &headers[1], |r| &r.condition)
            .min(usize::from(list_area.width).saturating_sub(fixed));
        let row_w = MARKER_COLS + ICON_COLS + 1 + name_w + COL_GAP * 2 + cond_w + status_w;
        let total_w = u16::try_from(row_w + SCROLLBAR_COLS)
            .unwrap_or(u16::MAX)
            .min(list_area.width);
        let x = list_area.x + list_area.width.saturating_sub(total_w) / 2;
        let gap = " ".repeat(COL_GAP);
        let hdr = format!(
            "{}{}{gap}{}{gap}{}{}",
            " ".repeat(MARKER_COLS + ICON_COLS + 1),
            pad_right(&headers[0], name_w),
            pad_right(&headers[1], cond_w),
            pad_right(&headers[2], status_w),
            " ".repeat(SCROLLBAR_COLS)
        );
        let muted = ctx.theme.style(Token::TextMuted, Token::Background);
        frame.render_widget(
            Paragraph::new(Line::styled(hdr, muted)),
            Rect::new(x, header_area.y, total_w, 1),
        );
        self.track = Rect::new(
            x + total_w.saturating_sub(1),
            list_area.y,
            1,
            list_area.height,
        );
        let content_w = total_w.saturating_sub(u16::try_from(SCROLLBAR_COLS).unwrap_or(0));
        for (row_idx, index) in self.visible(usize::from(list_area.height)).enumerate() {
            let (Some(item), Ok(y_off)) = (items.get(index), u16::try_from(row_idx)) else {
                break;
            };
            let focused = self.stop == Stop::List && index == self.selected;
            let (sign_style, text_style, status_style) = row_styles(focused, item.earned, ctx);
            let line = Line::from(vec![
                Span::styled(format!("{} ", marker(ctx, focused)), text_style),
                Span::styled(format!("{} ", pad_right(item.sign, ICON_COLS)), sign_style),
                Span::styled(
                    format!(
                        "{}{gap}{}{gap}",
                        pad_right(&item.name, name_w),
                        pad_right(&item.condition, cond_w)
                    ),
                    text_style,
                ),
                Span::styled(pad_right(&item.status, status_w), status_style),
            ]);
            let cell = Rect::new(x, list_area.y + y_off, content_w, 1);
            frame.render_widget(Paragraph::new(line), cell);
            self.rows.push((index, cell));
        }
        let metrics = Metrics {
            total: items.len(),
            view: usize::from(list_area.height),
            offset: self.offset,
        };
        scrollbar::draw(frame, self.track, metrics, ctx);
    }

    fn draw_back_button(&mut self, frame: &mut Frame, area: Rect, ctx: &super::ViewCtx<'_>) {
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
            Paragraph::new(Line::styled(label, button_style(ctx, focused))),
            rect,
        );
    }
}

fn centered(frame: &mut Frame, area: Rect, text: String, style: Style) {
    frame.render_widget(
        Paragraph::new(Line::styled(text, style)).alignment(Alignment::Center),
        area,
    );
}

#[cfg(test)]
mod tests;
