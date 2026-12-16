//! Extra gesture rows for the Game menu section of Help that are not separate key-table
//! actions (family and heading folding with the navigation keys).

use super::Row;
use crate::i18n::{t, t_keys};

const FOLD_ROWS: [(&str, &str); 2] = [
    ("help.game_menu_keys.fold", "help.game_menu.fold"),
    (
        "help.game_menu_keys.fold_heading",
        "help.game_menu.fold_heading",
    ),
];

/// Rows appended to [`crate::action::HelpGroup::GameMenu`] for navigation-key folding.
pub(super) fn extra_rows() -> Vec<Row> {
    FOLD_ROWS
        .iter()
        .map(|(keys, text)| Row {
            keys: t_keys(keys),
            text: t(text).into_owned(),
        })
        .collect()
}

#[cfg(test)]
mod tests;
