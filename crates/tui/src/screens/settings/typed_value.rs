use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::sound_rows::MAX_LEVEL;
use crate::settings::SoundSlider;

/// The most characters the typed level field holds: the three digits of 100, the highest level.
pub(super) const MAX_TYPED_CHARS: usize = 3;

/// The editable number beside a settings slider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TypedValue {
    slider: SoundSlider,
    text: String,
    invalid: bool,
}

pub(super) enum TypedOutcome {
    Stay,
    Cancel,
    Apply(u8),
}

impl TypedValue {
    pub(super) fn new(slider: SoundSlider, text: String) -> Self {
        Self {
            slider,
            text,
            invalid: false,
        }
    }

    pub(super) fn slider(&self) -> SoundSlider {
        self.slider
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
            KeyCode::Char(c) if !c.is_control() && self.text.chars().count() < MAX_TYPED_CHARS => {
                self.text.push(c);
                self.invalid = false;
                TypedOutcome::Stay
            }
            _ => TypedOutcome::Stay,
        }
    }

    fn validate(&mut self) -> TypedOutcome {
        match self.text.parse::<u16>() {
            Ok(value) if value <= u16::from(MAX_LEVEL) => {
                TypedOutcome::Apply(u8::try_from(value).unwrap_or(MAX_LEVEL))
            }
            _ => {
                self.invalid = true;
                TypedOutcome::Stay
            }
        }
    }
}
