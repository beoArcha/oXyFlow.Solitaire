//! The names the bridge offers for a `start` command: games, themes and languages.

use oxysol_core::Variant;
use oxysol_tui::i18n::Locale;
use oxysol_tui::theme::ThemeId;

use super::ProtocolError;

/// The `game` value that opens the main menu instead of a dealt game.
pub(super) const MENU: &str = "menu";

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
