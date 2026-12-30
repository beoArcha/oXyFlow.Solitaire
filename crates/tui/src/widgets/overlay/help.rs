//! The help window: the bindings of [`KEY_TABLE`] for the active screen grouped by topic, plus
//! screen-specific rows (terminal zoom, game-menu folding, mouse gestures and win-screen keys).
//! Topics sit in two columns separated by bold headings; on the board the win-screen topic moves
//! to the bottom of the left column so both columns stay balanced.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::dialog::{self, Button, Geometry};
use super::help_keys::HelpKeys;
use super::tabs::{self, HelpTab, Shown, draw_keys, draw_top_tabs, help_keys};
use crate::action::{Action, BoardCommand, HelpGroup, Nav, Screen};
use crate::i18n::t;
use crate::input::{Binding, KEY_TABLE, KeySpec};
use crate::layout::{HelpScale, InterfaceSize, Scale};
use crate::settings::WasteKey;
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::footer::FooterMap;
use crate::widgets::scrollbar;

/// Leading topics placed in the left column on the board, before the win topic moves under them.
const LEFT_TOPICS: usize = 2;
/// Rows of the box that are not text on the Keys tab: the borders, the tab row, the separator row,
/// the footer row, the gap above the button row and the button row.
const KEYS_CHROME_ROWS: u16 = 7;
/// Rows of the box that are not in its body: the borders, the gap above the button row and the
/// button row.
const BOX_CHROME_ROWS: u16 = 4;
/// Border, side margin, gap before the scrollbar, and scrollbar column around the two columns.
const WIDTH_CHROME_COLUMNS: u16 = 5;
/// Columns reserved inside the body text area: left margin, gap before scrollbar, and scrollbar.
pub(super) const TEXT_SIDE_COLUMNS: u16 = 3;
/// Left margin column inside a scrollable window body.
pub(super) const TEXT_LEFT_MARGIN: u16 = 1;
/// Lines scrolled by one mouse wheel turn in help windows and the guide window.
pub(super) const WHEEL_LINES: i32 = 3;
/// Separator between alternative keys on one help row.
pub(super) const KEY_SEPARATOR: &str = " / ";
/// Text rows of the Keys tab at 100 by 30, the smallest window: the first value before any event.
pub(super) const VIEW_ROWS: usize = 21;
const RULE_UNICODE: &str = "─";
const RULE_ASCII: &str = "-";

/// Rows of the box, borders and buttons included, in `area` at `scale`.
pub(super) fn frame_rows_for(area: Rect, scale: &HelpScale) -> u16 {
    let share = area.height.saturating_mul(scale.share_percent) / 100;
    share
        .clamp(scale.min_frame_rows, scale.max_frame_rows)
        .min(area.height)
}

/// Text rows of the Keys tab and the Command line tab in `area` at `size`.
pub(super) fn view_rows_for(area: Rect, size: InterfaceSize) -> u16 {
    let scale = scale_in(area, size);
    frame_rows_for(area, &scale.help).saturating_sub(KEYS_CHROME_ROWS)
}
/// The top tab row, the text, the separator row and the footer row of the box body.
pub(super) fn parts(body: Rect) -> (Rect, Rect, Rect, Rect) {
    let [top, text, rule, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(body);
    (top, text, rule, footer)
}

/// Draws the separator row between the scrolling text and the footer: a rule of `─`, or `-` in
/// ASCII mode, in the border colour. Every Help tab draws it, so the footer never touches the text.
pub(super) fn draw_rule(frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
    let glyph = if ctx.glyphs.unicode {
        RULE_UNICODE
    } else {
        RULE_ASCII
    };
    frame.render_widget(
        Paragraph::new(Line::styled(
            glyph.repeat(usize::from(area.width)),
            ctx.theme.style(Token::Border, Token::Surface),
        )),
        area,
    );
}

/// The text rectangle inside a scrollable window body: one free column on the left and one free
/// column between the text and the scrollbar on the right.
pub(super) fn text_area(area: Rect) -> Rect {
    Rect::new(
        area.x.saturating_add(TEXT_LEFT_MARGIN),
        area.y,
        area.width.saturating_sub(TEXT_SIDE_COLUMNS),
        area.height,
    )
}

mod columns;
mod game_menu;
#[cfg(feature = "dev")]
mod site_keys;
pub(super) use self::columns::{Columns, column_height, has_gaps, is_heading, menu_game_section};
#[cfg(feature = "dev")]
pub use self::site_keys::{SiteKeyRow, site_key_rows};
mod win;
const GESTURES: [(&str, &str); 5] = [
    ("help.mouse_keys.click_card", "help.mouse.click_card"),
    ("help.mouse_keys.click_stock", "help.mouse.click_stock"),
    ("help.mouse_keys.double_click", "help.mouse.double_click"),
    ("help.mouse_keys.right_click", "help.mouse.right_click"),
    ("help.mouse_keys.drag", "help.mouse.drag"),
];

/// One line of help: the keys and what they do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub keys: String,
    pub text: String,
}

/// A topic of help with its rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub title: String,
    pub rows: Vec<Row>,
}

/// The row that names the zoom of the terminal itself, which is the last row of the Display topic:
/// nearly every terminal zooms its font with these keys and never passes them on, the classic
/// Windows console passes them on and the game changes its font size.
fn terminal_zoom(group: HelpGroup) -> Option<Row> {
    (group == HelpGroup::Display).then(|| Row {
        keys: t("help.display.terminal_keys").into_owned(),
        text: t("help.display.terminal_text").into_owned(),
    })
}

/// One help row together with the key binding that produced it; rows from outside the key
/// table carry no binding.
type HelpRow = (Row, Option<&'static Binding>);

/// A topic of help: its group (none for the mouse and win-screen topics), title and rows.
type HelpTopic = (Option<HelpGroup>, String, Vec<HelpRow>);

fn binding_row(binding: &Binding, waste_key: WasteKey, best_move: bool) -> Option<Row> {
    if binding.action == Action::Board(BoardCommand::BestMove) && !best_move {
        return None;
    }
    let label_key = if binding.action == Action::Board(BoardCommand::WasteQuickMove) {
        if !waste_key.plays() {
            return None;
        }
        waste_key.display().help_key
    } else {
        binding.action.label_key()
    };
    Some(Row {
        keys: binding
            .keys
            .iter()
            .map(KeySpec::display)
            .collect::<Vec<_>>()
            .join(KEY_SEPARATOR),
        text: t(label_key).into_owned(),
    })
}

/// Every topic of the Help window for `scope`, or for every screen when `scope` is `None`.
fn topics(scope: Option<Screen>, waste_key: WasteKey, best_move: bool) -> Vec<HelpTopic> {
    let mut topics: Vec<HelpTopic> = HelpGroup::ALL
        .into_iter()
        .filter_map(|group| {
            let mut rows: Vec<HelpRow> = KEY_TABLE
                .iter()
                .filter(|binding| {
                    binding.group == group
                        && scope.is_none_or(|screen| binding.scope.matches(screen))
                })
                .filter_map(|binding| {
                    binding_row(binding, waste_key, best_move).map(|row| (row, Some(binding)))
                })
                .collect();
            if let Some(row) = terminal_zoom(group) {
                rows.push((row, None));
            }
            if group == HelpGroup::GameMenu
                && scope.is_none_or(|screen| screen == Screen::GameSelect)
            {
                rows.extend(game_menu::extra_rows().into_iter().map(|row| (row, None)));
            }
            (!rows.is_empty()).then(|| (Some(group), t(group.title_key()).into_owned(), rows))
        })
        .collect();
    if scope.is_none_or(|screen| screen == Screen::Board) {
        topics.push((
            None,
            t("help.group.mouse").into_owned(),
            GESTURES
                .iter()
                .map(|(keys, text)| {
                    (
                        Row {
                            keys: t(keys).into_owned(),
                            text: t(text).into_owned(),
                        },
                        None,
                    )
                })
                .collect(),
        ));
        let win = win::section();
        topics.push((
            None,
            win.title,
            win.rows.into_iter().map(|row| (row, None)).collect(),
        ));
    }
    topics
}

/// Every topic for the board help (used by board-level help layout tests).
#[cfg(test)]
pub fn sections() -> Vec<Section> {
    sections_for_opts(Screen::Board, WasteKey::Automatic, true)
}

/// Every topic visible on `scope` for the effective `waste_key` mode.
#[cfg(test)]
pub fn sections_for(scope: Screen, waste_key: WasteKey) -> Vec<Section> {
    sections_for_opts(scope, waste_key, true)
}

/// Every topic visible on `scope` for the effective `waste_key` mode and `best_move` switch.
pub fn sections_for_opts(scope: Screen, waste_key: WasteKey, best_move: bool) -> Vec<Section> {
    topics(Some(scope), waste_key, best_move)
        .into_iter()
        .map(|(_, title, rows)| Section {
            title,
            rows: rows.into_iter().map(|(row, _)| row).collect(),
        })
        .collect()
}

/// The Close button every help-window tab shares; it has the focus.
pub(crate) fn buttons() -> Vec<Button> {
    vec![close_button(true)]
}

/// The button that closes a window, with its key.
pub(super) fn close_button(focused: bool) -> Button {
    Button::with_key(Nav::Back, t(super::CLOSE_KEY), focused)
}

/// The Close button of a window that `toggle`, the key that opened it, closes as well.
pub(super) fn close_button_of(toggle: BoardCommand, focused: bool) -> Button {
    let keys = [toggle.into(), Nav::Back.into()];
    Button::with_keys(&keys, t(super::CLOSE_KEY), focused)
}

fn width_for_scale(columns: &Columns, scale: &HelpScale) -> u16 {
    (columns.width_of(&columns.left)
        + scale.gap
        + columns.width_of(&columns.right)
        + WIDTH_CHROME_COLUMNS)
        .max(scale.min_width)
        .max(tabs::rules_footer_min_width())
}

/// The width the current language needs at `scale`: this alone decides whether a larger step
/// fits the terminal, so no language loses a step to a wider translation.
fn sizing_width_for_scale(scale: &Scale) -> u16 {
    let help = &scale.help;
    [
        Screen::MainMenu,
        Screen::GameSelect,
        Screen::Board,
        Screen::Settings,
        Screen::Stats,
        Screen::Achievements,
    ]
    .into_iter()
    .map(|scope| {
        let columns = Columns::new_with(help.key_padding, scope, WasteKey::Automatic, true);
        width_for_scale(&columns, help)
    })
    .max()
    .unwrap_or(help.min_width)
}

/// The widest width any offered locale needs at each step, in [`InterfaceSize::ALL`] order:
/// the drawn box has this outer width in every language, so a translated text never narrows
/// it, and the box is still limited to the terminal. A test recomputes these from the
/// catalogs and pins them, so a longer translation fails the test instead of narrowing
/// the window.
const COMMON_WIDTHS: [u16; InterfaceSize::ALL.len()] = [97, 97, 100, 104];

fn common_width_for_scale(scale: &Scale) -> u16 {
    let index = InterfaceSize::ALL
        .iter()
        .position(|size| *size == scale.size)
        .unwrap_or(0);
    COMMON_WIDTHS[index]
}

/// The widest width any offered locale needs at `scale`, measured from the catalogs; the
/// test that pins [`COMMON_WIDTHS`] uses it.
#[cfg(test)]
pub(super) fn measured_common_width(scale: &Scale) -> u16 {
    let saved = crate::i18n::locale();
    let width = crate::i18n::Locale::offered()
        .iter()
        .map(|offered| {
            crate::i18n::set_locale(*offered);
            sizing_width_for_scale(scale)
        })
        .max()
        .unwrap_or(scale.help.min_width);
    crate::i18n::set_locale(saved);
    width
}

/// The largest scale step up to `size` whose help window fits `area`.
pub(super) fn scale_in(area: Rect, size: InterfaceSize) -> &'static Scale {
    size.fit(|scale| {
        if scale.help.min_width > area.width {
            return false;
        }
        scale.size <= InterfaceSize::M || sizing_width_for_scale(scale) <= area.width
    })
    .scale()
}

/// The box of the help window, centered in `area` at the default interface scale.
#[cfg(test)]
pub(super) fn geometry(area: Rect) -> Geometry {
    geometry_for(area, InterfaceSize::default())
}

/// The box of the help window, centered in `area` at `size`.
pub(super) fn geometry_for(area: Rect, size: InterfaceSize) -> Geometry {
    let scale = scale_in(area, size);
    let width = common_width_for_scale(scale);
    dialog::boxed_for(
        area,
        width,
        frame_rows_for(area, &scale.help).saturating_sub(BOX_CHROME_ROWS),
        &buttons(),
        scale.size,
    )
}

fn slice_column(
    lines: Vec<Line<'static>>,
    sections: &[Section],
    spaced: bool,
    first: usize,
    rows: usize,
) -> Vec<Line<'static>> {
    let mut shown_lines: Vec<Line<'static>> = lines.into_iter().skip(first).take(rows).collect();
    if shown_lines.len() > 1 && is_heading(sections, spaced, first + shown_lines.len() - 1) {
        shown_lines.pop();
    }
    shown_lines
}

/// Draws the help window over `area` and returns its footer buttons.
pub fn draw(frame: &mut Frame, area: Rect, state: &HelpKeys, ctx: &ViewCtx<'_>) -> FooterMap {
    let scale = scale_in(area, ctx.settings.interface_size);
    let geometry = geometry_for(area, ctx.settings.interface_size);
    dialog::draw_box(frame, &geometry, &t(super::HELP_TITLE_KEY), ctx);
    let columns = Columns::new_with(
        scale.help.key_padding,
        state.scope,
        state.waste_key,
        state.best_move,
    );
    let (top_tab_row, text, rule, footer) = parts(geometry.body);
    draw_top_tabs(frame, top_tab_row, HelpTab::Keys, true, ctx);
    let body = text_area(text);
    let [left, _, right] = Layout::horizontal([
        Constraint::Length(columns.width_of(&columns.left)),
        Constraint::Length(scale.help.gap),
        Constraint::Fill(1),
    ])
    .areas(body);
    let first = usize::from(state.scroll);
    let rows = usize::from(text.height);
    let spaced = has_gaps(&columns.left, &columns.right, rows);
    let left_lines = columns.lines(&columns.left, spaced, ctx);
    let right_lines = columns.lines(&columns.right, spaced, ctx);
    let total = left_lines.len().max(right_lines.len());
    let left_shown = slice_column(left_lines, &columns.left, spaced, first, rows);
    let right_shown = slice_column(right_lines, &columns.right, spaced, first, rows);
    let shown = left_shown.len().max(right_shown.len());
    frame.render_widget(Paragraph::new(left_shown).style(ctx.theme.surface()), left);
    frame.render_widget(
        Paragraph::new(right_shown).style(ctx.theme.surface()),
        right,
    );
    scrollbar::draw(frame, scrollbar::track_of(text), state.metrics(), ctx);
    draw_rule(frame, rule, ctx);
    let lines_shown = Shown {
        from: first + 1,
        to: first + shown,
        total,
    };
    let buttons_drawn = draw_keys(
        frame,
        footer,
        help_keys(false, lines_shown),
        lines_shown,
        ctx,
    );
    dialog::draw_buttons(frame, &geometry, &buttons(), ctx);
    buttons_drawn
}
