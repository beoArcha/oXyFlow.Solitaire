//! The tabs of the settings screen and their bar.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::options::Field;
use super::tab_fields::{
    CARDS_FIELDS, GAMEPLAY_FIELDS, POPULAR_FIELDS, SCREEN_FIELDS, SOUND_FIELDS,
};
use crate::i18n::t;
use crate::mouse::contains;
use crate::screens::ViewCtx;
use crate::theme::Token;

const ARROW_WIDTH: u16 = 2;
const SEPARATOR_WIDTH: u16 = 3;
const TAB_PADDING: u16 = 2;

/// Room for every tab of [`Tab::ALL`]; a tab added to the chain of [`Tab::following`] needs one
/// more here, and the assertion below says when.
const TABS: usize = 5;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Popular,
    Cards,
    Screen,
    Sound,
    Gameplay,
}

impl Tab {
    /// Every tab, left to right, as drawn and as `Tab` moves.
    pub const ALL: [Tab; TABS] = chain().0;

    /// The stable id of the tab, in the vocabulary of the board's action names; it is also the
    /// `mode` the snapshot reports while the tab is open.
    pub const fn id(self) -> &'static str {
        match self {
            Tab::Popular => "popular",
            Tab::Cards => "cards",
            Tab::Screen => "screen",
            Tab::Sound => "sound",
            Tab::Gameplay => "gameplay",
        }
    }

    /// The tab drawn directly to the right, or `None` after the last.
    const fn following(self) -> Option<Tab> {
        match self {
            Tab::Popular => Some(Tab::Cards),
            Tab::Cards => Some(Tab::Screen),
            Tab::Screen => Some(Tab::Sound),
            Tab::Sound => Some(Tab::Gameplay),
            Tab::Gameplay => None,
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

    /// Localization key of the tab label.
    pub const fn label_key(self) -> &'static str {
        match self {
            Tab::Popular => "settings.tab.popular",
            Tab::Cards => "settings.tab.cards",
            Tab::Screen => "settings.tab.screen",
            Tab::Sound => "settings.tab.sound",
            Tab::Gameplay => "settings.tab.gameplay",
        }
    }

    /// The rows shown while this tab is active.
    pub const fn fields(self) -> &'static [Field] {
        match self {
            Tab::Popular => POPULAR_FIELDS,
            Tab::Cards => CARDS_FIELDS,
            Tab::Screen => SCREEN_FIELDS,
            Tab::Sound => SOUND_FIELDS,
            Tab::Gameplay => GAMEPLAY_FIELDS,
        }
    }

    /// Whether the tab draws the card preview pane beside or under its list.
    pub const fn has_preview(self) -> bool {
        match self {
            Tab::Popular | Tab::Cards | Tab::Screen => true,
            Tab::Sound | Tab::Gameplay => false,
        }
    }
}

/// The chain of [`Tab::following`] from the first tab on, and how many tabs it holds.
///
/// [`Tab::ALL`] is read off this chain, so that a tab cannot exist without a place in the bar: a
/// variant reaches `following` (every `match` on it is exhaustive), and the assertions below fail
/// at compile time whether the chain ends before the array is full or runs past it.
const fn chain() -> ([Tab; TABS], usize) {
    let mut all = [Tab::Popular; TABS];
    let mut count = 0;
    let mut current = Tab::Popular;
    while count < TABS {
        all[count] = current;
        count += 1;
        match current.following() {
            Some(next) => current = next,
            None => break,
        }
    }
    (all, count)
}

const _: () = {
    assert!(chain().1 == TABS, "a settings tab is missing from Tab::ALL");
    assert!(
        Tab::ALL[TABS - 1].following().is_none(),
        "Tab::ALL is shorter than the chain of `following`"
    );
};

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

fn columns_of(text: &str) -> u16 {
    u16::try_from(text.chars().count()).unwrap_or(u16::MAX)
}

/// Draws the centered tab bar (`◄  [Popular] │  Cards  │  Screen  │  Sound  │  Gameplay  ►`) in `area`.
pub(super) fn draw_tabs(frame: &mut Frame, area: Rect, active: Tab, ctx: &ViewCtx<'_>) -> TabBar {
    let widths = Tab::ALL.map(|tab| columns_of(&t(tab.label_key())).saturating_add(TAB_PADDING));
    let tabs_width: u16 = widths.iter().sum();
    let separators = u16::try_from(Tab::ALL.len().saturating_sub(1)).unwrap_or_default();
    let total = ARROW_WIDTH * 2 + tabs_width + SEPARATOR_WIDTH * separators;
    let mut x = area.x.saturating_add(area.width.saturating_sub(total) / 2);
    let plain = ctx.theme.base();
    let sep_style = ctx.theme.style(Token::TextMuted, Token::Background);

    let previous = Rect::new(x, area.y, ARROW_WIDTH, 1).intersection(area);
    let left_text = format!("{} ", ctx.glyphs.focus_right);
    frame.render_widget(Paragraph::new(Line::styled(left_text, plain)), previous);
    x = x.saturating_add(ARROW_WIDTH);

    let sep = format!(" {} ", ctx.glyphs.edge);
    let mut placed = [(Tab::Popular, Rect::default()); Tab::ALL.len()];
    for (index, (tab, width)) in Tab::ALL.into_iter().zip(widths).enumerate() {
        if index > 0 {
            let sep_rect = Rect::new(x, area.y, SEPARATOR_WIDTH, 1).intersection(area);
            frame.render_widget(
                Paragraph::new(Line::styled(sep.clone(), sep_style)),
                sep_rect,
            );
            x = x.saturating_add(SEPARATOR_WIDTH);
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
    fn next_and_previous_wrap_around_all_five_tabs() {
        assert_eq!(Tab::Popular.next(), Tab::Cards);
        assert_eq!(Tab::Cards.next(), Tab::Screen);
        assert_eq!(Tab::Screen.next(), Tab::Sound);
        assert_eq!(Tab::Sound.next(), Tab::Gameplay);
        assert_eq!(Tab::Gameplay.next(), Tab::Popular);
        assert_eq!(Tab::Popular.previous(), Tab::Gameplay);
        assert_eq!(Tab::Cards.previous(), Tab::Popular);
        assert_eq!(Tab::Screen.previous(), Tab::Cards);
        assert_eq!(Tab::Sound.previous(), Tab::Screen);
        assert_eq!(Tab::Gameplay.previous(), Tab::Sound);
    }

    #[test]
    fn every_setting_belongs_to_exactly_one_canonical_tab_and_popular_aliases_them() {
        let mut canonical = Vec::new();
        canonical.extend_from_slice(Tab::Cards.fields());
        canonical.extend_from_slice(Tab::Screen.fields());
        canonical.extend_from_slice(Tab::Sound.fields());
        canonical.extend_from_slice(Tab::Gameplay.fields());
        let unique: HashSet<Field> = canonical.iter().copied().collect();
        assert_eq!(canonical.len(), unique.len(), "duplicate canonical fields");
        assert_eq!(unique.len(), canonical_fields().count());
        for field in canonical_fields() {
            assert!(
                unique.contains(&field),
                "{field:?} missing from canonical tabs"
            );
        }
        let popular: HashSet<Field> = Tab::Popular.fields().iter().copied().collect();
        assert_eq!(popular.len(), Tab::Popular.fields().len());
        assert_eq!(popular.len(), 8);
        for field in Tab::Popular.fields() {
            assert!(
                unique.contains(field),
                "popular alias {field:?} not canonical"
            );
        }
    }

    #[test]
    fn only_the_three_look_tabs_draw_a_preview() {
        assert!(Tab::Popular.has_preview());
        assert!(Tab::Cards.has_preview());
        assert!(Tab::Screen.has_preview());
        assert!(!Tab::Sound.has_preview());
        assert!(!Tab::Gameplay.has_preview());
    }

    #[test]
    fn every_tab_has_a_unique_slug_and_the_index_is_its_place_in_the_bar() {
        let mut ids = Vec::new();
        for (place, tab) in Tab::ALL.into_iter().enumerate() {
            assert_eq!(tab.index(), place, "{tab:?}");
            assert!(
                tab.id().chars().all(|c| c.is_ascii_lowercase() || c == '_'),
                "{tab:?}"
            );
            ids.push(tab.id());
        }
        assert_eq!(ids, ["popular", "cards", "screen", "sound", "gameplay"]);
    }
}
