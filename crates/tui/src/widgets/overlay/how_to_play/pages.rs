//! What each game's page is made of: the localization keys of its text and the controls it lists.
//! The words live in `locales/*/rules.toml`; the keys come from the key table at draw time. The
//! pages themselves are data in `pages/data.rs`; `pages/resolve.rs` swaps a key by the rule it
//! shows.

use super::state::Rules;
use crate::action::Action;

mod controls;
mod data;
mod resolve;

pub use self::resolve::resolve_key;

/// One line of the controls section: the actions whose keys are shown and what they do.
#[derive(Debug, Clone, Copy)]
pub struct Control {
    pub actions: &'static [Action],
    pub text: &'static str,
}

/// The content of one game's page.
#[derive(Debug, Clone, Copy)]
pub struct Page {
    pub goal: &'static [&'static str],
    pub layout: &'static [&'static str],
    pub moves: &'static [&'static str],
    pub controls: &'static [Control],
    pub controls_note: &'static str,
    pub tips: &'static [&'static str],
}

/// The page of `rules`.
pub const fn page(rules: Rules) -> Page {
    match rules {
        Rules::Klondike => data::KLONDIKE,
        Rules::Spider => data::SPIDER,
        Rules::FreeCell => data::FREECELL,
        Rules::Pyramid => data::PYRAMID,
        Rules::Yukon => data::YUKON,
        Rules::Scorpion => data::SCORPION,
        Rules::Golf => data::GOLF,
        Rules::TriPeaks => data::TRIPEAKS,
    }
}
