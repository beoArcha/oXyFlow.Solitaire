//! The stage changes of the main menu: what a game list, a seed screen and the Back key do to the
//! stage, and the start effect of a seed chosen on the seed screen.

use oxysol_core::Variant;

use super::banner::BannerButton;
use super::seed_screen::{Outcome, SeedScreen};
use super::{GameSelect, MainMenu, Stage};
use crate::screens::{Effect, ViewCtx};

const VIEW_ITEMS: usize = 0;
const VIEW_LANGUAGE: usize = 1;
const VIEW_GAME: usize = 2;
const VIEW_VARIANTS: usize = 3;
const VIEW_SEED: usize = 4;
const ROW_LANGUAGE: usize = usize::MAX;
const ROW_BANNER_YES: usize = usize::MAX - 1;
const ROW_BANNER_NOT_NOW: usize = usize::MAX - 2;

impl MainMenu {
    /// Whether the last input chose an option of the seed screen that cannot open now; reading it
    /// forgets it.
    pub(crate) fn take_refused(&mut self) -> bool {
        match &mut self.stage {
            Stage::Seed(screen) => screen.take_refused(),
            _ => false,
        }
    }

    /// The view open on the menu and the row focused in it, for the menu sounds. A view has a
    /// greater number than the view it opens from.
    pub(crate) fn focus_place(&self, favourites: &[Variant]) -> (usize, usize) {
        if self.picker.is_open() {
            return (VIEW_LANGUAGE, self.picker.focus_index());
        }
        match &self.stage {
            Stage::Items => (VIEW_ITEMS, self.items_row()),
            Stage::Game(game) => (VIEW_GAME, game.focus_row(favourites)),
            Stage::Variants { picker } => (VIEW_VARIANTS, picker.focus_row(favourites)),
            Stage::Seed(screen) => (VIEW_SEED + screen.page_view(), screen.focus_row()),
        }
    }

    fn items_row(&self) -> usize {
        if self.selector_focus {
            return ROW_LANGUAGE;
        }
        match self.banner_focus {
            Some(BannerButton::Yes) => ROW_BANNER_YES,
            Some(BannerButton::NotNow) => ROW_BANNER_NOT_NOW,
            None => self.list.focus(),
        }
    }

    pub(super) fn leave_variants_on_start(&mut self, effect: Effect) -> Effect {
        if matches!(effect, Effect::Start { .. }) {
            self.stage = Stage::Items;
        }
        effect
    }

    /// The game list of "New game from seed" starts nothing: a chosen game opens its seed screen.
    pub(super) fn after_game(&mut self, effect: Effect) -> Effect {
        match effect {
            Effect::Start { variant, .. } => {
                self.stage = Stage::Seed(SeedScreen::new(variant, self.played.of_variant(variant)));
                Effect::None
            }
            other => other,
        }
    }

    /// Turns the seed screen's outcome into the menu's stage and, for a seed, the start effect.
    pub(super) fn after_seed(&mut self, outcome: Outcome, ctx: &ViewCtx<'_>) -> Effect {
        match outcome {
            Outcome::Stay => Effect::None,
            Outcome::Leave => {
                self.stage = Stage::Game(GameSelect::before_seed());
                Effect::None
            }
            Outcome::Start { variant, seed } => {
                self.stage = Stage::Items;
                Effect::Start {
                    variant,
                    seed: Some(seed),
                    undo_allowed: ctx.settings.undo_allowed,
                }
            }
            Outcome::Replay {
                variant,
                seed,
                options,
                undo_allowed,
            } => {
                self.stage = Stage::Items;
                Effect::Replay {
                    variant,
                    seed,
                    options,
                    undo_allowed,
                }
            }
        }
    }

    /// Esc or Back: a seed screen goes back one page (the game list from its options), every other
    /// stage goes back to the items. The games of a command-line seed have no earlier page.
    pub(super) fn back(&mut self, ctx: &ViewCtx<'_>) -> Effect {
        match &mut self.stage {
            Stage::Seed(screen) => {
                let outcome = screen.back();
                self.after_seed(outcome, ctx)
            }
            _ => {
                self.stage = Stage::Items;
                Effect::None
            }
        }
    }
}
