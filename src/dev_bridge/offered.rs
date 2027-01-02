//! The names the bridge offers for a `start` command — the games, themes and languages — and the
//! rule options of the games. `describe` answers them and the MCP server builds its schema from the
//! same value.

use oxysol_core::{OptionValues, Variant};
use oxysol_tui::i18n::{Locale, t_in};
use oxysol_tui::theme::ThemeId;
use oxysol_tui::{CelebrationFamily, CelebrationId, celebration_info};
use serde::Serialize;

use super::ProtocolError;
use super::options::offered_options;

/// The `game` value that opens the main menu instead of a dealt game.
pub(super) const MENU: &str = "menu";

/// What a `start` offers: the values of its `game`, `theme` and `lang` arguments, the rule
/// options of the games in menu order, and the win celebrations in registry order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Offered {
    pub games: Vec<String>,
    pub themes: Vec<String>,
    pub langs: Vec<String>,
    pub options: Vec<OfferedOption>,
    pub wins: Vec<OfferedWin>,
}

/// One win celebration as `describe` lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OfferedWin {
    pub id: &'static str,
    pub family: CelebrationFamily,
    pub title: String,
    pub frames: usize,
    pub duration_ms: u64,
}

/// One rule option as `describe` lists it: its saved name, the values it takes and the games that
/// take it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OfferedOption {
    pub name: &'static str,
    #[serde(flatten)]
    pub values: OfferedValues,
    pub games: Vec<String>,
}

/// The values a rule option takes, the default first; `choice` has a closed list, `bool` is `false`
/// by default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OfferedValues {
    Bool,
    Choice { choices: &'static [&'static str] },
}

impl OfferedOption {
    /// The option `name` with the values of a rule definition and the games that take it.
    pub(super) fn new(name: &'static str, values: OptionValues, games: Vec<String>) -> Self {
        let values = match values {
            OptionValues::Bool => OfferedValues::Bool,
            OptionValues::Choices(choices) => OfferedValues::Choice { choices },
        };
        Self {
            name,
            values,
            games,
        }
    }
}

/// Every value a `start` or `win` takes, as `describe` answers it.
pub(super) fn offered() -> Result<Offered, ProtocolError> {
    Ok(Offered {
        games: game_names(),
        themes: theme_names()?,
        langs: locale_names(),
        options: offered_options(),
        wins: offered_wins(),
    })
}

/// Stable ids of all registered win celebrations, in registry order.
pub(super) fn win_ids() -> Vec<&'static str> {
    CelebrationId::ALL
        .into_iter()
        .map(CelebrationId::id)
        .collect()
}

/// Metadata for all registered win celebrations, in registry order.
pub(super) fn offered_wins() -> Vec<OfferedWin> {
    CelebrationId::ALL
        .into_iter()
        .map(|id| {
            let info = celebration_info(id);
            OfferedWin {
                id: info.id.id(),
                family: info.family,
                title: t_in(Locale::EnUs, info.caption_key).into_owned(),
                frames: info.frames,
                duration_ms: info.duration_ms,
            }
        })
        .collect()
}

/// The `game` values a `start` accepts as offered: [`MENU`] plus the slug of every variant.
pub(super) fn game_names() -> Vec<String> {
    let mut names = vec![MENU.to_owned()];
    names.extend(
        Variant::ALL
            .into_iter()
            .map(|variant| variant.spec().name.to_owned()),
    );
    names
}

/// The name of one theme, as its serde name spells it.
pub(super) fn theme_name(theme: ThemeId) -> Option<String> {
    serde_json::to_value(theme)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
}

/// The `theme` values a `start` accepts as offered, one per built-in theme.
pub(super) fn theme_names() -> Result<Vec<String>, ProtocolError> {
    ThemeId::ALL
        .into_iter()
        .map(|theme| theme_name(theme).ok_or(ProtocolError::UnnameableTheme(theme)))
        .collect()
}

/// The `lang` values a `start` accepts as offered: the id of every offered locale.
pub(super) fn locale_names() -> Vec<String> {
    Locale::offered()
        .into_iter()
        .map(|locale| locale.id().to_owned())
        .collect()
}
