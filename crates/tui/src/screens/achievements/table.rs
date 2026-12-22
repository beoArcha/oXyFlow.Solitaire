//! The achievements table: one row per registry entry, its columns sized to the widest cell, the
//! styles of an earned, unearned and focused row, and the scrollbar beside it.

use oxysol_core::achievements::{AchievementEntry, REGISTRY};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::super::focus::marker;
use super::super::stats::format_date_time;
use super::{AchievementsScreen, Stop, centered};
use crate::app::Zone;
use crate::events::{achievement_condition_key, achievement_name_key};
use crate::i18n::t;
use crate::screens::ViewCtx;
use crate::theme::Token;
use crate::widgets::scrollbar::{self, Metrics};
use crate::widgets::text::{clip, width as cell_width};

const ICON_COLS: usize = 2;
const COL_GAP: usize = 2;
const MARKER_COLS: usize = 2;
/// Columns between the sign and the name: one space.
const SIGN_GAP_COLUMNS: usize = 1;
/// Columns of the scroll bar at the right edge of the table.
const SCROLLBAR_COLUMNS: u16 = 1;
/// Columns between the table content and its scroll bar.
const SCROLLBAR_GAP_COLUMNS: u16 = 1;
/// Columns reserved at the right edge of the table: the gap and the scroll bar.
const SCROLLBAR_RESERVE_COLUMNS: usize = (SCROLLBAR_GAP_COLUMNS + SCROLLBAR_COLUMNS) as usize;
/// Columns an earned date takes (`YYYY-MM-DD HH:MM`); reserved from the start, so the table
/// does not widen when a date replaces the not-yet words.
const DATE_COLS: usize = 16;

struct RowData {
    sign: &'static str,
    name: String,
    condition: String,
    status: String,
    earned: bool,
}

pub(super) fn text_width(text: &str) -> usize {
    cell_width(text)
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
    ctx: &ViewCtx<'_>,
) -> RowData {
    let id = entry.id();
    let name = achievement_name_key(id).map_or_else(|| id.to_owned(), |key| t(&key).into_owned());
    let condition =
        achievement_condition_key(id).map_or_else(String::new, |key| t(&key).into_owned());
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

fn row_styles(
    focused: bool,
    muted: bool,
    earned: bool,
    ctx: &ViewCtx<'_>,
) -> (Style, Style, Style) {
    if focused && muted {
        let muted = ctx.theme.style(Token::TextMuted, Token::Background);
        return (muted, muted, muted);
    }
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

impl AchievementsScreen {
    pub(super) fn draw_table(
        &mut self,
        frame: &mut Frame,
        header_area: Rect,
        list_area: Rect,
        ctx: &ViewCtx<'_>,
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
        let status_w = col_max(&items, &headers[2], |r| &r.status).max(DATE_COLS);
        let fixed = MARKER_COLS
            + ICON_COLS
            + SIGN_GAP_COLUMNS
            + name_w
            + COL_GAP * 2
            + status_w
            + SCROLLBAR_RESERVE_COLUMNS;
        let cond_w = col_max(&items, &headers[1], |r| &r.condition)
            .min(usize::from(list_area.width).saturating_sub(fixed));
        let row_w =
            MARKER_COLS + ICON_COLS + SIGN_GAP_COLUMNS + name_w + COL_GAP * 2 + cond_w + status_w;
        let total_w = u16::try_from(row_w + SCROLLBAR_RESERVE_COLUMNS)
            .unwrap_or(u16::MAX)
            .min(list_area.width);
        let x = list_area.x + list_area.width.saturating_sub(total_w) / 2;
        let gap = " ".repeat(COL_GAP);
        let hdr = format!(
            "{}{}{gap}{}{gap}{}{}",
            " ".repeat(MARKER_COLS + ICON_COLS + SIGN_GAP_COLUMNS),
            pad_right(&headers[0], name_w),
            pad_right(&headers[1], cond_w),
            pad_right(&headers[2], status_w),
            " ".repeat(SCROLLBAR_RESERVE_COLUMNS)
        );
        let muted = ctx.theme.style(Token::TextMuted, Token::Background);
        frame.render_widget(
            Paragraph::new(Line::styled(hdr, muted)),
            Rect::new(x, header_area.y, total_w, 1),
        );
        self.track = Rect::new(
            x + total_w.saturating_sub(SCROLLBAR_COLUMNS),
            list_area.y,
            SCROLLBAR_COLUMNS,
            list_area.height,
        );
        let content_w =
            total_w.saturating_sub(u16::try_from(SCROLLBAR_RESERVE_COLUMNS).unwrap_or(0));
        for (row_idx, index) in self.visible(usize::from(list_area.height)).enumerate() {
            let (Some(item), Ok(y_off)) = (items.get(index), u16::try_from(row_idx)) else {
                break;
            };
            let focused = self.stop == Stop::List && index == self.selected;
            let (sign_style, text_style, status_style) =
                row_styles(focused, self.other_pane_focused, item.earned, ctx);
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
}
