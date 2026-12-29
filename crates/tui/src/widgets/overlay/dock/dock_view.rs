//! Drawing of the docked help window: its border and title, the tab and game rows, the wrapped text
//! from the active tab, the scroll bar, the Close button and the placement button. The text of the
//! three tabs is built in `dock_view/text.rs`; it is word-wrapped to the window's width, with the
//! same content as the centred window.

use ratatui::Frame;
use ratatui::layout::{Margin, Rect};
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};

use super::super::Modal;
use super::super::dialog;
use super::super::help;
use super::super::how_to_play::content::{Kind, Row};
use super::super::nav::HelpWindow;
use super::super::tabs::{Shown, draw_keys};
#[cfg(feature = "dev")]
use super::least_title_room;
use super::{
    DockState, TITLE_BORDER_CELLS, button_rect, close_button, close_rect, parts,
    placement_button_in, span, text_width, width_in_for,
};
use crate::action::DockCommand;
use crate::i18n::{t, tf};
use crate::layout::{BOARD_MIN_WIDTH, InterfaceSize};
use crate::settings::DockSide;
use crate::text::clip_end;
use crate::theme::Token;
#[cfg(feature = "dev")]
use crate::trace;
use crate::view::ViewCtx;
use crate::widgets::controls::Ground;
use crate::widgets::controls::button::Focus;
use crate::widgets::controls::heading::window_title;
use crate::widgets::controls::keys::KeyLine;
#[cfg(feature = "dev")]
use crate::widgets::controls::keys::note_columns;
use crate::widgets::footer::FooterMap;
use crate::widgets::scrollbar::{self, Metrics};

mod text;

/// What the layout trace calls the docked window.
#[cfg(feature = "dev")]
const TAG: &str = "dock_help";

pub use self::text::body;
pub(in crate::widgets::overlay::dock) use self::text::{DETAIL_INDENT, push};

fn line_of(row: &Row, ctx: &ViewCtx<'_>) -> Line<'static> {
    let plain = ctx.theme.surface();
    match row.kind {
        Kind::Heading => Line::styled(format!("{}{}", row.lead, row.text), ctx.theme.heading()),
        Kind::Key => Line::from(vec![
            Span::styled(
                row.lead.clone(),
                ctx.theme.style(Token::Accent, Token::Surface),
            ),
            Span::styled(row.text.clone(), plain),
        ]),
        Kind::Body => Line::styled(format!("{}{}", row.lead, row.text), plain),
    }
}

fn draw_row(frame: &mut Frame, row: Rect, name: &str, ctx: &ViewCtx<'_>) {
    let text = format!(
        "{} {} {}",
        ctx.glyphs.focus_right, name, ctx.glyphs.focus_left
    );
    let style = ctx.theme.active_tab();
    let (start, end) = span(row, name);
    let placed = Rect::new(start, row.y, end.saturating_sub(start), row.height).intersection(row);
    #[cfg(feature = "dev")]
    trace::record_text(TAG, placed, dialog::columns_of(&text));
    frame.render_widget(Paragraph::new(Line::styled(text, style)), placed);
}

/// Records the `shown` title of a docked window at `rect` in the cells before the placement button.
/// It is shortened on purpose, because the tab row names the page in full, but it keeps the least
/// room of a title.
#[cfg(feature = "dev")]
fn record_title(rect: Rect, button: Rect, shown: &str) {
    let room = button.x.saturating_sub(rect.x + TITLE_BORDER_CELLS);
    let row = Rect::new(rect.x + TITLE_BORDER_CELLS / 2, rect.y, room, 1);
    trace::record_text(TAG, row, dialog::columns_of(shown).max(least_title_room()));
}

/// Draws the placement button on the top border of the box at `boxed`, showing `side`. When docking
/// is not possible at this width it has the form of a button that cannot be used.
pub fn draw_button(
    frame: &mut Frame,
    boxed: Rect,
    side: DockSide,
    available: bool,
    ctx: &ViewCtx<'_>,
) {
    let button = placement_button_in(boxed, side);
    let rect = button_rect(boxed, side);
    #[cfg(feature = "dev")]
    trace::record_text(TAG, rect, button.width());
    if available {
        button.draw(frame, rect, Focus::Elsewhere, Ground::Window, ctx);
    } else {
        button.draw_unavailable(frame, rect, Ground::Window, ctx);
    }
}

/// Draws the docked window over `rect`: its border and title, the tab and game rows, the wrapped
/// text from `help.scroll()` on, the scroll bar, the key line, the Close button and the placement
/// button. Returns the mouse targets of the key line. The border, the title and the Close button
/// look focused only while the window has the keys.
pub fn draw(
    frame: &mut Frame,
    rect: Rect,
    modal: &Modal,
    state: &DockState,
    side: DockSide,
    ctx: &ViewCtx<'_>,
) -> FooterMap {
    let Modal::Help(help) = modal else {
        return FooterMap::default();
    };
    draw_help(frame, rect, help, state, side, ctx)
}

/// Draws a docked [`HelpWindow`] over `rect`.
pub fn draw_help(
    frame: &mut Frame,
    rect: Rect,
    help: &HelpWindow,
    state: &DockState,
    side: DockSide,
    ctx: &ViewCtx<'_>,
) -> FooterMap {
    frame.render_widget(Clear, rect);
    let has_keys = state.focused && !ctx.keys_covered;
    let title = help.title(ctx.glyphs);
    let button = button_rect(rect, side);
    let room = usize::from(
        button
            .x
            .saturating_sub(rect.x)
            .saturating_sub(TITLE_BORDER_CELLS),
    )
    .max(1);
    let title = clip_end(&title, room, ctx.glyphs.unicode);
    #[cfg(feature = "dev")]
    record_title(rect, button, &title);
    let mut title = window_title(&title, ctx);
    if has_keys {
        title = title.patch_style(Modifier::REVERSED);
    }
    let border = if has_keys {
        Token::BorderFocus
    } else {
        Token::Border
    };
    let block = Block::bordered()
        .border_set(dialog::border_set(ctx))
        .border_style(ctx.theme.style(border, Token::Surface))
        .title(title)
        .style(ctx.theme.surface());
    frame.render_widget(block, rect);
    let places = parts(rect);
    draw_row(frame, places.top, &t(help.tab.label_key()), ctx);
    if let Some(label_key) = help.sub_tab_label_key() {
        draw_row(frame, places.games, &t(&label_key), ctx);
    }
    let rows = body(help, text_width(rect));
    let height = usize::from(places.text.height);
    let first = usize::from(help.scroll()).min(rows.len().saturating_sub(height));
    let mut visible: Vec<&Row> = rows.iter().skip(first).take(height).collect();
    if visible.len() > 1
        && let Some(last) = visible.last()
        && last.kind == Kind::Heading
    {
        visible.pop();
    }
    let shown = visible.len();
    let lines: Vec<Line> = visible.into_iter().map(|row| line_of(row, ctx)).collect();
    #[cfg(feature = "dev")]
    trace::record_lines(TAG, places.text.inner(Margin::new(1, 0)), &lines);
    frame.render_widget(
        Paragraph::new(lines).style(ctx.theme.surface()),
        places.text.inner(Margin::new(1, 0)),
    );
    scrollbar::draw(
        frame,
        scrollbar::track_of(places.text),
        Metrics {
            total: rows.len(),
            view: height,
            offset: first,
        },
        ctx,
    );
    let shown = Shown {
        from: first + 1,
        to: first + shown,
        total: rows.len(),
    };
    #[cfg(feature = "dev")]
    trace::record_text(
        TAG,
        places.key_line.inner(Margin::new(1, 0)),
        key_line().width() + note_columns(&shown.position()),
    );
    let targets = draw_keys(frame, places.key_line, key_line(), shown, ctx);
    let close = close_button();
    let focus = if state.focused {
        Focus::Here
    } else {
        Focus::Elsewhere
    };
    #[cfg(feature = "dev")]
    trace::record_text(TAG, close_rect(rect), close.width());
    close.draw(frame, close_rect(rect), focus, Ground::Window, ctx);
    draw_button(frame, rect, side, true, ctx);
    #[cfg(feature = "dev")]
    trace::record(
        trace::TraceEntry::new(trace::TraceRole::Pane, rect, rect.width, has_keys)
            .with_border()
            .with_tag(TAG),
    );
    targets
}

/// The key line of the docked window. The dock key is on the placement button and Esc on Close.
fn key_line() -> KeyLine {
    KeyLine::default().one(DockCommand::Focus, &t("help.dock.focus"))
}

/// Draws the note that docking is not possible at this size, on the last row of `area`: it names
/// the side the settings remember and the width docking needs at the active interface size, so a
/// press of the dock key shows what it changed even while the window stays centred.
pub fn draw_note(frame: &mut Frame, area: Rect, side: DockSide, ctx: &ViewCtx<'_>) {
    let Some(row) = area.height.checked_sub(1).map(|offset| Rect {
        y: area.y + offset,
        height: 1,
        ..area
    }) else {
        return;
    };
    let width = BOARD_MIN_WIDTH + ctx.settings.interface_size.scale().dock.min_width;
    let note = tf(
        "help.dock.too_narrow",
        &[
            ("side", &t(side.label_key())),
            ("width", &width.to_string()),
        ],
    );
    frame.render_widget(Clear, row);
    frame.render_widget(Paragraph::new(Line::styled(note, ctx.theme.surface())), row);
}

/// Draws what a centred help window adds to its box: the placement button on the top border, and
/// the note that docking stays off on a screen too narrow for it, while a side is remembered or after
/// a click on the button.
pub fn draw_placement(
    frame: &mut Frame,
    area: Rect,
    modal: &Modal,
    state: &DockState,
    side: DockSide,
    ctx: &ViewCtx<'_>,
) {
    let Some(boxed) = centred_frame_for(modal, area, ctx.settings.interface_size) else {
        return;
    };
    let available = width_in_for(area, ctx.settings.interface_size).is_some();
    draw_button(frame, boxed, DockSide::Centre, available, ctx);
    if side != DockSide::Centre || (state.tells_why && !available) {
        draw_note(frame, area, side, ctx);
    }
}

/// Whether `modal` is the help window, the only dockable one.
pub const fn is_dockable(modal: &Modal) -> bool {
    matches!(modal, Modal::Help(_))
}

/// The box of a dockable modal drawn centred in `area` at the default interface scale.
#[cfg(test)]
pub fn centred_frame(modal: &Modal, area: Rect) -> Option<Rect> {
    centred_frame_for(modal, area, InterfaceSize::default())
}

/// The box of a dockable modal drawn centred in `area` at `size`; `None` for any other modal.
pub fn centred_frame_for(modal: &Modal, area: Rect, size: InterfaceSize) -> Option<Rect> {
    is_dockable(modal).then(|| help::geometry_for(area, size).frame)
}
