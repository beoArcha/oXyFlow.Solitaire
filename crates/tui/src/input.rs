//! Raw terminal input and the key table — the single source for key mapping, help and footer.

use ratatui::crossterm::event::{KeyEvent, MouseEvent};

mod caps_lock;
mod table;

pub(crate) use caps_lock::without_caps_lock;

pub(crate) use table::ESC_KEY;
#[cfg(test)]
pub use table::action_for_key;
pub use table::{
    Binding, KEY_TABLE, KeySpec, action_for_key_in, action_for_overlay_key, binding_for,
    is_text_key, key_beside_text, key_event_beside_text, primary_key, primary_key_event,
};

/// One terminal event, already translated from the backend's event type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    Key(KeyEvent),
    Mouse(MouseEvent),
    Paste(String),
    Resize(u16, u16),
    Tick,
}

#[cfg(test)]
mod tests;
