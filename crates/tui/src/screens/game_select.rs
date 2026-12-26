//! Game and variant selection. The games are grouped by family under headings, the favourites
//! first; a star marks the popular games. Enter or a click starts the focused variant; with a seed
//! (from "New game from seed") the variant is dealt from that seed. `f`, or a click on a variant's
//! marks, puts it in the favourites (kept in the settings). Enter, Space or a click on a heading,
//! and Left / Right on a heading or on a variant of it, fold and unfold the group (remembered in
//! the settings). `/` or a click on the search field opens a search that filters the list while the
//! player types and opens matching folded groups; Esc clears it first and a second Esc goes back.
//! A toggle under the list switches the undo mode of the next game (`u` or a click) and a second
//! one switches the search for winnable deals (`w` or a click). Tab moves the focus between the
//! list and the two toggles.

use ratatui::layout::Rect;

use super::{Effect, ViewCtx};
use crate::action::Action;
#[cfg(test)]
use crate::action::{GameSelectCommand, Nav};
use crate::game_ui::variant_label_key;
use crate::i18n::{t, tf};
use crate::settings::GameGroup;
#[cfg(test)]
use crate::settings::{VALUE_OFF_KEY, VALUE_ON_KEY};
use crate::solver::{slow_to_prove, solver_covers};
use crate::widgets::footer::FooterMap;
#[cfg(test)]
use crate::widgets::footer::KeyHint;
use crate::widgets::menu_list::Highlight;
use oxysol_core::{Catalog, GameFamily, GameOptions, Variant};

mod draw;
mod favourites;
mod hints;
mod input;
mod list;
mod navigation;
mod rows;
mod search;
#[cfg(feature = "dev")]
mod targets;
mod toggles;

use list::ListView;
#[cfg(feature = "dev")]
use rows::items;
use rows::{FocusItem, Heading, Row};

#[cfg(test)]
pub(crate) const FOOTER: [KeyHint; 5] = [
    (Action::Nav(Nav::Select), "menu.footer.play"),
    (Action::Nav(Nav::Back), "help.action.back"),
    (Action::Nav(Nav::Help), "help.action.help"),
    (
        Action::GameSelect(GameSelectCommand::ToggleFavourite),
        "menu.footer.favorite",
    ),
    (
        Action::GameSelect(GameSelectCommand::ToggleUndo),
        "help.action.undo",
    ),
];

const TITLE_ROWS: u16 = 1;
const GAP_ROWS: u16 = 1;
const SEARCH_ROWS: u16 = 1;
const LEGEND_ROWS: u16 = 1;
const HINT_ROWS: u16 = 1;
const TOGGLE_ROWS: u16 = 1;
const TOGGLE_HINT_ROWS: u16 = 1;
const FOOTER_ROWS: u16 = 1;

/// The rows of the screen that are not the list: title, gap, search, legend, gap, hint, gap, two
/// toggles, two toggle hints and the footer.
const CHROME_ROWS: u16 = TITLE_ROWS
    + SEARCH_ROWS
    + LEGEND_ROWS
    + HINT_ROWS
    + 2 * TOGGLE_ROWS
    + 2 * TOGGLE_HINT_ROWS
    + FOOTER_ROWS
    + 3 * GAP_ROWS;

/// Rows of the menu sounds that are not list rows: the undo and the winnable toggle have no row of
/// their own.
const UNDO_TOGGLE_ROW: usize = usize::MAX;
const WINNABLE_TOGGLE_ROW: usize = usize::MAX - 1;
const NO_FOCUSED_ROW: usize = usize::MAX - 2;

/// The stops of the screen's focus ring: the variants list and the two toggles under it. The
/// winnable toggle is a stop only while it is offered.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Focus {
    #[default]
    List,
    Undo,
    Winnable,
}

impl Focus {
    /// The stop a Tab press (`forward`) or a Shift+Tab press reaches, wrapping at both ends.
    const fn step(self, forward: bool, offers_winnable: bool) -> Self {
        match (self, forward) {
            (Focus::List, true) => Focus::Undo,
            (Focus::Undo, true) if offers_winnable => Focus::Winnable,
            (Focus::Undo, true) | (Focus::Winnable, true) => Focus::List,
            (Focus::List, false) if offers_winnable => Focus::Winnable,
            (Focus::List, false) | (Focus::Winnable, false) => Focus::Undo,
            (Focus::Undo, false) => Focus::List,
        }
    }
}

/// What Enter on a variant means: a game starts (`Play`), or the game is chosen before its seed
/// (`BeforeSeed`, the first step of "New game from seed"). The caller takes the variant from the
/// `Effect::Start` the list returns in that case.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    #[default]
    Play,
    BeforeSeed,
}

/// State of the game selection screen.
#[derive(Debug)]
pub struct GameSelect {
    list: ListView,
    seed: Option<u64>,
    purpose: Purpose,
    focus: Focus,
    search: Option<String>,
    search_area: Rect,
    toggle: toggles::SwitchHits,
    winnable: toggles::SwitchHits,
    other_pane_focused: bool,
    footer: FooterMap,
    catalog: Catalog,
}

#[cfg(feature = "dev")]
#[derive(Debug, Clone)]
pub(crate) struct DevGameSelect {
    pub searching: bool,
    pub focus_target: &'static str,
    pub focus_index: Option<usize>,
    pub variant: Option<Variant>,
    pub label: Option<String>,
}

#[cfg(test)]
pub(super) fn expected_switch_line(label_key: &str, key: &str, chosen_on: bool) -> String {
    let on_word = t(VALUE_ON_KEY).into_owned();
    let off_word = t(VALUE_OFF_KEY).into_owned();
    let (on_shown, off_shown) = if chosen_on {
        (format!("[{on_word}]"), format!(" {off_word} "))
    } else {
        (format!(" {on_word} "), format!("[{off_word}]"))
    };
    let label = tf(
        "menu.switch_label",
        &[("label", &t(label_key)), ("key", key)],
    );
    format!("{label} {on_shown}  {off_shown}").trim().to_owned()
}

/// The name of `variant` in the list. With winnable deals on, it also says when the search can
/// take long or that the game has none.
fn label_of(variant: Variant, winnable: bool, options: GameOptions) -> String {
    let key = variant_label_key(variant);
    let name = t(&key);
    if !winnable {
        name.into_owned()
    } else if !solver_covers(variant, options) {
        tf("common.select.no_search", &[("variant", &name)])
    } else if slow_to_prove(variant) {
        tf("common.select.slow_search", &[("variant", &name)])
    } else {
        name.into_owned()
    }
}

impl GameSelect {
    /// A list focused on the first variant; the variants are dealt from fresh seeds.
    pub fn new(catalog: Catalog) -> Self {
        Self::build(catalog, None, Purpose::Play)
    }

    /// A list whose variants are dealt from `seed`.
    pub fn for_seed(seed: u64, catalog: Catalog) -> Self {
        Self::build(catalog, Some(seed), Purpose::Play)
    }

    /// The list of "New game from seed": the game is chosen before its seed, and Enter names that
    /// next step.
    pub fn before_seed(catalog: Catalog) -> Self {
        Self::build(catalog, None, Purpose::BeforeSeed)
    }

    fn build(catalog: Catalog, seed: Option<u64>, purpose: Purpose) -> Self {
        Self {
            list: ListView::default(),
            seed,
            purpose,
            focus: Focus::List,
            search: None,
            search_area: Rect::default(),
            toggle: toggles::SwitchHits::default(),
            winnable: toggles::SwitchHits::default(),
            other_pane_focused: false,
            footer: FooterMap::default(),
            catalog,
        }
    }

    /// Whether the winnable-deals toggle is offered. "New game from seed" does not offer it: the
    /// game it lists is dealt from the seed chosen next, as typed, so the toggle would only
    /// mislead.
    pub fn offers_winnable(&self) -> bool {
        self.purpose == Purpose::Play
    }

    /// What Enter on a variant means: a game starts, or the game is chosen before its seed.
    pub const fn purpose(&self) -> Purpose {
        self.purpose
    }

    /// Records whether a docked pane holds the focus, so the screen keeps its markers but
    /// draws no focused row or switch.
    pub fn set_other_pane_focused(&mut self, focused: bool) {
        self.other_pane_focused = focused;
    }

    fn stop_highlight(&self, stop: Focus) -> Highlight {
        if self.focus != stop {
            Highlight::Off
        } else if self.other_pane_focused {
            Highlight::Muted
        } else {
            Highlight::Focused
        }
    }

    /// Whether typed characters are the search text: the field is open and the list has the focus.
    pub fn captures_text(&self) -> bool {
        self.search.is_some() && self.focus == Focus::List
    }

    /// Whether a search is open, so that Esc closes it before it leaves the screen.
    pub fn searching(&self) -> bool {
        self.search.is_some()
    }

    fn rows(&self, ctx: &ViewCtx<'_>) -> Vec<Row> {
        rows::build(
            self.catalog,
            &ctx.settings.favourites,
            &ctx.settings.folded_families,
            self.query(),
        )
    }

    fn start(&self, variant: Variant, ctx: &ViewCtx<'_>) -> Effect {
        Effect::Start {
            variant,
            seed: self.seed,
            undo_allowed: ctx.settings.undo_allowed,
        }
    }

    /// The footer button under `cell`, if any.
    pub fn footer_action_at(&self, cell: (u16, u16)) -> Option<Action> {
        self.footer.action_at(cell)
    }

    /// The focused row for the menu sounds: a list row by its position, or one of the two toggles,
    /// which have no row of their own. `folded` is the folded families of the settings.
    pub(crate) fn focus_row(&self, favourites: &[Variant], folded: &[GameGroup]) -> usize {
        match self.focus {
            Focus::Undo => UNDO_TOGGLE_ROW,
            Focus::Winnable => WINNABLE_TOGGLE_ROW,
            Focus::List => {
                let rows = rows::build(self.catalog, favourites, folded, self.query());
                self.list
                    .focused_row(&rows, favourites)
                    .unwrap_or(NO_FOCUSED_ROW)
            }
        }
    }

    /// The family of the focused row of the list, also while a toggle under it has the keys. `None`
    /// on the favourites heading, whose games may come from several families.
    pub(crate) fn focused_family(
        &self,
        favourites: &[Variant],
        folded: &[GameGroup],
    ) -> Option<GameFamily> {
        let rows = rows::build(self.catalog, favourites, folded, self.query());
        match self.list.focused_item(&rows, favourites)? {
            FocusItem::Variant(variant) => Some(variant.family()),
            FocusItem::Heading(Heading::Family(family)) => Some(family),
            FocusItem::Heading(Heading::Favourites) => None,
        }
    }

    #[cfg(test)]
    pub(crate) fn focused_variant(
        &self,
        favourites: &[Variant],
        folded: &[GameGroup],
    ) -> Option<Variant> {
        if self.focus != Focus::List {
            return None;
        }
        let rows = rows::build(self.catalog, favourites, folded, self.query());
        match self.list.focused_item(&rows, favourites) {
            Some(FocusItem::Variant(variant)) => Some(variant),
            Some(FocusItem::Heading(_)) | None => None,
        }
    }

    #[cfg(feature = "dev")]
    pub(crate) fn dev_state(&self, favourites: &[Variant], folded: &[GameGroup]) -> DevGameSelect {
        let (focus_target, focus_index, variant, label) = match self.focus {
            Focus::Undo => ("undo_toggle", None, None, None),
            Focus::Winnable => ("winnable_toggle", None, None, None),
            Focus::List => {
                let rows = rows::build(self.catalog, favourites, folded, self.query());
                let row_idx = self.list.focused_row(&rows, favourites);
                let focusable_idx = row_idx.map(|pos| {
                    rows[..=pos]
                        .iter()
                        .filter(|row| row.is_focusable())
                        .count()
                        .saturating_sub(1)
                });
                match self.list.focused_item(&rows, favourites) {
                    Some(FocusItem::Heading(heading)) => (
                        "heading",
                        focusable_idx,
                        None,
                        Some(t(&heading.title_key()).into_owned()),
                    ),
                    Some(FocusItem::Variant(v)) => {
                        let var_idx = items(&rows).iter().position(|item| *item == v);
                        ("variant", var_idx, Some(v), None)
                    }
                    None => ("variant", None, None, None),
                }
            }
        };
        DevGameSelect {
            searching: self.searching(),
            focus_target,
            focus_index,
            variant,
            label,
        }
    }
}

#[cfg(test)]
mod focus_tests;
#[cfg(test)]
mod fold_scroll_tests;
#[cfg(test)]
mod menu_tests;
#[cfg(test)]
mod polish_tests;
#[cfg(test)]
mod search_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod winnable_tests;
