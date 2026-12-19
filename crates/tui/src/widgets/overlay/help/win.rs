//! The Win screen topic of the Keys tab: keys that only apply while the win dialog is open.

use super::{Row, Section};
use crate::action::Nav;
use crate::i18n::t;
use crate::input::{KeySpec, primary_key};

/// The Win screen topic placed at the end of the Keys tab.
pub(super) fn section() -> Section {
    Section {
        title: t("help.group.win").into_owned(),
        rows: vec![
            Row {
                keys: KeySpec::ch('x').display(),
                text: t("help.win.mute_now").into_owned(),
            },
            Row {
                keys: KeySpec::ch('X').display(),
                text: t("help.win.mute_always").into_owned(),
            },
            Row {
                keys: format!(
                    "{}{}{}",
                    KeySpec::ch('+').display(),
                    super::KEY_SEPARATOR,
                    KeySpec::ch('-').display()
                ),
                text: t("help.win.volume").into_owned(),
            },
            Row {
                keys: primary_key(Nav::Back).unwrap_or_default(),
                text: t("help.win.skip").into_owned(),
            },
        ],
    }
}
