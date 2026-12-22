//! The Help window's Keys tab for every screen, as the player-site generator reads it.

use crate::action::HelpGroup;
use crate::app::Screen;
use crate::i18n::t;
use crate::input::KeySpec;

use super::topics;

/// One row of the Help window's Keys tab as the player-site generator reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteKeyRow {
    pub group: Option<HelpGroup>,
    pub title: String,
    pub keys: String,
    pub text: String,
    pub specs: Vec<KeySpec>,
    pub screens: Vec<String>,
}

/// Screens in the order the help window measures them.
const SITE_SCREENS: [Screen; 6] = [
    Screen::MainMenu,
    Screen::GameSelect,
    Screen::Board,
    Screen::Settings,
    Screen::Stats,
    Screen::Achievements,
];

/// Localization key of the name of a screen where a key applies; the board is named through
/// the guide panel's game heading.
fn screen_key(screen: Screen) -> &'static str {
    match screen {
        Screen::MainMenu => "common.menu.title",
        Screen::GameSelect => "common.select.title",
        Screen::Board => "board.guide.game_title",
        Screen::Settings => "common.settings.title",
        Screen::Stats => "stats.title",
        Screen::Achievements => "achievements.title",
    }
}

fn screens_for(scope: crate::action::Scope) -> Vec<String> {
    SITE_SCREENS
        .iter()
        .filter(|screen| scope.matches(**screen))
        .map(|screen| t(screen_key(*screen)).into_owned())
        .collect()
}

/// Every row of the Help window's Keys tab for every screen, in display order, with the key
/// specs that trigger it and the localized screens where it applies. The mouse and win-screen
/// topics have no group.
pub fn site_key_rows() -> Vec<SiteKeyRow> {
    let defaults = crate::settings::Settings::default();
    topics(None, defaults.effective_waste_key(), defaults.best_move)
        .into_iter()
        .flat_map(|(group, title, rows)| {
            rows.into_iter().map(move |(row, binding)| {
                let screens = match binding {
                    Some(binding) => screens_for(binding.scope),
                    None => Vec::new(),
                };
                SiteKeyRow {
                    group,
                    title: title.clone(),
                    keys: row.keys,
                    text: row.text,
                    specs: binding
                        .map(|binding| binding.keys.to_vec())
                        .unwrap_or_default(),
                    screens,
                }
            })
        })
        .collect()
}
