//! The settings screen. Changes leave as [`Effect::Preview`] for interface rows (kept only after
//! confirmation) or [`Effect::Apply`] for all other rows.

mod arrows;
mod change;
mod controls;
pub(crate) mod dependencies;
mod descriptions;
mod font_rows;
mod game_option_rows;
mod list;
mod mouse_controls;
pub(crate) mod options;
mod plan;
mod preview;
mod priority_row;
mod sound_rows;
mod tab_fields;
pub(crate) mod tabs;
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
use self::options::{Field, Step};
use self::plan::{Pane, Places, list_box_width, plan};
use self::tabs::{Tab, TabBar, draw_tabs};
use self::typed_value::TypedValue;
use self::values::changed_for_facts;
use self::view::{
    CHROME_ROWS, ListView, draw_description, draw_list, draw_reason, draw_title, footer_segments,
    is_unavailable_field, list_width,
};
use crate::widgets::footer::{self, FooterMap, KeyHint};
use crate::widgets::sound_row::SoundRow;

use super::{Effect, ViewCtx};
use crate::action::Action;
use crate::app::Modal;

pub(crate) const FOOTER: [KeyHint; 3] = [
    (Action::Select, "settings.footer.change"),
    (Action::Back, "help.action.back"),
    (Action::Help, "help.action.help"),
];

/// State of the settings screen: active tab, per-tab focus and scroll, and last drawn hit boxes.
#[derive(Debug, Default)]
pub struct SettingsScreen {
    tab: Tab,
    focus: [usize; Tab::ALL.len()],
    first_shown: [usize; Tab::ALL.len()],
    previewing: bool,
    tab_bar: Option<TabBar>,
    rows: Vec<(usize, Rect)>,
    arrows: Option<Arrows>,
    track: Rect,
    drag: Option<u16>,
    footer: FooterMap,
    typed: Option<TypedValue>,
    sound_rows: [SoundRow; 5],
}

fn change_field(field: Option<Field>, step: Step, ctx: &ViewCtx<'_>) -> Effect {
    let Some(field) = field else {
        return Effect::None;
    };
    if field.is_action() || is_unavailable_field(field, ctx) || is_blocked(field, ctx) {
        return Effect::None;
    }
    let settings = changed_for_facts(
        field,
        ctx.settings,
        step,
        ctx.sound_styles,
        ctx.font,
        ctx.theme.has_custom(),
    );
    if field.is_interface() {
        Effect::Preview(settings)
    } else {
        Effect::Apply(settings)
    }
}

fn activate_field(field: Option<Field>, ctx: &ViewCtx<'_>) -> Effect {
    match field {
        Some(field) if is_blocked(field, ctx) => Effect::None,
        Some(Field::ClearHistory) => Effect::Open(Modal::confirm(
            "settings.confirm.clear_history",
            Effect::ClearHistory,
        )),
        _ => change_field(field, Step::Next, ctx),
    }
}

impl SettingsScreen {
    /// A settings screen opened on the `Popular` tab with its first row focused.
    pub fn new() -> Self {
        Self::default()
    }

    /// Tells the screen whether interface changes wait for confirmation (the note under the list).
    pub(crate) fn set_previewing(&mut self, previewing: bool) {
        self.previewing = previewing;
    }

    /// The tab and the focused row of that tab: a tab change is a move, not an activation.
    pub(crate) fn focus_place(&self) -> (usize, usize) {
        (self.tab.index(), self.focus_index())
    }

    #[cfg(feature = "dev")]
    pub(crate) fn dev_state(&self) -> (Tab, usize, Option<Field>, bool) {
        (
            self.tab,
            self.focus_index(),
            self.focused_field(),
            self.previewing,
        )
    }

    fn active_fields(&self) -> &'static [Field] {
        self.tab.fields()
    }

    fn focus_index(&self) -> usize {
        let len = self.active_fields().len();
        self.focus[self.tab.index()].min(len.saturating_sub(1))
    }

    fn focused_field(&self) -> Option<Field> {
        self.active_fields().get(self.focus_index()).copied()
    }

    fn switch_tab(&mut self, tab: Tab) {
        self.tab = tab;
        self.arrows = None;
        self.track = Rect::default();
        self.drag = None;
        self.typed = None;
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

    fn repair_focus(&mut self, ctx: &ViewCtx<'_>) {
        if self
            .typed
            .as_ref()
            .is_some_and(|typed| is_blocked(typed.field(), ctx))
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

    /// Draws the title, the tab bar, the active tab's rows, the preview pane (or hidden note), the
    /// description, the status/preview note, and the key hints.
    pub fn draw(&mut self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        self.repair_focus(ctx);
        let fields = self.active_fields();
        let content_width = list_width(fields, area.width, self.typed.as_ref(), ctx);
        let body_rows = area.height.saturating_sub(CHROME_ROWS);
        let mut plan = plan(area.width, body_rows, content_width, fields.len());
        if !self.tab.has_preview() {
            plan.pane = Pane::Hidden;
            plan.list_rows = u16::try_from(fields.len())
                .unwrap_or(u16::MAX)
                .min(body_rows);
        }
        let (band_rows, below_rows) = match plan.pane {
            Pane::Side { rows, .. } => (plan.list_rows.max(rows), 0),
            Pane::Below { rows, .. } => (plan.list_rows, rows),
            Pane::Hidden => (plan.list_rows, 0),
        };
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
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(band_rows),
            Constraint::Length(1),
            Constraint::Length(below_rows),
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .areas(area);

        let focus = self.focus_index();
        let shown = usize::from(plan.list_rows);
        let tab_index = self.tab.index();
        let last_reachable = fields
            .iter()
            .rposition(|field| !is_blocked(*field, ctx))
            .unwrap_or_else(|| fields.len().saturating_sub(1));
        self.first_shown[tab_index] = first_shown(
            fields.len(),
            focus,
            shown,
            self.first_shown[tab_index],
            last_reachable,
        );
        draw_title(
            frame,
            title_area,
            shown < fields.len(),
            focus,
            fields.len(),
            ctx,
        );
        self.tab_bar = Some(draw_tabs(frame, tab_area, self.tab, ctx));

        let list_box = list_box_width(content_width, area.width, shown < fields.len());
        let places = Places::new(plan.pane, list_box, (list_area, below_area));
        let drawn = draw_list(
            frame,
            Rect {
                height: plan.list_rows.min(places.list.height),
                ..places.list
            },
            ListView {
                fields,
                focus,
                first_shown: self.first_shown[tab_index],
                columns: area.width,
                typed: self.typed.as_ref(),
            },
            &mut self.sound_rows,
            ctx,
        );
        self.rows = drawn.rows;
        self.arrows = drawn.arrows;
        self.track = drawn.track;
        if self.track.width == 0 {
            self.drag = None;
        }

        match places.pane {
            Some(pane) => preview::draw(frame, pane, ctx),
            None if self.tab.has_preview() => {
                preview::draw_hidden_note(frame, note_area, plan.pane, ctx)
            }
            None => {}
        }
        draw_description(frame, description_area, self.focused_field(), ctx);
        draw_reason(
            frame,
            reason_area,
            self.previewing,
            self.focused_field(),
            self.typed.as_ref(),
            ctx,
        );
        self.footer = footer::draw(
            frame,
            footer_area,
            &footer_segments(ctx, self.focused_field(), self.typed.as_ref()),
            Alignment::Center,
            footer::key_style(ctx),
            ctx,
        );
    }
}
