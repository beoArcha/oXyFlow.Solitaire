//! The tabs of the settings screen and their bar.

use std::sync::LazyLock;

use ratatui::Frame;
#[cfg(any(test, feature = "dev"))]
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::options::Field;
use super::rules_rows;
use super::season_rows;
use super::tab_fields;
use super::tab_lines::TabLines;
use crate::i18n::t;
use crate::mouse::contains;
use crate::screens::ViewCtx;
use crate::screens::listed_enum;
use crate::settings::seasons::SEASONS;
use crate::text::columns_of;
use crate::theme::Token;
use crate::widgets::slider::TRACK_WIDTH;

const ARROW_WIDTH: u16 = 2;
/// Columns between two tabs: a line with a space at each side.
const SEPARATOR_WIDTH: u16 = 3;
/// Columns between two tabs in a language whose names leave no room for the spaces.
const NARROW_SEPARATOR_WIDTH: u16 = 1;
const TAB_PADDING: u16 = 2;
/// A slider track of one cell for every 10%.
const SHORT_TRACK_WIDTH: u16 = 11;

listed_enum! {
    #[derive(Default)]
    pub enum Tab {
        Display,
        Cards,
        Sound,
        #[default]
        Popular,
        Gameplay,
        Rules,
        Seasons,
        System,
    }
}

static LINES: LazyLock<[TabLines; Tab::ALL.len()]> = LazyLock::new(|| {
    Tab::ALL.map(|tab| match tab {
        Tab::Display => TabLines::new(tab_fields::display()),
        Tab::Cards => TabLines::new(tab_fields::cards()),
        Tab::Sound => TabLines::new(tab_fields::sound()),
        Tab::Popular => TabLines::new(tab_fields::popular()),
        Tab::Gameplay => TabLines::new(tab_fields::gameplay()),
        Tab::Rules => rules_rows::lines(None),
        Tab::Seasons => TabLines::new(season_rows::sections(SEASONS)),
        Tab::System => TabLines::new(tab_fields::system()),
    })
});

impl Tab {
    /// The stable id of the tab, in the vocabulary of the board's action names; it is also the
    /// `mode` the snapshot reports while the tab is open.
    pub const fn id(self) -> &'static str {
        match self {
            Tab::Display => "display",
            Tab::Cards => "cards",
            Tab::Sound => "sound",
            Tab::Popular => "popular",
            Tab::Gameplay => "gameplay",
            Tab::Rules => "rules",
            Tab::Seasons => "seasons",
            Tab::System => "system",
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|tab| *tab == self).unwrap_or(0)
    }

    /// The tab to the right, wrapping around.
    pub fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    /// The tab to the left, wrapping around.
    pub fn previous(self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    pub const fn label_key(self) -> &'static str {
        match self {
            Tab::Display => "settings.tab.display",
            Tab::Cards => "settings.tab.cards",
            Tab::Sound => "settings.tab.sound",
            Tab::Popular => "settings.tab.popular",
            Tab::Gameplay => "settings.tab.gameplay",
            Tab::Rules => "settings.tab.rules",
            Tab::Seasons => "settings.tab.seasons",
            Tab::System => "settings.tab.system",
        }
    }

    /// The rows shown while this tab is active.
    pub fn fields(self) -> &'static [Field] {
        self.lines().fields()
    }

    /// The rows with their headings and the empty lines between them, as they are drawn.
    pub(super) fn lines(self) -> &'static TabLines {
        #[cfg(test)]
        if self == Tab::Seasons
            && let Some((_, lines)) = season_rows::made_up::get()
        {
            return lines;
        }
        &LINES[self.index()]
    }

    /// Whether the tab draws the card preview pane beside or under its list.
    pub const fn has_preview(self) -> bool {
        match self {
            Tab::Display | Tab::Cards | Tab::Popular => true,
            Tab::Sound | Tab::Gameplay | Tab::Rules | Tab::Seasons | Tab::System => false,
        }
    }

    /// Cells of the slider tracks of this tab. Popular has a preview beside its sliders, so there
    /// they are short.
    pub(super) const fn track_width(self) -> u16 {
        match self {
            Tab::Popular => SHORT_TRACK_WIDTH,
            Tab::Display
            | Tab::Cards
            | Tab::Sound
            | Tab::Gameplay
            | Tab::Rules
            | Tab::Seasons
            | Tab::System => TRACK_WIDTH,
        }
    }
}

/// The `Tab` presses that take the bar from the tab at `from` to the tab at `to`, wrapping at the
/// last.
#[cfg(any(test, feature = "dev"))]
pub fn tab_keys(from: usize, to: usize) -> Vec<KeyCode> {
    let steps = (to + Tab::ALL.len() - from) % Tab::ALL.len();
    vec![KeyCode::Tab; steps]
}

/// Clickable rectangles recorded when drawing the tab bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct TabBar {
    pub previous: Rect,
    pub next: Rect,
    pub tabs: [(Tab, Rect); Tab::ALL.len()],
}

impl TabBar {
    /// The tab under `cell`, if any.
    pub(super) fn tab_at(&self, cell: (u16, u16)) -> Option<Tab> {
        self.tabs
            .iter()
            .find(|(_, rect)| contains(*rect, cell))
            .map(|(tab, _)| *tab)
    }

    /// The target tab when clicking one of the arrows at `cell`, if any.
    pub(super) fn arrow_target(&self, current: Tab, cell: (u16, u16)) -> Option<Tab> {
        if contains(self.previous, cell) {
            Some(current.previous())
        } else if contains(self.next, cell) {
            Some(current.next())
        } else {
            None
        }
    }
}

/// Draws the centered tab bar (`◄  Display  │  Cards  │  Sound  │ [Popular] │ … ►`) in `area`.
pub(super) fn draw_tabs(frame: &mut Frame, area: Rect, active: Tab, ctx: &ViewCtx<'_>) -> TabBar {
    let widths = Tab::ALL.map(|tab| columns_of(&t(tab.label_key())).saturating_add(TAB_PADDING));
    let tabs_width: u16 = widths.iter().sum();
    let separators = u16::try_from(Tab::ALL.len().saturating_sub(1)).unwrap_or_default();
    let total_with = |separator: u16| ARROW_WIDTH * 2 + tabs_width + separator * separators;
    let separator_width = if total_with(SEPARATOR_WIDTH) <= area.width {
        SEPARATOR_WIDTH
    } else {
        NARROW_SEPARATOR_WIDTH
    };
    let total = total_with(separator_width);
    let mut x = area.x.saturating_add(area.width.saturating_sub(total) / 2);
    let plain = ctx.theme.base();
    let sep_style = ctx.theme.style(Token::TextMuted, Token::Background);

    let previous = Rect::new(x, area.y, ARROW_WIDTH, 1).intersection(area);
    let left_text = format!("{} ", ctx.glyphs.focus_right);
    frame.render_widget(Paragraph::new(Line::styled(left_text, plain)), previous);
    x = x.saturating_add(ARROW_WIDTH);

    let sep = format!("{:^1$}", ctx.glyphs.edge, usize::from(separator_width));
    let mut placed = [(Tab::default(), Rect::default()); Tab::ALL.len()];
    for (index, (tab, width)) in Tab::ALL.into_iter().zip(widths).enumerate() {
        if index > 0 {
            let sep_rect = Rect::new(x, area.y, separator_width, 1).intersection(area);
            frame.render_widget(
                Paragraph::new(Line::styled(sep.clone(), sep_style)),
                sep_rect,
            );
            x = x.saturating_add(separator_width);
        }
        let rect = Rect::new(x, area.y, width, 1).intersection(area);
        let name = t(tab.label_key());
        let (text, style) = if tab == active {
            (format!("[{name}]"), ctx.theme.active_tab())
        } else {
            (format!(" {name} "), plain)
        };
        frame.render_widget(Paragraph::new(Line::styled(text, style)), rect);
        placed[index] = (tab, rect);
        x = x.saturating_add(width);
    }

    let next = Rect::new(x, area.y, ARROW_WIDTH, 1).intersection(area);
    let right_text = format!(" {}", ctx.glyphs.focus_left);
    frame.render_widget(Paragraph::new(Line::styled(right_text, plain)), next);

    TabBar {
        previous,
        next,
        tabs: placed,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::screens::settings::tab_fields::canonical_fields;

    #[test]
    fn every_setting_has_one_first_place_and_popular_only_repeats_rows() {
        let canonical: Vec<Field> = canonical_fields().collect();
        let unique: HashSet<Field> = canonical.iter().copied().collect();
        assert_eq!(canonical.len(), unique.len(), "a row stands on two tabs");
        for field in Tab::Popular.fields() {
            assert!(unique.contains(field), "{field:?} stands only on Popular");
        }
    }

    #[test]
    fn popular_opens_first_and_is_the_left_one_of_the_two_middle_tabs() {
        assert_eq!(Tab::default(), Tab::Popular);
        assert_eq!(Tab::ALL.len() % 2, 0);
        assert_eq!(Tab::Popular.index() + 1, Tab::ALL.len() / 2);
    }

    #[test]
    fn the_ids_of_the_tabs_are_the_names_scripts_use() {
        assert_eq!(
            Tab::ALL.map(Tab::id),
            [
                "display", "cards", "sound", "popular", "gameplay", "rules", "seasons", "system"
            ]
        );
    }
}
