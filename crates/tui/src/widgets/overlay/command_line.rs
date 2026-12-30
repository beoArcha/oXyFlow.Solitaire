//! The "Command line" tab of the help window: the text printed by `oxysol --help`, read from the
//! `cli.help` localization key so the two never differ. It scrolls inside the same box as the
//! other tabs: Up, Down, PageUp, PageDown, Home, End and the mouse wheel.

use ratatui::Frame;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::HELP_TITLE_KEY;
use super::dialog::{self, Geometry};
use super::help;
use super::tabs::{HelpTab, Shown, draw_keys, draw_top_tabs, help_keys};
use crate::action::Nav;
use crate::effect::Effect;
use crate::i18n::t;
use crate::layout::InterfaceSize;
use crate::mouse;
use crate::view::ViewCtx;
use crate::widgets::footer::FooterMap;
use crate::widgets::scrollbar::{self, Metrics};

/// Rows of text visible at once at 100 by 30: the box body minus the tab row, the separator row and
/// the footer row.
pub const VIEW_ROWS: usize = 21;

/// Lines PageUp and PageDown move the text.
const PAGE_LINES: i32 = 20;
/// Lines one mouse wheel notch moves the text.
const WHEEL_LINES: i32 = 3;
/// Character that ends a heading line.
const HEADING_SUFFIX: char = ':';
/// Rows of the tab strip at the top of the help box.
const TAB_ROW_ROWS: u16 = 1;
/// Rows of the separator rule above the footer.
const RULE_ROWS: u16 = 1;
/// Rows of the footer hint row.
const FOOTER_ROWS: u16 = 1;

/// The open tab: the first visible line of the text and the text rows the box shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandLine {
    pub scroll: u16,
    pub anchor: usize,
    drag: Option<u16>,
    view: u16,
}

impl Default for CommandLine {
    fn default() -> Self {
        Self::new()
    }
}

impl CommandLine {
    /// The tab opened at the top, with the text rows of the smallest window.
    pub const fn new() -> Self {
        Self {
            scroll: 0,
            anchor: 0,
            drag: None,
            view: VIEW_ROWS as u16,
        }
    }

    /// Takes the number of text rows the box shows at the current size.
    fn set_view(&mut self, rows: u16) {
        self.view = rows;
    }

    /// The largest value of `scroll`: the last line sits on the last row.
    pub fn max_scroll(&self) -> u16 {
        u16::try_from(lines().len().saturating_sub(usize::from(self.view))).unwrap_or(u16::MAX)
    }

    /// Scrolls by `lines` (negative goes up), staying inside the text.
    pub fn scroll_by(&mut self, lines: i32) {
        let target = i32::from(self.scroll).saturating_add(lines);
        let clamped = target.clamp(0, i32::from(self.max_scroll()));
        self.scroll = u16::try_from(clamped).unwrap_or(0);
        self.capture_anchor();
    }

    /// Scrolls to the first (`false`) or the last line.
    pub fn scroll_to(&mut self, end: bool) {
        self.scroll = if end { self.max_scroll() } else { 0 };
        self.capture_anchor();
    }

    /// Takes the anchor of the current scroll from the text lines.
    pub fn capture_anchor(&mut self) {
        let counts = super::scroll_anchor::counts_of_lines(&lines());
        self.note_anchor(&counts);
    }

    /// Takes the anchor of the current scroll from `counts`, one non-blank count per row.
    pub fn note_anchor(&mut self, counts: &[usize]) {
        self.anchor = super::scroll_anchor::anchor_of(counts, usize::from(self.scroll));
    }

    /// Puts the first visible row on the stored anchor in `counts`, clamped to `view` rows.
    pub fn apply_anchor(&mut self, counts: &[usize], view: u16) {
        let offset = super::scroll_anchor::offset_of(counts, self.anchor, usize::from(view));
        self.scroll = u16::try_from(offset).unwrap_or(0);
    }

    fn metrics(&self, view: u16) -> Metrics {
        Metrics {
            total: lines().len(),
            view: usize::from(view),
            offset: usize::from(self.scroll),
        }
    }

    fn scroll_to_line(&mut self, line: usize) {
        let clamped = line.min(usize::from(self.max_scroll()));
        self.scroll = u16::try_from(clamped).unwrap_or(0);
        self.capture_anchor();
    }
}

/// The lines of the text: the `--help` output of the current language.
pub fn lines() -> Vec<String> {
    t("cli.help").lines().map(str::to_owned).collect()
}

pub(super) fn is_heading(line: &str) -> bool {
    line.ends_with(HEADING_SUFFIX) && !line.starts_with(' ')
}

/// Handles a key while the tab is open. `None` keeps it open; `Some(effect)` closes it.
pub fn handle_for(
    state: &mut CommandLine,
    _key: &KeyEvent,
    action: Option<Nav>,
    area: Rect,
    size: InterfaceSize,
) -> Option<Effect> {
    state.set_view(help::view_rows_for(area, size));
    if let Some(scrolling) = super::scroll::key(action, PAGE_LINES) {
        state.scroll = super::scroll::target(state.scroll, state.max_scroll(), scrolling);
        state.capture_anchor();
        return None;
    }
    match action? {
        Nav::Select | Nav::Back => Some(Effect::None),
        Nav::Up
        | Nav::Down
        | Nav::Left
        | Nav::Right
        | Nav::FocusNext
        | Nav::FocusPrevious
        | Nav::Quit
        | Nav::ForceQuit
        | Nav::Help
        | Nav::Rules
        | Nav::PageUp
        | Nav::PageDown
        | Nav::Home
        | Nav::End => None,
    }
}

/// Handles a mouse event: the wheel scrolls, a click on Close closes the tab (`Some`). `area` is
/// the whole screen.
pub fn handle_mouse_for(
    state: &mut CommandLine,
    area: Rect,
    event: &MouseEvent,
    size: InterfaceSize,
) -> Option<Effect> {
    let geometry = geometry_for(area, size);
    let text = parts(geometry.body).text;
    state.set_view(text.height);
    if let Some(scrolling) = super::scroll::wheel(event, WHEEL_LINES) {
        state.scroll = super::scroll::target(state.scroll, state.max_scroll(), scrolling);
        state.capture_anchor();
    }
    let track = scrollbar::track_of(text);
    let metrics = state.metrics(track.height);
    if let Some(line) = scrollbar::handle_mouse(event, track, metrics, &mut state.drag) {
        state.scroll_to_line(line);
    }
    let cell = mouse::left_press(event)?;
    dialog::button_at(&geometry, cell).map(|_| Effect::None)
}

fn parts(body: Rect) -> Parts {
    let [tabs, text, rule, footer] = Layout::vertical([
        Constraint::Length(TAB_ROW_ROWS),
        Constraint::Fill(1),
        Constraint::Length(RULE_ROWS),
        Constraint::Length(FOOTER_ROWS),
    ])
    .areas(body);
    Parts {
        tabs,
        text,
        rule,
        footer,
    }
}

struct Parts {
    tabs: Rect,
    text: Rect,
    rule: Rect,
    footer: Rect,
}

/// The box of the tab at `size`: the same as the other tabs, so switching does not move it.
pub fn geometry_for(area: Rect, size: InterfaceSize) -> Geometry {
    help::geometry_for(area, size)
}

/// Draws the tab over `area` and returns its footer buttons.
pub fn draw(frame: &mut Frame, area: Rect, state: &CommandLine, ctx: &ViewCtx<'_>) -> FooterMap {
    let geometry = geometry_for(area, ctx.settings.interface_size);
    dialog::draw_box(frame, &geometry, &t(HELP_TITLE_KEY), ctx);
    let Parts {
        tabs,
        text,
        rule,
        footer,
    } = parts(geometry.body);
    draw_top_tabs(frame, tabs, HelpTab::CommandLine, true, ctx);
    let all = lines();
    let first = usize::from(state.scroll);
    let plain = ctx.theme.surface();
    let mut shown: Vec<Line> = all
        .iter()
        .skip(first)
        .take(usize::from(text.height))
        .map(|line| {
            if is_heading(line) {
                Line::styled(line.clone(), ctx.theme.heading())
            } else {
                Line::styled(line.clone(), plain)
            }
        })
        .collect();
    if shown.len() > 1
        && all
            .get(first + shown.len() - 1)
            .is_some_and(|line| is_heading(line))
    {
        shown.pop();
    }
    let count = shown.len();
    frame.render_widget(Paragraph::new(shown).style(plain), help::text_area(text));
    scrollbar::draw(
        frame,
        scrollbar::track_of(text),
        state.metrics(text.height),
        ctx,
    );
    help::draw_rule(frame, rule, ctx);
    let lines_shown = Shown {
        from: first + 1,
        to: first + count,
        total: all.len(),
    };
    let buttons_drawn = draw_keys(
        frame,
        footer,
        help_keys(false, lines_shown),
        lines_shown,
        ctx,
    );
    dialog::draw_buttons(frame, &geometry, &help::buttons(), ctx);
    buttons_drawn
}
