//! The stage changes of the main menu: what a game picker, a seed screen and a chosen seed do to
//! the stage, and the focus place the menu sounds read.

use oxysol_core::Variant;

use super::banner::BannerButton;
use super::seed_screen::{Outcome, SeedScreen};
use super::{GameSelect, MainMenu, MenuFocus, Stage};
use crate::action::Screen;
use crate::effect::Effect;
use crate::screens::game_select::Purpose;
use crate::settings::GameGroup;
use crate::view::ViewCtx;

/// View numbers for the menu sounds, from the items upwards; a view has a greater number than
/// the view it opens from.
const VIEW_ITEMS: usize = 0;
const VIEW_LANGUAGE: usize = 1;
pub(super) const VIEW_GAMES: usize = 2;
const VIEW_SEED: usize = 3;
/// Row numbers outside the item list, for the menu sounds: the language selector and the two
/// banner buttons.
const ROW_LANGUAGE: usize = usize::MAX;
const ROW_BANNER_YES: usize = usize::MAX - 1;
const ROW_BANNER_NOT_NOW: usize = usize::MAX - 2;

impl MainMenu {
    /// Whether the last input chose an option of the seed screen that cannot open now; reading it
    /// forgets it.
    pub(crate) fn take_refused(&mut self) -> bool {
        match &mut self.stage {
            Stage::Seed(screen) => screen.take_refused(),
            Stage::Items | Stage::Games(_) => false,
        }
    }

    /// The view open on the menu and the row focused in it, for the menu sounds. A view has a
    /// greater number than the view it opens from. `favourites` and `folded` are the ones of the
    /// settings.
    pub(crate) fn focus_place(
        &self,
        favourites: &[Variant],
        folded: &[GameGroup],
    ) -> (usize, usize) {
        if self.picker.is_open() {
            return (VIEW_LANGUAGE, self.picker.focus_index());
        }
        match &self.stage {
            Stage::Items => (VIEW_ITEMS, self.items_row()),
            Stage::Games(picker) => (VIEW_GAMES, picker.focus_row(favourites, folded)),
            Stage::Seed(screen) => (VIEW_SEED + screen.page_view(), screen.focus_row()),
        }
    }

    fn items_row(&self) -> usize {
        match self.focus {
            MenuFocus::Language => ROW_LANGUAGE,
            MenuFocus::Items => self.list.focus(),
            MenuFocus::Banner(BannerButton::Yes) => ROW_BANNER_YES,
            MenuFocus::Banner(BannerButton::NotNow) => ROW_BANNER_NOT_NOW,
        }
    }

    /// Turns what the game picker asked for into the menu's next stage: a chosen game opens its
    /// seed screen when the picker was opened for "New game from seed", and Back returns to the
    /// items. A started game leaves the stage as it is, because the player may still say No to
    /// giving up the saved game; [`MainMenu::show_items`] ends it once the game is on the board.
    pub(super) fn after_games(&mut self, purpose: Purpose, effect: Effect) -> Effect {
        if effect == Effect::Goto(Screen::MainMenu) {
            self.stage = Stage::Items;
            return Effect::None;
        }
        if let Effect::Start { variant, .. } = &effect
            && purpose == Purpose::BeforeSeed
        {
            self.stage = Stage::Seed(SeedScreen::new(*variant, self.played.of_variant(*variant)));
            return Effect::None;
        }
        effect
    }

    /// Closes the game picker or the seed screen, so that the menu opens on its items next time.
    pub(crate) fn show_items(&mut self) {
        self.stage = Stage::Items;
    }

    /// Turns the seed screen's outcome into the menu's stage and, for a start or replay, the
    /// effect.
    pub(super) fn after_seed(&mut self, outcome: Outcome, ctx: &ViewCtx<'_>) -> Effect {
        match outcome {
            Outcome::Stay => Effect::None,
            Outcome::Leave => {
                self.stage = Stage::Games(GameSelect::before_seed(self.catalog));
                Effect::None
            }
            Outcome::Start { variant, seed } => Effect::Start {
                variant,
                seed: Some(seed),
                undo_allowed: ctx.settings.undo_allowed,
            },
            Outcome::Replay {
                variant,
                seed,
                options,
                undo_allowed,
            } => Effect::Replay {
                variant,
                seed,
                options,
                undo_allowed,
            },
        }
    }
}
