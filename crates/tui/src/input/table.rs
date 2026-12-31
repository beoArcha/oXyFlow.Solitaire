//! Key types and lookup: `KeySpec`, `Binding` and the functions that map a key press to an
//! action.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::action::{Action, HelpGroup, Nav, Scope, Screen};
use crate::i18n::t;

mod bindings;
pub use bindings::KEY_TABLE;

/// The arrows in the name of a key with Shift. The words of some languages make the name so long that
/// the help window would not fit the smallest screen.
const ARROW_UP: &str = "↑";
const ARROW_DOWN: &str = "↓";

pub(crate) const ESC_KEY: &str = "help.key.esc";

/// A key together with the modifiers that must be held. Shift is ignored for character keys and
/// for Shift+Tab, which terminals report with or without the Shift flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeySpec {
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
}

impl KeySpec {
    pub const fn plain(code: KeyCode) -> Self {
        Self {
            code,
            modifiers: KeyModifiers::NONE,
        }
    }

    pub const fn ch(c: char) -> Self {
        Self::plain(KeyCode::Char(c))
    }

    pub const fn ctrl(c: char) -> Self {
        Self {
            code: KeyCode::Char(c),
            modifiers: KeyModifiers::CONTROL,
        }
    }

    /// A key that types no character, with Shift held. Some terminals keep such a key for themselves.
    pub const fn shift(code: KeyCode) -> Self {
        Self {
            code,
            modifiers: KeyModifiers::SHIFT,
        }
    }

    /// Plain-text name of the key for help and footer, for example `Enter`, `Shift+R` or
    /// `Ctrl+Z`. The names of the keys are localized through `help.key.*`.
    pub fn display(&self) -> String {
        const SHIFT_KEY: &str = "help.key.shift";
        const TAB_KEY: &str = "help.key.tab";
        let name = match self.code {
            KeyCode::Up if self.modifiers == KeyModifiers::SHIFT => ARROW_UP.to_owned(),
            KeyCode::Down if self.modifiers == KeyModifiers::SHIFT => ARROW_DOWN.to_owned(),
            KeyCode::Char(' ') => t("help.key.space").into_owned(),
            KeyCode::Char(c) if c.is_uppercase() => format!("{}+{c}", t(SHIFT_KEY)),
            KeyCode::Char(c) => c.to_string(),
            KeyCode::Enter => t("help.key.enter").into_owned(),
            KeyCode::Esc => t(ESC_KEY).into_owned(),
            KeyCode::Up => t("help.key.up").into_owned(),
            KeyCode::Down => t("help.key.down").into_owned(),
            KeyCode::Left => t("help.key.left").into_owned(),
            KeyCode::Right => t("help.key.right").into_owned(),
            KeyCode::Tab => t(TAB_KEY).into_owned(),
            KeyCode::BackTab => format!("{}+{}", t(SHIFT_KEY), t(TAB_KEY)),
            KeyCode::PageUp => t("help.key.page_up").into_owned(),
            KeyCode::PageDown => t("help.key.page_down").into_owned(),
            KeyCode::Home => t("help.key.home").into_owned(),
            KeyCode::End => t("help.key.end").into_owned(),
            KeyCode::F(n) => format!("F{n}"),
            other => format!("{other:?}"),
        };
        if self.modifiers.contains(KeyModifiers::CONTROL) {
            format!("{}+{}", t("help.key.ctrl"), name.to_uppercase())
        } else if self.modifiers.contains(KeyModifiers::SHIFT) {
            format!("{}+{name}", t(SHIFT_KEY))
        } else {
            name
        }
    }

    /// The press of this key. An upper-case letter comes with Shift.
    fn press(&self) -> KeyEvent {
        let shift = match self.code {
            KeyCode::Char(c) if c.is_uppercase() => KeyModifiers::SHIFT,
            _ => KeyModifiers::NONE,
        };
        KeyEvent::new(self.code, self.modifiers | shift)
    }

    pub(crate) fn matches(&self, key: &KeyEvent) -> bool {
        let modifiers = match key.code {
            KeyCode::Char(_) | KeyCode::BackTab => key.modifiers - KeyModifiers::SHIFT,
            _ => key.modifiers,
        };
        self.code == key.code && self.modifiers == modifiers
    }
}

/// One row of the key table: an action, its keys, where help lists it and where it applies.
#[derive(Debug, Clone, Copy)]
pub struct Binding {
    pub action: Action,
    pub keys: &'static [KeySpec],
    pub group: HelpGroup,
    pub scope: Scope,
}

/// The action bound to a key press on `screen`, if any. Key releases never map to an action.
pub fn action_for_key_in(key: &KeyEvent, screen: Screen) -> Option<Action> {
    if key.kind == KeyEventKind::Release {
        return None;
    }
    KEY_TABLE
        .iter()
        .filter(|binding| binding.scope.matches(screen))
        .find(|binding| binding.keys.iter().any(|spec| spec.matches(key)))
        .map(|binding| binding.action)
}

/// The action bound to a key press while a modal holds focus over `screen`. The overlay navigation
/// keys (`PageUp`, `PageDown`, `Home`, `End`, `Left`, `Right`) keep their meaning of lists and
/// windows, whatever the underlying screen does with them.
pub fn action_for_overlay_key(key: &KeyEvent, screen: Screen) -> Option<Action> {
    if key.kind == KeyEventKind::Release {
        return None;
    }
    KEY_TABLE
        .iter()
        .filter(|binding| {
            matches!(
                binding.action,
                Action::Nav(
                    Nav::PageUp | Nav::PageDown | Nav::Home | Nav::End | Nav::Left | Nav::Right
                )
            )
        })
        .find(|binding| binding.keys.iter().any(|spec| spec.matches(key)))
        .map(|binding| binding.action)
        .or_else(|| action_for_key_in(key, screen))
}

/// The action bound to a key press on the board, if any. Key releases never map to an action.
#[cfg(test)]
pub fn action_for_key(key: &KeyEvent) -> Option<Action> {
    action_for_key_in(key, Screen::Board)
}

/// Whether a key press types a character: a character key without Ctrl. Such a key is text for a
/// text field, so it must not reach the global shortcuts.
pub fn is_text_key(key: &KeyEvent) -> bool {
    matches!(key.code, KeyCode::Char(_)) && !key.modifiers.contains(KeyModifiers::CONTROL)
}

/// The binding of an action in the key table.
pub fn binding_for(action: impl Into<Action>) -> Option<&'static Binding> {
    let action = action.into();
    KEY_TABLE.iter().find(|binding| binding.action == action)
}

/// The primary key name of an action, for example `Enter` for [`Nav::Select`].
pub fn primary_key(action: impl Into<Action>) -> Option<String> {
    binding_for(action)
        .and_then(|binding| binding.keys.first())
        .map(KeySpec::display)
}

/// The key press that performs `action` through its primary key: what a click on its footer
/// button sends through the same path as the key.
pub fn primary_key_event(action: impl Into<Action>) -> Option<KeyEvent> {
    binding_for(action)
        .and_then(|binding| binding.keys.first())
        .map(KeySpec::press)
}

fn first_key_beside_text(action: Action) -> Option<&'static KeySpec> {
    let mut keys = binding_for(action)?.keys.iter();
    keys.find(|spec| !is_text_key(&spec.press()))
}

/// The name of the first key of `action` that is not text for an open text field.
pub fn key_beside_text(action: impl Into<Action>) -> Option<String> {
    first_key_beside_text(action.into()).map(KeySpec::display)
}

/// The press of the key that [`key_beside_text`] names.
pub fn key_event_beside_text(action: impl Into<Action>) -> Option<KeyEvent> {
    first_key_beside_text(action.into()).map(KeySpec::press)
}
