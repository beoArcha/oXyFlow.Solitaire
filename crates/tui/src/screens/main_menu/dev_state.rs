//! What the main menu shows and focuses, for the snapshot of the dev bridge.

use crate::screens::game_select::DevGameSelect;

/// The `focus.target` of the main menu's item list, where its entries are chosen.
pub(crate) const MENU_ITEM_TARGET: &str = "menu_item";
/// The snapshot `mode` while the main menu shows its top-level item list.
pub(crate) const MENU_ITEMS_MODE: &str = "items";

pub(crate) struct DevMainMenu {
    pub mode: &'static str,
    pub focus_target: &'static str,
    pub focus_index: Option<usize>,
    pub label_key: Option<&'static str>,
    pub tooltip_visible: bool,
    pub notice_key: Option<&'static str>,
    pub error_key: Option<&'static str>,
    pub game_select: Option<DevGameSelect>,
}

impl DevMainMenu {
    pub(crate) fn items(
        (picker_open, selector_focus, banner_yes): (bool, bool, Option<bool>),
        index: usize,
        label_key: Option<&'static str>,
        tooltip_visible: bool,
    ) -> Self {
        let (mode, focus_target, focus_index, key) = if picker_open {
            ("language_picker", "language_selector_list", None, None)
        } else if selector_focus {
            (MENU_ITEMS_MODE, "language_selector", None, None)
        } else if let Some(yes) = banner_yes {
            let target = if yes { "banner_yes" } else { "banner_not_now" };
            (MENU_ITEMS_MODE, target, None, None)
        } else {
            (MENU_ITEMS_MODE, MENU_ITEM_TARGET, Some(index), label_key)
        };
        Self {
            mode,
            focus_target,
            focus_index,
            label_key: key,
            tooltip_visible,
            notice_key: None,
            error_key: None,
            game_select: None,
        }
    }

    pub(crate) fn game(mode: &'static str, state: DevGameSelect) -> Self {
        Self {
            mode,
            focus_target: state.focus_target,
            focus_index: state.focus_index,
            label_key: None,
            tooltip_visible: false,
            notice_key: None,
            error_key: None,
            game_select: Some(state),
        }
    }

    pub(crate) fn seed(
        (mode, focus_target, focus_index, notice_key, error_key): (
            &'static str,
            &'static str,
            Option<usize>,
            Option<&'static str>,
            Option<&'static str>,
        ),
    ) -> Self {
        Self {
            mode,
            focus_target,
            focus_index,
            label_key: None,
            tooltip_visible: false,
            notice_key,
            error_key,
            game_select: None,
        }
    }
}
