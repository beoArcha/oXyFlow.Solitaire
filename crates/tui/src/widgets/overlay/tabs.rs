//! The top tabs of the help window ("Keys", "Rules" and "Command line") and the key line that
//! the scrolling windows share.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::dialog;
use crate::action::Nav;
use crate::i18n::{t, tf};
use crate::layout::InterfaceSize;
use crate::view::ViewCtx;
use crate::widgets::controls::Ground;
use crate::widgets::controls::keys::{KeyLine, SCROLL_KEY, note_columns};
use crate::widgets::footer::FooterMap;

/// Columns between two top tabs.
const TAB_GAP: u16 = 2;
/// Columns of a top-tab arrow, padding included.
const ARROW_COLUMNS: u16 = 3;
/// Columns the brackets or spaces around a tab label take.
const TAB_FRAME_COLUMNS: u16 = 2;
/// Localization key of the visible-range counter in the footer.
const POSITION_KEY: &str = "help.rules.position";
/// The widest position a rules page has at the default scale.
const WIDEST_SHOWN: Shown = Shown {
    from: 20,
    to: 39,
    total: 99,
};
const TAB_ACTIONS: [(Nav, HelpTab); 2] = [(Nav::Help, HelpTab::Keys), (Nav::Rules, HelpTab::Rules)];

/// Which tab of the help window is active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpTab {
    Keys,
    Rules,
    CommandLine,
}

impl HelpTab {
    /// Every top tab in display order.
    pub const ALL: [HelpTab; 3] = [HelpTab::Keys, HelpTab::Rules, HelpTab::CommandLine];

    /// Whether this tab owns a second row of sub-tabs (so Left/Right switch sub-tabs instead of
    /// top tabs).
    pub const fn has_sub_tabs(self) -> bool {
        match self {
            HelpTab::Keys | HelpTab::CommandLine => false,
            HelpTab::Rules => true,
        }
    }

    /// Top tab opened directly by `action`, if any.
    pub fn from_nav(action: Nav) -> Option<Self> {
        TAB_ACTIONS
            .iter()
            .find_map(|(mapped, tab)| (*mapped == action).then_some(*tab))
    }

    /// Localization key for the tab label.
    pub const fn label_key(self) -> &'static str {
        match self {
            HelpTab::Keys => "help.tab.keys",
            HelpTab::Rules => "help.tab.rules",
            HelpTab::CommandLine => "help.tab.command_line",
        }
    }

    /// The tab to the right, wrapping around.
    pub const fn next(self) -> Self {
        match self {
            HelpTab::Keys => HelpTab::Rules,
            HelpTab::Rules => HelpTab::CommandLine,
            HelpTab::CommandLine => HelpTab::Keys,
        }
    }

    /// The tab to the left, wrapping around.
    pub const fn previous(self) -> Self {
        match self {
            HelpTab::Keys => HelpTab::CommandLine,
            HelpTab::Rules => HelpTab::Keys,
            HelpTab::CommandLine => HelpTab::Rules,
        }
    }
}

/// Where the top tab strip puts its tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TopTabs {
    pub keys: Rect,
    pub rules: Rect,
    pub command_line: Rect,
    pub previous: Rect,
    pub next: Rect,
}

impl TopTabs {
    /// The rectangle of `tab`.
    pub const fn rect(&self, tab: HelpTab) -> Rect {
        match tab {
            HelpTab::Keys => self.keys,
            HelpTab::Rules => self.rules,
            HelpTab::CommandLine => self.command_line,
        }
    }

    /// The tab under `cell`, if any.
    pub fn tab_at(&self, cell: (u16, u16)) -> Option<HelpTab> {
        HelpTab::ALL
            .into_iter()
            .find(|tab| crate::mouse::contains(self.rect(*tab), cell))
    }

    /// The tab a click on an arrow goes to, if `cell` lies on one.
    pub fn arrow_target(&self, current: HelpTab, cell: (u16, u16)) -> Option<HelpTab> {
        if crate::mouse::contains(self.previous, cell) {
            Some(current.previous())
        } else if crate::mouse::contains(self.next, cell) {
            Some(current.next())
        } else {
            None
        }
    }
}

fn tab_width(tab: HelpTab) -> u16 {
    dialog::columns_of(&t(tab.label_key())).saturating_add(TAB_FRAME_COLUMNS)
}

/// The row of the box body that holds the top tabs.
pub fn top_row(body: Rect) -> Rect {
    let [row, _] = Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(body);
    row
}

/// Places the three tabs centered in `row`.
pub fn top_tabs(row: Rect) -> TopTabs {
    let widths = HelpTab::ALL.map(tab_width);
    let gaps = u16::try_from(HelpTab::ALL.len().saturating_sub(1)).unwrap_or(u16::MAX);
    let total = widths
        .iter()
        .fold(0_u16, |sum, width| sum.saturating_add(*width))
        .saturating_add(TAB_GAP.saturating_mul(gaps));
    let mut x = row.x.saturating_add(row.width.saturating_sub(total) / 2);
    let [keys, rules, command_line] = widths.map(|width| {
        let rect = Rect::new(x, row.y, width, 1).intersection(row);
        x = x.saturating_add(width).saturating_add(TAB_GAP);
        rect
    });
    TopTabs {
        keys,
        rules,
        command_line,
        previous: Rect::new(
            keys.x.saturating_sub(ARROW_COLUMNS),
            row.y,
            ARROW_COLUMNS,
            1,
        )
        .intersection(row),
        next: Rect::new(command_line.right(), row.y, ARROW_COLUMNS, 1).intersection(row),
    }
}

/// The arrows on the left and right sides of the top tab row while it has the focus.
pub fn arrows(ctx: &ViewCtx<'_>) -> (String, String) {
    (
        format!(" {} ", ctx.glyphs.focus_right),
        format!(" {} ", ctx.glyphs.focus_left),
    )
}

/// Draws the tabs in `row`. The active tab is shown in brackets in bold underlined accent text;
/// when `focused` is true, the row also shows the arrows.
pub fn draw_top_tabs(
    frame: &mut Frame,
    row: Rect,
    current: HelpTab,
    focused: bool,
    ctx: &ViewCtx<'_>,
) {
    let placed = top_tabs(row);
    let plain = ctx.theme.surface();
    if focused {
        let (left, right) = arrows(ctx);
        frame.render_widget(Paragraph::new(Line::styled(left, plain)), placed.previous);
        frame.render_widget(Paragraph::new(Line::styled(right, plain)), placed.next);
    }
    for tab in HelpTab::ALL {
        let name = t(tab.label_key());
        let (text, style) = if tab == current {
            (format!("[{name}]"), ctx.theme.active_tab())
        } else {
            (format!(" {name} "), plain)
        };
        frame.render_widget(Paragraph::new(Line::styled(text, style)), placed.rect(tab));
    }
}

pub(crate) const NEXT_TAB_KEY: &str = "help.tab.next";

/// The key line of a scrolling window: `Game` on the Rules tab, the next tab, and Enter, which
/// presses Close. The hint for scrolling goes when the whole text is in view.
pub fn help_keys(game_switch: bool, shown: Shown) -> KeyLine {
    let mut keys = scroll_keys(shown);
    if game_switch {
        keys = keys.several(&[Nav::Left, Nav::Right], &t("help.rules.game"));
    }
    keys.may_drop()
        .one(Nav::FocusNext, &t(NEXT_TAB_KEY))
        .one(Nav::Select, &t(super::CLOSE_KEY))
}

/// A key line that names the arrows while a text has more lines than the window shows.
pub(super) fn scroll_keys(shown: Shown) -> KeyLine {
    if shown.position().is_empty() {
        KeyLine::default()
    } else {
        KeyLine::default().several(&[Nav::Up, Nav::Down], &t(SCROLL_KEY))
    }
}

/// The lines of a text that a window shows, counted from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shown {
    pub from: usize,
    pub to: usize,
    pub total: usize,
}

impl Shown {
    /// The visible range, or nothing when the whole text is in view.
    pub fn position(self) -> String {
        let Self { from, to, total } = self;
        if from <= 1 && to >= total {
            return String::new();
        }
        tf(
            POSITION_KEY,
            &[
                ("from", &from.to_string()),
                ("to", &to.to_string()),
                ("total", &total.to_string()),
            ],
        )
    }
}

/// Outer box width in which the key line of the Rules tab and the position fit whole.
pub(super) fn rules_footer_min_width() -> u16 {
    help_keys(true, WIDEST_SHOWN)
        .width()
        .saturating_add(note_columns(&WIDEST_SHOWN.position()))
        .saturating_add(InterfaceSize::default().scale().dialog.chrome_columns)
}

/// Draws the key line of a scrolling window in `row`, with the visible range at the right end.
pub fn draw_keys(
    frame: &mut Frame,
    row: Rect,
    keys: KeyLine,
    shown: Shown,
    ctx: &ViewCtx<'_>,
) -> FooterMap {
    let row = row.inner(Margin::new(1, 0));
    keys.draw_beside(frame, row, &shown.position(), Ground::Window, ctx)
}
