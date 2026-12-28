//! The settings screen. Every change applies and saves immediately, and changed rows can be reset
//! individually with Backspace or by clicking their mark.

mod arrows;
mod change;
mod controls;
mod dependencies;
mod descriptions;
mod font_rows;
mod key_line;
mod list;
mod listen;
mod mouse_controls;
mod notes;
pub(crate) mod options;
mod plan;
mod playing;
mod preview;
mod priority_row;
mod reset;
mod rules_rows;
mod season_columns;
mod season_rows;
mod season_text;
mod sound_rows;
pub(crate) mod tab_fields;
mod tab_lines;
pub(crate) mod tabs;
#[cfg(feature = "dev")]
mod targets;
#[cfg(test)]
mod tests;
mod typed_value;
mod values;
mod view;

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};

use self::arrows::Arrows;
use self::dependencies::is_blocked;
use self::list::{first_shown, repair_focus, step_reachable};
pub(crate) use self::listen::{LEVEL_ZERO_KEY, output_silence};
use self::options::{Field, SoundField};
use self::plan::{Places, Plan, list_box_width, plan};
pub(crate) use self::season_text::{changes_text, last_day_text};
use self::sound_rows::SLIDER_ROWS;
use self::tab_lines::TabLines;
pub use self::tabs::Tab;
use self::tabs::{TabBar, draw_tabs};
use self::typed_value::TypedValue;
pub(crate) use self::values::BoardScale;
use self::view::{ListView, draw_description, draw_list, draw_title, list_width};
use super::{Effect, ViewCtx};
use crate::action::{Action, Nav};
use crate::widgets::footer::{self, FooterMap, KeyHint};
use crate::widgets::sound_row::SoundRow;

pub(crate) const FOOTER: [KeyHint; 3] = [
    (Action::Nav(Nav::Select), "settings.footer.change"),
    (Action::Nav(Nav::Back), "help.action.back"),
    (Action::Nav(Nav::Help), "help.action.help"),
];

const TITLE_ROWS: u16 = 1;
const SECTION_GAP_ROWS: u16 = 1;
const TAB_BAR_ROWS: u16 = 1;
const NOTE_ROWS: u16 = 1;
const DESCRIPTION_ROWS: u16 = 2;
const REASON_ROWS: u16 = 1;
const FOOTER_ROWS: u16 = 1;

/// Rows of the screen outside the list band: title, gaps, tab bar, note line, two lines of
/// description, reason line and footer.
pub(super) const CHROME_ROWS: u16 = TITLE_ROWS
    + TAB_BAR_ROWS
    + NOTE_ROWS
    + DESCRIPTION_ROWS
    + REASON_ROWS
    + FOOTER_ROWS
    + 3 * SECTION_GAP_ROWS;

/// State of the settings screen: active tab, per-tab focus and scroll, and last drawn hit boxes.
#[derive(Debug, Default)]
pub struct SettingsScreen {
    tab: Tab,
    focus: [usize; Tab::ALL.len()],
    first_shown: [usize; Tab::ALL.len()],
    rules_lines: Option<TabLines>,
    board_scale: Option<BoardScale>,
    tab_bar: Option<TabBar>,
    rows: Vec<(usize, Rect)>,
    values: Vec<(usize, Rect)>,
    /// The choice for the beginning in each drawn season row.
    choices: Vec<(usize, Rect)>,
    marks: Vec<(usize, Rect)>,
    arrows: Option<Arrows>,
    listen: Vec<(usize, Rect)>,
    track: Rect,
    drag: Option<u16>,
    footer: FooterMap,
    other_pane_focused: bool,
    typed: Option<TypedValue>,
    genre_refused: bool,
    refused: bool,
    sound_rows: [SoundRow; SLIDER_ROWS],
}

impl SettingsScreen {
    /// A settings screen opened on the `Popular` tab with its first row focused.
    pub fn new() -> Self {
        Self::default()
    }

    /// Resets the screen to `Popular` and its first row when the player opens Settings anew.
    pub(crate) fn reset_to_popular(&mut self) {
        self.focus = [0; Tab::ALL.len()];
        self.first_shown = [0; Tab::ALL.len()];
        self.rules_lines = None;
        self.switch_tab(Tab::Popular);
    }

    /// Tells the screen which step the running game's board resolved, for the interface size row.
    pub(crate) fn set_board_scale(&mut self, board_scale: Option<BoardScale>) {
        self.board_scale = board_scale;
    }

    /// Records whether a docked pane holds the focus, so the focused row keeps its marker
    /// and its arrows but is drawn muted.
    pub fn set_other_pane_focused(&mut self, focused: bool) {
        self.other_pane_focused = focused;
    }

    /// Whether the last input hit an inert row; reading it forgets it.
    pub(crate) fn take_refused(&mut self) -> bool {
        std::mem::take(&mut self.refused)
    }

    /// The tab and the focused row of that tab.
    pub(crate) fn focus_place(&self) -> (usize, usize) {
        (self.tab.index(), self.focus_index())
    }

    #[cfg(feature = "dev")]
    pub(crate) fn dev_state(&self) -> (Tab, usize, Option<Field>) {
        (self.tab, self.focus_index(), self.focused_field())
    }

    fn ensure_rules_lines(&mut self, ctx: &ViewCtx<'_>) {
        if self.tab == Tab::Rules && self.rules_lines.is_none() {
            let current = ctx.saved.map(|saved| saved.variant.rules().family());
            self.rules_lines = Some(rules_rows::lines(current));
        }
    }

    fn tab_lines(&self, tab: Tab) -> &TabLines {
        if tab == Tab::Rules
            && let Some(lines) = &self.rules_lines
        {
            return lines;
        }
        tab.lines()
    }

    fn active_lines(&self) -> &TabLines {
        self.tab_lines(self.tab)
    }

    fn active_fields(&self) -> &[Field] {
        self.active_lines().fields()
    }

    fn focus_index(&self) -> usize {
        let len = self.active_fields().len();
        self.focus[self.tab.index()].min(len.saturating_sub(1))
    }

    fn focused_field(&self) -> Option<Field> {
        self.active_fields().get(self.focus_index()).copied()
    }

    fn switch_tab(&mut self, tab: Tab) {
        if tab != self.tab && tab == Tab::Rules {
            self.rules_lines = None;
        }
        self.tab = tab;
        self.arrows = None;
        self.values.clear();
        self.choices.clear();
        self.marks.clear();
        self.listen.clear();
        self.track = Rect::default();
        self.drag = None;
        self.typed = None;
        self.genre_refused = false;
        for row in &mut self.sound_rows {
            row.clear();
        }
    }

    fn move_focus(&mut self, forward: bool, ctx: &ViewCtx<'_>) {
        self.repair_focus(ctx);
        let fields = self.active_fields();
        let current = self.focus_index();
        self.focus[self.tab.index()] = step_reachable(fields.len(), current, forward, |index| {
            fields
                .get(index)
                .is_some_and(|field| !is_blocked(*field, ctx))
        });
    }

    fn move_focus_clamped(&mut self, forward: bool, steps: usize, ctx: &ViewCtx<'_>) {
        self.repair_focus(ctx);
        let fields = self.active_fields();
        let reachable: Vec<usize> = (0..fields.len())
            .filter(|index| fields.get(*index).is_some_and(|f| !is_blocked(*f, ctx)))
            .collect();
        let Some(pos) = reachable
            .iter()
            .position(|index| *index == self.focus_index())
        else {
            return;
        };
        let next_pos = if forward {
            pos.saturating_add(steps)
                .min(reachable.len().saturating_sub(1))
        } else {
            pos.saturating_sub(steps)
        };
        if let Some(&target) = reachable.get(next_pos) {
            self.focus[self.tab.index()] = target;
        }
    }

    fn focus_edge(&mut self, first: bool, ctx: &ViewCtx<'_>) {
        self.repair_focus(ctx);
        let fields = self.active_fields();
        let mut reachable = (0..fields.len())
            .filter(|index| fields.get(*index).is_some_and(|f| !is_blocked(*f, ctx)));
        let target = if first {
            reachable.next()
        } else {
            reachable.next_back()
        };
        if let Some(target) = target {
            self.focus[self.tab.index()] = target;
        }
    }

    fn repair_focus(&mut self, ctx: &ViewCtx<'_>) {
        if self
            .typed
            .as_ref()
            .is_some_and(|typed| is_blocked(Field::Sound(SoundField::Slider(typed.slider())), ctx))
        {
            self.typed = None;
        }
        let fields = self.active_fields();
        let tab = self.tab.index();
        self.focus[tab] = repair_focus(fields.len(), self.focus[tab], |index| {
            fields
                .get(index)
                .is_some_and(|field| !is_blocked(*field, ctx))
        });
    }

    fn focus_field(&mut self, target: Field) {
        if let Some(index) = self
            .active_fields()
            .iter()
            .position(|field| *field == target)
        {
            self.focus[self.tab.index()] = index;
        }
    }

    /// The plan of `tab` in `area` and the columns of its list box.
    fn plan_of(&self, tab: Tab, area: Rect, ctx: &ViewCtx<'_>) -> (Plan, u16) {
        let tab_lines = self.tab_lines(tab);
        let lines = tab_lines.lines().len();
        let typed = self.typed.as_ref();
        let columns = list_width(tab, tab_lines, area.width, typed, self.board_scale, ctx);
        let body_rows = area.height.saturating_sub(CHROME_ROWS);
        let planned = if tab.has_preview() {
            plan(area.width, body_rows, columns, lines)
        } else {
            Plan::without_pane(body_rows, lines)
        };
        let scrolls = usize::from(planned.list_rows) < lines;
        (planned, list_box_width(columns, area.width, scrolls))
    }

    /// Draws the title, the tab bar, the active tab's rows, the preview pane (or hidden note), the
    /// note line, the description, the reason line and the key hints.
    pub fn draw(&mut self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        self.ensure_rules_lines(ctx);
        self.repair_focus(ctx);
        let focus = self.focus_index();
        let tab_index = self.tab.index();
        let plans = Tab::ALL.map(|tab| self.plan_of(tab, area, ctx));
        let (plan, list_box) = plans[tab_index];
        let tallest = tallest_rows(&plans);
        let (_, below_rows) = plan.rows();
        let band_rows = tallest - below_rows;
        let [
            _,
            title_area,
            _,
            tab_area,
            _,
            list_area,
            _,
            below_area,
            note_area,
            description_area,
            reason_area,
            _,
            footer_area,
        ] = Layout::vertical([
            Constraint::Length(area.height.saturating_sub(CHROME_ROWS + tallest) / 2),
            Constraint::Length(TITLE_ROWS),
            Constraint::Length(SECTION_GAP_ROWS),
            Constraint::Length(TAB_BAR_ROWS),
            Constraint::Length(SECTION_GAP_ROWS),
            Constraint::Length(band_rows),
            Constraint::Length(SECTION_GAP_ROWS),
            Constraint::Length(below_rows),
            Constraint::Length(NOTE_ROWS),
            Constraint::Length(DESCRIPTION_ROWS),
            Constraint::Length(REASON_ROWS),
            Constraint::Fill(1),
            Constraint::Length(FOOTER_ROWS),
        ])
        .areas(area);

        let shown = usize::from(plan.list_rows);
        let current_first = self.first_shown[tab_index];
        let (total, field_count, new_first) = {
            let lines = self.active_lines();
            let fields = lines.fields();
            let total = lines.lines().len();
            let focus_line = lines.line_of(focus);
            let last_reachable = fields
                .iter()
                .rposition(|field| !is_blocked(*field, ctx))
                .map_or(total.saturating_sub(1), |index| lines.line_of(index));
            let next_first = first_shown(
                total,
                (lines.top_of(focus_line), focus_line),
                shown,
                current_first,
                last_reachable,
            );
            (total, fields.len(), next_first)
        };
        self.first_shown[tab_index] = new_first;
        draw_title(frame, title_area, shown < total, focus, field_count, ctx);
        self.tab_bar = Some(draw_tabs(frame, tab_area, self.tab, ctx));

        let block = block_width(&plans);
        let places = Places::new(plan.pane, (list_box, block), (list_area, below_area));
        let lines = self
            .rules_lines
            .as_ref()
            .filter(|_| self.tab == Tab::Rules)
            .unwrap_or_else(|| self.tab.lines());
        let drawn = draw_list(
            frame,
            Rect {
                height: plan.list_rows.min(places.list.height),
                ..places.list
            },
            ListView {
                lines,
                focus,
                first_shown: self.first_shown[tab_index],
                columns: area.width,
                track_width: self.tab.track_width(),
                typed: self.typed.as_ref(),
                on_sound_tab: self.tab == Tab::Sound,
                other_pane_focused: self.other_pane_focused,
                board_scale: self.board_scale,
            },
            &mut self.sound_rows,
            ctx,
        );
        self.rows = drawn.rows;
        self.values = drawn.values;
        self.choices = drawn.choices;
        self.marks = drawn.marks;
        self.arrows = drawn.arrows;
        self.listen = drawn.listen;
        self.track = drawn.track;
        if self.track.width == 0 {
            self.drag = None;
        }

        match places.pane {
            Some(pane) => preview::draw(frame, pane, ctx),
            None if self.tab.has_preview() => {
                preview::draw_hidden_note(frame, note_area, plan.pane, ctx)
            }
            None if self.tab == Tab::Sound => playing::draw(frame, note_area, ctx),
            None => {}
        }
        draw_description(frame, description_area, self.focused_field(), ctx);
        self.draw_reason(frame, reason_area, ctx);
        self.footer = footer::draw(
            frame,
            footer_area,
            &self.key_line(footer_area.width, ctx),
            Alignment::Center,
            footer::key_style(ctx),
            ctx,
        );
        #[cfg(feature = "dev")]
        crate::trace::record(
            crate::trace::TraceEntry::new(
                crate::trace::TraceRole::Pane,
                area,
                area.width,
                !self.other_pane_focused,
            )
            .with_tag("settings"),
        );
        #[cfg(feature = "dev")]
        self.record_interface_fallback(ctx);
    }
}

/// The plan and the list box columns of every tab, in bar order.
type Plans = [(Plan, u16); Tab::ALL.len()];

/// The rows of the tallest tab, with its pane. Every tab takes as many, so the tab bar and the
/// description keep their rows when the tab changes.
fn tallest_rows(plans: &Plans) -> u16 {
    plans
        .iter()
        .map(|(plan, _)| {
            let (band, below) = plan.rows();
            band + below
        })
        .max()
        .unwrap_or_default()
}

/// The columns of the widest tab: every tab starts where it does, so the list keeps its left edge
/// when the tab changes.
fn block_width(plans: &Plans) -> u16 {
    plans
        .iter()
        .map(|(plan, list_box)| plan.columns(*list_box))
        .max()
        .unwrap_or_default()
}
