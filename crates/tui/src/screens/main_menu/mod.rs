//! The main menu: Resume (when a save exists), the new-game entries, Statistics, Achievements,
//! Settings, How to play, Help and Quit, and the language selector in the top-left corner. Tab goes
//! from the list to the offer under it, if one is shown, to the selector and back. "New game from seed" chooses the game first, then its seed on
//! the seed screen (typed, a played seed, a random replay or one of the curated levels); the menu
//! keeps that flow to itself and returns the chosen seed in `Effect::Start`. `--seed` opens the
//! games dealt from that seed directly (`Stage::Games` with `Purpose::Play`).

mod banner;
#[cfg(feature = "dev")]
mod dev_state;
mod input;
mod items;
mod offer;
mod render;
mod resume;
mod season_art;
mod seed;
mod seed_levels;
mod seed_played;
mod seed_screen;
mod stages;
#[cfg(feature = "dev")]
mod targets;

use ratatui::crossterm::event::{KeyEvent, MouseEvent};

use self::banner::{Banner, BannerButton};
#[cfg(feature = "dev")]
use self::dev_state::DevMainMenu;
#[cfg(feature = "dev")]
use self::items::entries;
use self::seed_played::Played;
use self::seed_screen::SeedScreen;
use super::game_select::GameSelect;
#[cfg(feature = "dev")]
use super::game_select::Purpose;
use super::{Effect, ViewCtx};
use crate::action::{Action, MainMenuInput, Nav, Screen};
use crate::clock::Zone;
use crate::i18n::Locale;
use crate::settings::seasons::SeasonDue;
use crate::settings::{GameGroup, Settings};
use crate::storage::{GameRecord, StorageError};
use crate::widgets::footer::{FooterMap, KeyHint};
use crate::widgets::language_picker::LanguagePicker;
use crate::widgets::menu_list::{Highlight, MenuList};
use oxysol_core::{Catalog, GameFamily, Variant};

#[cfg(feature = "dev")]
pub(crate) use self::dev_state::{MENU_ITEM_TARGET, MENU_ITEMS_MODE};
pub use self::items::MenuItem;
#[cfg(any(test, feature = "dev"))]
pub(crate) use self::items::move_keys;

/// Empty columns kept on each side of the footer row, so that the version label and the key line
/// do not touch a docked help window beside the menu.
pub(super) const FOOTER_MARGIN: u16 = 1;

/// Columns between two side-by-side buttons.
pub(super) const BUTTON_GAP: &str = "   ";

/// Localization key of the footer hint that opens the focused entry.
pub(super) const OPEN_KEY: &str = "menu.footer.open";

/// The key line of the item list. Esc asks whether to quit. The Tab hint shows only while Tab goes
/// straight to the language selector.
pub(crate) const FOOTER: [KeyHint; 4] = [
    (Action::Nav(Nav::Select), OPEN_KEY),
    (Action::Nav(Nav::FocusNext), "menu.footer.language"),
    (Action::Nav(Nav::Back), "help.action.quit"),
    (Action::Nav(Nav::Help), "help.action.help"),
];

/// The keys after the arrows in the key line while the language selector has the focus. Tab goes to
/// the item list from there, also while an offer stands under it.
pub(crate) const SELECTOR_FOOTER: [KeyHint; 4] = [
    FOOTER[0],
    (Action::Nav(Nav::FocusNext), "menu.footer.menu"),
    FOOTER[2],
    FOOTER[3],
];

/// The key line while a button of the offer under the list has the focus. Esc returns to the items,
/// not out of the program; the Tab hint shows only while Tab goes straight to the language selector.
pub(crate) const BANNER_FOOTER: [KeyHint; 4] = [
    (Action::Nav(Nav::Select), "help.action.select"),
    (Action::Nav(Nav::FocusNext), "menu.footer.language"),
    (Action::Nav(Nav::Back), "help.action.back"),
    (Action::Nav(Nav::Help), "help.action.help"),
];

/// The key line while the language list is open. Esc closes the list.
pub(crate) const LANGUAGE_FOOTER: [KeyHint; 1] = [(Action::Nav(Nav::Back), "menu.footer.close")];

/// Where the keyboard focus is on the item page: the language selector, the item list, or one of
/// the buttons of the offer under the list.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum MenuFocus {
    /// The language selector of the top-left corner.
    Language,
    #[default]
    Items,
    Banner(BannerButton),
}

/// Where the menu is: its items, the game picker, or the seed screen of the chosen game. The
/// picker says what a start means (`Purpose`): the games of "New game from seed" open their seed
/// screen first, the games of a command-line seed start at once.
#[derive(Debug, Default)]
enum Stage {
    #[default]
    Items,
    Games(GameSelect),
    Seed(SeedScreen),
}

/// State of the main menu.
#[derive(Debug)]
pub struct MainMenu {
    list: MenuList,
    stage: Stage,
    focus: MenuFocus,
    footer: FooterMap,
    picker: LanguagePicker,
    banner: Banner,
    season: Option<SeasonDue>,
    played: Played,
    other_pane_focused: bool,
    version: &'static str,
    catalog: Catalog,
}

impl MainMenu {
    /// A menu focused on its first item, or one that opens on the games dealt from `seed`, as if
    /// the seed had just been submitted. `version` is the effective version shown in the footer.
    pub fn start(seed: Option<u64>, version: &'static str, catalog: Catalog) -> Self {
        let menu = Self {
            list: MenuList::default(),
            stage: Stage::Items,
            focus: MenuFocus::Items,
            footer: FooterMap::default(),
            picker: LanguagePicker::default(),
            banner: Banner::default(),
            season: None,
            played: Played::default(),
            other_pane_focused: false,
            version,
            catalog,
        };
        match seed {
            Some(seed) => menu.for_seed(seed),
            None => menu,
        }
    }

    fn for_seed(self, seed: u64) -> Self {
        Self {
            stage: Stage::Games(GameSelect::for_seed(seed, self.catalog)),
            ..self
        }
    }

    /// Hands the menu the game history and the pick source of the random replay. The seed screens of
    /// "New game from seed" read it when they open, so the app calls this whenever the menu shows.
    pub fn set_history(
        &mut self,
        history: Result<Vec<GameRecord>, StorageError>,
        zone: Zone,
        fresh_seed: u64,
    ) {
        self.played = Played::read(history, zone, fresh_seed);
    }

    /// Records whether the focus of the application is in another pane, such as a docked help
    /// window, so that the menu mutes its selection while it keeps its marker.
    pub fn set_other_pane_focused(&mut self, focused: bool) {
        self.other_pane_focused = focused;
    }

    pub(super) fn highlight(&self) -> Highlight {
        match self.focus {
            MenuFocus::Language | MenuFocus::Banner(_) => Highlight::Off,
            MenuFocus::Items if self.other_pane_focused => Highlight::Muted,
            MenuFocus::Items => Highlight::Focused,
        }
    }

    /// Clears the selector's tooltip, hover and keyboard focus when a window opens over the menu.
    pub fn window_opened(&mut self) {
        self.picker.forget_hover();
        self.focus = MenuFocus::Items;
    }

    /// Moves focus to the top menu item (`Resume` when a game is saved).
    pub fn focus_resume(&mut self) {
        self.focus = MenuFocus::Items;
        self.list = MenuList::new();
    }

    /// The focused entry of the item list, or `None` when the menu is on another page or the list
    /// does not have the keys.
    #[cfg(test)]
    pub(crate) fn focused_index(&self) -> Option<usize> {
        (matches!(self.stage, Stage::Items) && self.focus == MenuFocus::Items)
            .then(|| self.list.focus())
    }

    /// Whether a text field (the game search or the seed field) has the focus, so that typed
    /// characters are text.
    pub fn captures_text(&self) -> bool {
        match &self.stage {
            Stage::Items => false,
            Stage::Games(picker) => picker.captures_text(),
            Stage::Seed(screen) => screen.captures_text(),
        }
    }

    /// The family of the focused row while the list of games is shown, or of the chosen game on
    /// the seed screen, for the Rules page.
    pub(crate) fn focused_family(
        &self,
        favourites: &[Variant],
        folded: &[GameGroup],
    ) -> Option<GameFamily> {
        match &self.stage {
            Stage::Games(picker) => picker.focused_family(favourites, folded),
            Stage::Seed(screen) => Some(screen.family()),
            Stage::Items => None,
        }
    }

    pub(crate) fn searching_games(&self) -> bool {
        match &self.stage {
            Stage::Games(picker) => picker.searching(),
            Stage::Items | Stage::Seed(_) => false,
        }
    }

    /// Handles a key press mapped to `action`.
    pub fn handle(
        &mut self,
        key: &KeyEvent,
        action: Option<MainMenuInput>,
        ctx: &ViewCtx<'_>,
    ) -> Effect {
        let nav = match action {
            Some(MainMenuInput::Nav(nav)) => Some(nav),
            Some(MainMenuInput::GameSelect(_)) | None => None,
        };
        match &mut self.stage {
            Stage::Items => self.handle_items(nav, ctx),
            Stage::Games(picker) => {
                let purpose = picker.purpose();
                let effect = picker.handle(key, action.map(MainMenuInput::into_game_select), ctx);
                self.after_games(purpose, effect)
            }
            Stage::Seed(screen) => {
                let outcome = if nav == Some(Nav::Back) {
                    screen.back()
                } else {
                    screen.handle(key, nav, ctx.settings.game_options)
                };
                self.after_seed(outcome, ctx)
            }
        }
    }

    /// Handles a mouse event: the wheel moves focus, a click activates an item or a button.
    pub fn handle_mouse(&mut self, event: &MouseEvent, ctx: &ViewCtx<'_>) -> Effect {
        match &mut self.stage {
            Stage::Items => self.handle_items_mouse(event, ctx),
            Stage::Games(picker) => {
                let purpose = picker.purpose();
                let effect = picker.handle_mouse(event, ctx);
                self.after_games(purpose, effect)
            }
            Stage::Seed(screen) => {
                let outcome = screen.handle_mouse(event, ctx.settings.game_options);
                self.after_seed(outcome, ctx)
            }
        }
    }

    /// The key-table scope that applies to the current main-menu stage.
    pub(crate) fn scope(&self) -> Screen {
        match &self.stage {
            Stage::Games(_) => Screen::GameSelect,
            Stage::Items | Stage::Seed(_) => Screen::MainMenu,
        }
    }

    /// The footer button under `cell`: the menu's own key line, or the one of the current game or
    /// seed screen.
    pub fn footer_action_at(&self, cell: (u16, u16)) -> Option<Action> {
        match &self.stage {
            Stage::Items => self.footer.action_at(cell),
            Stage::Games(picker) => picker.footer_action_at(cell),
            Stage::Seed(screen) => screen.footer_action_at(cell),
        }
    }

    #[cfg(feature = "dev")]
    pub(crate) fn dev_state(
        &self,
        saved: bool,
        favs: &[Variant],
        folded: &[GameGroup],
    ) -> DevMainMenu {
        match &self.stage {
            Stage::Items => DevMainMenu::items(
                (
                    self.picker.is_open(),
                    self.focus == MenuFocus::Language,
                    self.banner_focus()
                        .map(|button| button == BannerButton::Yes),
                ),
                self.list.focus(),
                entries(saved)
                    .get(self.list.focus())
                    .map(|item| item.label_key()),
                self.picker
                    .dev_tooltip_visible(self.focus == MenuFocus::Language),
            ),
            Stage::Games(picker) => {
                let mode = match picker.purpose() {
                    Purpose::BeforeSeed => "new_game_from_seed_game",
                    Purpose::Play => "seed_variants",
                };
                DevMainMenu::game(mode, picker.dev_state(favs, folded))
            }
            Stage::Seed(screen) => DevMainMenu::seed(screen.dev_state()),
        }
    }
}

/// The effect of choosing `locale` in the selector: the same settings with the new language, which
/// the application applies and saves at once.
pub(super) fn language_effect(locale: Option<Locale>, settings: &Settings) -> Effect {
    match locale.filter(|locale| *locale != settings.locale) {
        Some(locale) => Effect::Apply(Settings {
            locale,
            ..settings.clone()
        }),
        None => Effect::None,
    }
}

#[cfg(test)]
mod banner_tests;
#[cfg(test)]
mod dock_focus_tests;
#[cfg(test)]
mod focus_tests;
#[cfg(test)]
mod footer_margin_tests;
#[cfg(test)]
mod language_tests;
#[cfg(test)]
mod resume_tests;
#[cfg(test)]
mod season_offer_tests;
#[cfg(test)]
mod seed_flow_tests;
#[cfg(test)]
mod seed_history_flow_tests;
#[cfg(test)]
mod seed_levels_tests;
#[cfg(test)]
mod seed_played_tests;
#[cfg(test)]
mod seed_screen_tests;
#[cfg(test)]
mod seed_winnable_tests;
#[cfg(test)]
mod selector_fit_tests;
#[cfg(test)]
mod tests;
