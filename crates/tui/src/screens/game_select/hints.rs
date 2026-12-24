//! The one-line hint under the game list: the difficulty word and what the game asks for.

use oxysol_core::Variant;

use crate::game_ui::variant_ui::variant_ui;
use crate::i18n::{t, tf};

pub(super) fn hint_text(variant: Variant) -> String {
    let ui = variant_ui(variant);
    let level = t(ui.difficulty_key).into_owned();
    let description = t(ui.hint_key).into_owned();
    tf(
        "menu.variant_hint",
        &[
            ("level", level.as_str()),
            ("description", description.as_str()),
        ],
    )
}
