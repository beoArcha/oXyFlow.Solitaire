//! Drawing helpers for the settings screen: title, row list and description.

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};

use super::arrows::{Arrows, glyphs, locate};
use super::dependencies::is_blocked;
use super::listen::{ListenDecision, draw_icon, listen_decision};
use super::options::{Field, SoundField};
use super::plan::SCROLLBAR_COLUMNS;
use super::sound_rows::SLIDER_ROWS;
use super::tabs::Tab;
use super::typed_value::TypedValue;
use super::values::{
    ARROWS_FRAMING, BLOCKED_FRAMING, BoardScale, LABEL_LEADERS_GAP_COLUMNS,
    LABEL_VALUE_GAP_COLUMNS, PLAIN_FRAMING, is_unavailable, label_width, leaders_width,
    line_for_draw, widest_value_width,
};
use crate::i18n::{t, tf};
use crate::screens::ViewCtx;
use crate::text::width as text_width;
use crate::theme::Token;
use crate::widgets::focus::marker;
use crate::widgets::scrollbar::{self, Metrics};
use crate::widgets::sound_row::SoundRow;

/// Columns of the focus marker and the space after it at the start of a row.
const MARKER_COLUMNS: u16 = 2;
/// Columns of the listen button at the right end of a Sound row: `[♪]`.
pub(super) const LISTEN_BUTTON_COLUMNS: u16 = 3;
/// Columns between the row text and the listen button.
const LISTEN_BUTTON_GAP_COLUMNS: u16 = 1;
/// Columns the Sound tab always reserves at the right end of its rows: the gap and the button.
pub(super) const LISTEN_RESERVE_COLUMNS: u16 = LISTEN_BUTTON_GAP_COLUMNS + LISTEN_BUTTON_COLUMNS;

pub(super) struct DrawnList {
    pub rows: Vec<(usize, Rect)>,
    pub arrows: Option<Arrows>,
    pub track: Rect,
    pub listen: Vec<(usize, Rect)>,
}

pub(super) struct ListView<'a> {
    pub fields: &'a [Field],
    pub focus: usize,
    pub first_shown: usize,
    pub columns: u16,
    pub typed: Option<&'a TypedValue>,
    pub on_sound_tab: bool,
    pub other_pane_focused: bool,
    pub board_scale: Option<BoardScale>,
}

pub(super) fn is_unavailable_field(field: Field, ctx: &ViewCtx<'_>) -> bool {
    is_unavailable(field, ctx.audio_status.is_ready(), ctx.font)
}

fn row_text(
    field: Field,
    fields: &[Field],
    focused: bool,
    columns: u16,
    typed: Option<&TypedValue>,
    board_scale: Option<BoardScale>,
    ctx: &ViewCtx<'_>,
) -> String {
    let text = line_for_draw(
        field,
        ctx.settings,
        ctx.audio_status.is_ready(),
        ctx.sound_styles,
        (columns, ctx.font),
        fields,
        focused.then(|| glyphs(ctx)),
        ctx.glyphs.unicode,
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
    columns: u16,
    typed: Option<&TypedValue>,
    board_scale: Option<BoardScale>,
    ctx: &ViewCtx<'_>,
) -> u16 {
    let name = t(field.label_key());
    let name_width = text_width(&name);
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
        (columns, ctx.font),
        ctx.glyphs.unicode,
        typed,
        ctx.theme.custom_palette().is_some(),
        board_scale,
    );
    MARKER_COLUMNS
        .saturating_add(label_segment)
        .saturating_add(LABEL_VALUE_GAP_COLUMNS)
        .saturating_add(framing_width(field, ctx))
        .saturating_add(value)
}

/// The columns of the widest row of `fields`, never more than `columns`. Every row is measured
/// at the widest value it can take, so the width does not change while a value changes.
pub(super) fn list_width(
    fields: &[Field],
    columns: u16,
    typed: Option<&TypedValue>,
    board_scale: Option<BoardScale>,
    ctx: &ViewCtx<'_>,
) -> u16 {
    let widest_label = label_width(fields);
    let widest = fields
        .iter()
        .map(|field| row_width(*field, widest_label, columns, typed, board_scale, ctx))
        .max()
        .unwrap_or_default();
    let reserve = if fields == Tab::Sound.fields() {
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

pub(super) fn draw_list(
    frame: &mut Frame,
    area: Rect,
    view: ListView<'_>,
    sound_rows: &mut [SoundRow; SLIDER_ROWS],
    ctx: &ViewCtx<'_>,
) -> DrawnList {
    let ListView {
        fields,
        focus,
        first_shown,
        columns,
        typed,
        on_sound_tab,
        other_pane_focused,
        board_scale,
    } = view;
    for row in sound_rows.iter_mut() {
        row.prepare_draw();
    }
    let metrics = Metrics {
        total: fields.len(),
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
        arrows: None,
        track,
        listen: Vec::new(),
    };
    let visible = fields.get(first_shown..).unwrap_or_default();
    for (offset, field) in visible.iter().copied().enumerate() {
        let Ok(dy) = u16::try_from(offset) else {
            break;
        };
        if dy >= area.height {
            break;
        }
        let index = first_shown + offset;
        let focused = index == focus;
        let blocked = is_blocked(field, ctx);
        let text = row_text(field, fields, focused, columns, typed, board_scale, ctx);
        let cell = Rect::new(area.x, area.y + dy, row_width, 1);
        let text_width = if on_sound_tab {
            row_width.saturating_sub(LISTEN_RESERVE_COLUMNS)
        } else {
            row_width
        };
        let text_cell = Rect::new(cell.x, cell.y, text_width, 1);
        let style = if focused && !other_pane_focused {
            ctx.theme.focus()
        } else if focused || blocked || is_unavailable_field(field, ctx) {
            ctx.theme.style(Token::TextMuted, Token::Background)
        } else {
            ctx.theme.base()
        };
        let filled_style = if focused && !other_pane_focused
            || !focused && !blocked && !is_unavailable_field(field, ctx)
        {
            ctx.theme.style(Token::Accent, Token::Surface)
        } else {
            style
        };
        if focused && !blocked && !field.is_sound_row() {
            drawn.arrows = locate(index, &text, text_cell, glyphs(ctx));
        }
        drawn.rows.push((index, text_cell));
        if let Field::Sound(SoundField::Slider(slider)) = field
            && !blocked
            && let Some(row) = sound_rows.get_mut(slider.slot())
        {
            row.draw(frame, text_cell, &text, style, filled_style);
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
