//! Drawing helpers for the settings screen: title, row list and description.

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::Modifier;
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};

use super::arrows::{Arrows, glyphs, locate};
use super::dependencies::is_blocked;
use super::listen::{ListenDecision, draw_icon, listen_decision};
use super::options::{Field, SeasonField, SoundField};
use super::plan::SCROLLBAR_COLUMNS;
use super::reset::is_changed;
use super::season_columns::{self, Columns};
use super::season_rows::lead_picture_width;
use super::sound_rows::SLIDER_ROWS;
use super::tab_lines::{Heading, TabLine, TabLines};
use super::tabs::Tab;
use super::typed_value::TypedValue;
use super::values::{
    ARROWS_FRAMING, BLOCKED_FRAMING, BoardScale, LABEL_LEADERS_GAP_COLUMNS,
    LABEL_VALUE_GAP_COLUMNS, PLAIN_FRAMING, RowSpace, is_unavailable, label_width, leaders_width,
    line_for_draw, widest_value_width,
};
use crate::i18n::{t, tf};
use crate::screens::ViewCtx;
use crate::text::{columns_of, width as text_width};
use crate::theme::Token;
use crate::widgets::focus::marker;
use crate::widgets::scrollbar::{self, Metrics};
use crate::widgets::sound_row::SoundRow;

/// Columns of the changed-row mark and the space after it, before the focus marker.
const MARK_COLUMNS: u16 = 2;
/// Columns of the focus marker and the space after it at the start of a row.
const MARKER_COLUMNS: u16 = 2;
/// Sign drawn beside a row whose value differs from its first-start default.
const CHANGED_UNICODE: &str = "•";
const CHANGED_ASCII: &str = "*";
/// Columns of the listen button at the right end of a Sound row: `[♪]`.
pub(super) const LISTEN_BUTTON_COLUMNS: u16 = 3;
/// Columns between the row text and the listen button.
const LISTEN_BUTTON_GAP_COLUMNS: u16 = 1;
/// Columns the Sound tab always reserves at the right end of its rows: the gap and the button.
pub(super) const LISTEN_RESERVE_COLUMNS: u16 = LISTEN_BUTTON_GAP_COLUMNS + LISTEN_BUTTON_COLUMNS;

pub(super) struct DrawnList {
    pub rows: Vec<(usize, Rect)>,
    /// The part of each row that a click changes: the value, or the button of a season.
    pub values: Vec<(usize, Rect)>,
    pub choices: Vec<(usize, Rect)>,
    pub marks: Vec<(usize, Rect)>,
    pub arrows: Option<Arrows>,
    pub track: Rect,
    pub listen: Vec<(usize, Rect)>,
}

pub(super) struct ListView<'a> {
    pub lines: &'a TabLines,
    /// Index of the focused row.
    pub focus: usize,
    /// The first line drawn.
    pub first_shown: usize,
    pub columns: u16,
    pub track_width: u16,
    pub typed: Option<&'a TypedValue>,
    pub on_sound_tab: bool,
    pub other_pane_focused: bool,
    pub board_scale: Option<BoardScale>,
}

pub(super) fn is_unavailable_field(field: Field, ctx: &ViewCtx<'_>) -> bool {
    is_unavailable(field, ctx.audio_status.is_ready(), ctx.font)
}

fn row_space(columns: u16, track_width: u16, ctx: &ViewCtx<'_>) -> RowSpace {
    RowSpace {
        columns,
        facts: ctx.font,
        unicode: ctx.glyphs.unicode,
        glyph_mode: ctx.glyphs.mode(),
        track_width,
    }
}

fn row_text(
    field: Field,
    fields: &[Field],
    focused: bool,
    space: RowSpace,
    typed: Option<&TypedValue>,
    board_scale: Option<BoardScale>,
    ctx: &ViewCtx<'_>,
) -> String {
    let text = line_for_draw(
        field,
        ctx.settings,
        ctx.audio_status.is_ready(),
        ctx.sound_styles,
        space,
        fields,
        focused.then(|| glyphs(ctx)),
        typed,
        board_scale,
    );
    format!("{} {text}", marker(ctx, focused))
}

fn framing_width(field: Field, ctx: &ViewCtx<'_>) -> u16 {
    if field.is_action() || is_unavailable_field(field, ctx) {
        PLAIN_FRAMING
    } else if field.is_sound_row() {
        BLOCKED_FRAMING
    } else {
        ARROWS_FRAMING
    }
}

fn row_width(
    field: Field,
    widest_label: usize,
    space: RowSpace,
    typed: Option<&TypedValue>,
    board_scale: Option<BoardScale>,
    ctx: &ViewCtx<'_>,
) -> u16 {
    let name = t(field.label_key());
    let name_width = text_width(&name) + lead_picture_width(field);
    let leaders =
        u16::try_from(leaders_width(widest_label, name_width, field.indent())).unwrap_or(u16::MAX);
    let label_segment = u16::try_from(field.indent() + name_width)
        .unwrap_or(u16::MAX)
        .saturating_add(LABEL_LEADERS_GAP_COLUMNS)
        .saturating_add(leaders);
    let value = widest_value_width(
        field,
        ctx.settings,
        ctx.audio_status.is_ready(),
        ctx.sound_styles,
        space,
        typed,
        ctx.theme.custom_palette().is_some(),
        board_scale,
    );
    MARK_COLUMNS
        .saturating_add(MARKER_COLUMNS)
        .saturating_add(label_segment)
        .saturating_add(LABEL_VALUE_GAP_COLUMNS)
        .saturating_add(framing_width(field, ctx))
        .saturating_add(value)
}

/// The column where the values of a tab begin, counted from the left edge of its list.
fn value_column(widest_label: usize) -> u16 {
    let label = u16::try_from(leaders_width(widest_label, 0, 0)).unwrap_or(u16::MAX);
    label
        .saturating_add(MARK_COLUMNS)
        .saturating_add(MARKER_COLUMNS)
        .saturating_add(LABEL_LEADERS_GAP_COLUMNS)
        .saturating_add(LABEL_VALUE_GAP_COLUMNS)
        .saturating_add(PLAIN_FRAMING)
}

/// The columns of the widest row or heading of `tab`, never more than `columns`. Every row is measured
/// at the widest value it can take, so the width does not change while a value changes.
pub(super) fn list_width(
    tab: Tab,
    lines: &TabLines,
    columns: u16,
    typed: Option<&TypedValue>,
    board_scale: Option<BoardScale>,
    ctx: &ViewCtx<'_>,
) -> u16 {
    let widest_label = label_width(lines.fields());
    let space = row_space(columns, tab.track_width(), ctx);
    let widest = lines
        .lines()
        .iter()
        .map(|line| match line {
            TabLine::Row(_, Field::Season(SeasonField::One(_))) => {
                value_column(widest_label).saturating_add(Columns::of(lines.fields()).value_width())
            }
            TabLine::Row(_, field) => {
                row_width(*field, widest_label, space, typed, board_scale, ctx)
            }
            TabLine::Heading(heading) => MARK_COLUMNS.saturating_add(columns_of(&heading.text())),
            TabLine::Gap => 0,
        })
        .max()
        .unwrap_or_default();
    let reserve = if tab == Tab::Sound {
        LISTEN_RESERVE_COLUMNS
    } else {
        0
    };
    widest.saturating_add(reserve).min(columns)
}

pub(super) fn draw_title(
    frame: &mut Frame,
    area: Rect,
    scrolled: bool,
    focus: usize,
    total: usize,
    ctx: &ViewCtx<'_>,
) {
    let mut heading = t("common.settings.title").into_owned();
    if scrolled {
        let place = tf(
            "settings.preview.position",
            &[
                ("row", &(focus + 1).to_string()),
                ("total", &total.to_string()),
            ],
        );
        heading = format!("{heading}  ({place})");
    }
    let title = Line::styled(heading, ctx.theme.style(Token::Accent, Token::Background));
    frame.render_widget(Paragraph::new(title).alignment(Alignment::Center), area);
}

fn draw_heading(frame: &mut Frame, area: Rect, heading: Heading, ctx: &ViewCtx<'_>) {
    let style = ctx
        .theme
        .style(Token::Accent, Token::Background)
        .add_modifier(Modifier::BOLD);
    frame.render_widget(Paragraph::new(Line::styled(heading.text(), style)), area);
}

pub(super) fn draw_list(
    frame: &mut Frame,
    area: Rect,
    view: ListView<'_>,
    sound_rows: &mut [SoundRow; SLIDER_ROWS],
    ctx: &ViewCtx<'_>,
) -> DrawnList {
    let ListView {
        lines,
        focus,
        first_shown,
        columns,
        track_width,
        typed,
        on_sound_tab,
        other_pane_focused,
        board_scale,
    } = view;
    for row in sound_rows.iter_mut() {
        row.prepare_draw();
    }
    let metrics = Metrics {
        total: lines.lines().len(),
        view: usize::from(area.height),
        offset: first_shown,
    };
    let scrolls = metrics.scrolls();
    let row_width = if scrolls {
        area.width.saturating_sub(SCROLLBAR_COLUMNS)
    } else {
        area.width
    };
    let track = if scrolls && area.width > 0 && area.height > 0 {
        Rect::new(
            area.right().saturating_sub(SCROLLBAR_COLUMNS),
            area.y,
            SCROLLBAR_COLUMNS,
            area.height,
        )
    } else {
        Rect::default()
    };
    let mut drawn = DrawnList {
        rows: Vec::new(),
        values: Vec::new(),
        choices: Vec::new(),
        marks: Vec::new(),
        arrows: None,
        track,
        listen: Vec::new(),
    };
    let space = row_space(columns, track_width, ctx);
    let last_visible = first_shown
        .saturating_add(usize::from(area.height))
        .saturating_sub(1);
    let visible = lines.lines().get(first_shown..).unwrap_or_default();
    for (offset, line) in visible.iter().copied().enumerate() {
        let Ok(dy) = u16::try_from(offset) else {
            break;
        };
        if dy >= area.height {
            break;
        }
        let cell = Rect::new(area.x, area.y + dy, row_width, 1);
        let (index, field) = match line {
            TabLine::Gap => continue,
            TabLine::Heading(heading) => {
                let line_index = first_shown.saturating_add(offset);
                if line_index == last_visible && lines.lines().len() > line_index + 1 {
                    continue;
                }
                let heading_cell = Rect::new(
                    cell.x.saturating_add(MARK_COLUMNS),
                    cell.y,
                    cell.width.saturating_sub(MARK_COLUMNS),
                    1,
                );
                draw_heading(frame, heading_cell, heading, ctx);
                if let Heading::Seasons(_) = heading {
                    let values_at = value_column(label_width(lines.fields())).min(cell.width);
                    let names = Rect::new(cell.x + values_at, cell.y, cell.width - values_at, 1);
                    season_columns::draw_names(frame, names, lines.fields(), ctx);
                }
                continue;
            }
            TabLine::Row(index, field) => (index, field),
        };
        let focused = index == focus;
        let blocked = is_blocked(field, ctx);
        let text = row_text(
            field,
            lines.fields(),
            focused,
            space,
            typed,
            board_scale,
            ctx,
        );
        let text_width = if on_sound_tab {
            row_width.saturating_sub(LISTEN_RESERVE_COLUMNS)
        } else {
            row_width
        };
        let mark_width = MARK_COLUMNS.min(text_width);
        let mark_cell = Rect::new(cell.x, cell.y, mark_width, 1);
        let text_cell = Rect::new(
            cell.x.saturating_add(mark_width),
            cell.y,
            text_width.saturating_sub(mark_width),
            1,
        );
        let style = if focused && !other_pane_focused {
            ctx.theme.focus()
        } else if focused || blocked || is_unavailable_field(field, ctx) {
            ctx.theme.style(Token::TextMuted, Token::Background)
        } else {
            ctx.theme.base()
        };
        let live = !(blocked || is_unavailable_field(field, ctx) || focused && other_pane_focused);
        let changed = !blocked
            && !is_unavailable_field(field, ctx)
            && is_changed(field, ctx.settings, ctx.caps);
        if mark_width > 0 {
            let mark_text = if changed {
                if ctx.glyphs.unicode {
                    CHANGED_UNICODE
                } else {
                    CHANGED_ASCII
                }
            } else {
                ""
            };
            let mark_style = if changed {
                ctx.theme.style(Token::Accent, Token::Background)
            } else {
                ctx.theme.base()
            };
            frame.render_widget(
                Paragraph::new(Line::styled(mark_text, mark_style)),
                mark_cell,
            );
            if changed {
                drawn.marks.push((index, mark_cell));
            }
        }
        if focused && !blocked && !field.is_sound_row() {
            drawn.arrows = locate(index, &text, text_cell, glyphs(ctx));
        }
        drawn.rows.push((index, text_cell));
        if let Some(value_rect) = value_area(&text, text_cell) {
            if let Field::Season(SeasonField::One(season)) = field {
                let controls =
                    Columns::of(lines.fields()).controls(season, ctx.settings, value_rect);
                drawn.values.push((index, controls.switch));
                drawn.choices.push((index, controls.choice));
            } else {
                drawn.values.push((index, value_rect));
            }
        }
        if let Field::Sound(SoundField::Slider(slider)) = field
            && !blocked
            && let Some(row) = sound_rows.get_mut(slider.slot())
        {
            row.draw(frame, text_cell, &text, style, live, ctx);
        } else {
            frame.render_widget(Paragraph::new(Line::styled(text, style)), text_cell);
        }
        if on_sound_tab
            && text_width.saturating_add(LISTEN_RESERVE_COLUMNS) <= row_width
            && matches!(
                listen_decision(field, ctx.settings, ctx.audio_status),
                ListenDecision::Play(_)
            )
        {
            let playing = ctx
                .playing_sample
                .is_some_and(|playing| Field::Sound(playing.field) == field);
            let icon = Rect::new(
                cell.x
                    .saturating_add(text_width)
                    .saturating_add(LISTEN_BUTTON_GAP_COLUMNS),
                cell.y,
                LISTEN_BUTTON_COLUMNS,
                1,
            );
            draw_icon(frame, icon, playing, focused, style, ctx);
            drawn.listen.push((index, icon));
        }
    }
    for row in sound_rows.iter_mut() {
        row.finish_draw();
    }
    scrollbar::draw(frame, track, metrics, ctx);
    drawn
}

pub(super) fn draw_description(
    frame: &mut Frame,
    area: Rect,
    focus: Option<Field>,
    ctx: &ViewCtx<'_>,
) {
    let text = focus.map_or_else(
        || t("settings.desc.language").into_owned(),
        |field| field.describe(ctx.font),
    );
    let style = ctx.theme.style(Token::TextMuted, Token::Background);
    frame.render_widget(
        Paragraph::new(Line::styled(text, style))
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true }),
        area,
    );
}

fn value_area(text: &str, text_cell: Rect) -> Option<Rect> {
    let leader = text.find(" .")?;
    let after = text[leader + 1..].trim_start_matches('.').trim_start();
    let offset = text.len() - after.len();
    let col = columns_of(&text[..offset]);
    let width = text_cell.width.saturating_sub(col);
    (width > 0).then(|| Rect::new(text_cell.x.saturating_add(col), text_cell.y, width, 1))
}
