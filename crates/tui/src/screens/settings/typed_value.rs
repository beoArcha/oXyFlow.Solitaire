use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::options::Field;

/// The editable number beside a settings slider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TypedValue {
    field: Field,
    text: String,
    invalid: bool,
}

pub(super) enum TypedOutcome {
    Stay,
    Cancel,
    Apply(u8),
}

impl TypedValue {
    pub(super) fn new(field: Field, text: String) -> Self {
        Self {
            field,
            text,
            invalid: false,
        }
    }

    pub(super) fn field(&self) -> Field {
        self.field
    }

    pub(super) fn text(&self) -> &str {
        &self.text
    }

    pub(super) fn invalid(&self) -> bool {
        self.invalid
    }

    pub(super) fn handle(&mut self, key: &KeyEvent) -> TypedOutcome {
        match key.code {
            KeyCode::Esc => TypedOutcome::Cancel,
            KeyCode::Enter => self.validate(),
            KeyCode::Backspace => {
                self.text.pop();
                self.invalid = false;
                TypedOutcome::Stay
            }
            KeyCode::Char(c) if !c.is_control() && self.text.len() < 8 => {
                self.text.push(c);
                self.invalid = false;
                TypedOutcome::Stay
            }
            _ => TypedOutcome::Stay,
        }
    }

    fn validate(&mut self) -> TypedOutcome {
        match self.text.parse::<u16>() {
            Ok(value) if value <= 100 => TypedOutcome::Apply(u8::try_from(value).unwrap_or(100)),
            _ => {
                self.invalid = true;
                TypedOutcome::Stay
            }
        }
    }
}
