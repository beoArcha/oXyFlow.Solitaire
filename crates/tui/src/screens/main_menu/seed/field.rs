//! Key, paste, mouse and editing handling of the seed typing field.

use oxysol_core::Variant;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent};

use super::{
    BACK, Button, CONTINUE, KEY_PASTE_BURST, MAX_FIELD_LENGTH, PASTE_PREFIX_TIMEOUT, STOPS,
    SeedField, Step, Stop,
};
use crate::action::Nav;
use crate::clipboard::{DealError, format_deal, is_deal_prefix, parse_deal};
use crate::clock::Instant;
use crate::mouse::{contains, left_press};
use crate::widgets::focus::{step, tab_forward};

impl SeedField {
    /// Handles a key press. Tab and Shift+Tab move the focus. With the field focused, digits and
    /// single-key deal pastes are accepted at the caret, Left/Right/Home/End move it, Backspace and
    /// Delete remove around it and Enter submits; with a button focused, Enter or Space presses it
    /// and Left and Right switch between the two buttons.
    pub fn handle_key(&mut self, key: &KeyEvent, action: Option<Nav>, now: Instant) -> Step {
        if let Some(forward) = action.and_then(tab_forward) {
            self.cancel_pending();
            self.clear_gesture();
            self.focus = step(self.focus, STOPS.len(), forward);
            return Step::Stay;
        }
        match self.stop() {
            Stop::Field => self.type_key(key, now),
            Stop::Button(button) => match action {
                Some(Nav::Select) => self.press(button),
                Some(Nav::Left | Nav::Right) => {
                    self.focus = if self.focus == CONTINUE {
                        BACK
                    } else {
                        CONTINUE
                    };
                    Step::Stay
                }
                Some(
                    Nav::Up
                    | Nav::Down
                    | Nav::FocusNext
                    | Nav::FocusPrevious
                    | Nav::Back
                    | Nav::PageUp
                    | Nav::PageDown
                    | Nav::Home
                    | Nav::End
                    | Nav::Quit
                    | Nav::ForceQuit
                    | Nav::Help
                    | Nav::Rules,
                )
                | None => Step::Stay,
            },
        }
    }

    /// Handles a bracketed paste event while the field has the focus.
    pub fn handle_paste(&mut self, text: &str) {
        if self.stop() != Stop::Field || text.is_empty() {
            return;
        }
        self.cancel_pending();
        self.clear_gesture();
        match parse_deal(text) {
            Ok(parsed) => {
                if let Some(variant) = parsed.variant {
                    self.text = format_deal(variant, parsed.seed);
                    self.caret = self.text.len();
                    self.error = None;
                } else {
                    for c in text.trim().chars() {
                        self.insert_char(c);
                    }
                }
            }
            Err(error) => {
                self.error = Some(error);
            }
        }
    }

    /// Rejects an incomplete single-key paste prefix after the timeout.
    pub fn on_tick(&mut self, now: Instant) {
        if let Some(at) = self.pending_at
            && now.saturating_duration_since(at) >= PASTE_PREFIX_TIMEOUT
        {
            self.pending.clear();
            self.pending_at = None;
            self.pending_fast = false;
            self.deal_before = None;
            if self.error.is_none() {
                self.error = Some(DealError::NotNumeric);
            }
        }
        if let Some(at) = self.deal_at
            && now.saturating_duration_since(at) >= KEY_PASTE_BURST
        {
            self.deal_at = None;
            self.deal_before = None;
        }
        if let Some(at) = self.refused_at
            && now.saturating_duration_since(at) >= KEY_PASTE_BURST
        {
            self.refused_at = None;
        }
    }

    /// The variant of a complete deal line in the field, if it has one.
    pub fn deal_variant(&self) -> Option<Variant> {
        if !self.pending.is_empty() {
            return None;
        }
        parse_deal(&self.text)
            .ok()
            .and_then(|parsed| parsed.variant)
    }

    fn cancel_pending(&mut self) {
        if self.pending_at.take().is_some() || !self.pending.is_empty() {
            self.pending.clear();
            self.pending_fast = false;
            self.deal_before = None;
            self.deal_at = None;
            self.error = Some(DealError::NotNumeric);
        }
    }

    fn clear_gesture(&mut self) {
        self.pending.clear();
        self.pending_at = None;
        self.pending_fast = false;
        self.deal_before = None;
        self.deal_at = None;
        self.refused_at = None;
    }

    fn in_refused_burst(&mut self, now: Instant) -> bool {
        let Some(at) = self.refused_at else {
            return false;
        };
        if now.saturating_duration_since(at) >= KEY_PASTE_BURST {
            self.refused_at = None;
            return false;
        }
        self.refused_at = Some(now);
        true
    }

    fn deal_burst_active(&mut self, now: Instant) -> bool {
        let Some(at) = self.deal_at else {
            return false;
        };
        if now.saturating_duration_since(at) < KEY_PASTE_BURST {
            return true;
        }
        self.deal_at = None;
        self.deal_before = None;
        false
    }

    fn refresh_deal_burst(&mut self, now: Instant) {
        if self.deal_burst_active(now) {
            self.deal_at = Some(now);
        }
    }

    fn refuse(&mut self, now: Instant) {
        self.pending.clear();
        self.pending_at = None;
        self.pending_fast = false;
        self.deal_before = None;
        self.deal_at = None;
        self.refused_at = Some(now);
        self.error = Some(DealError::NotNumeric);
    }

    fn reject_line_end(&mut self, now: Instant) {
        if self.deal_burst_active(now)
            && let Some((text, caret)) = self.deal_before.take()
        {
            self.text = text;
            self.caret = caret.min(self.text.len());
        }
        self.refuse(now);
    }

    fn type_key(&mut self, key: &KeyEvent, now: Instant) -> Step {
        if key.code == KeyCode::Enter {
            if self.in_refused_burst(now) {
                return Step::Stay;
            }
            if self.deal_burst_active(now) {
                self.reject_line_end(now);
                return Step::Stay;
            }
            if !self.pending.is_empty() {
                self.cancel_pending();
                return Step::Stay;
            }
            return self.submit();
        }
        if self.move_caret(key.code) {
            return Step::Stay;
        }
        self.edit_key(key, now);
        Step::Stay
    }

    fn move_caret(&mut self, code: KeyCode) -> bool {
        match code {
            KeyCode::Left => self.caret = self.caret.saturating_sub(1),
            KeyCode::Right => self.caret = (self.caret + 1).min(self.text.len()),
            KeyCode::Home => self.caret = 0,
            KeyCode::End => self.caret = self.text.len(),
            _ => return false,
        }
        if !self.pending.is_empty() {
            self.cancel_pending();
        }
        self.deal_at = None;
        self.deal_before = None;
        self.refused_at = None;
        true
    }

    fn edit_key(&mut self, key: &KeyEvent, now: Instant) {
        match key.code {
            KeyCode::Backspace => self.delete_before(now),
            KeyCode::Delete => self.delete_at(),
            KeyCode::Char(c) if is_typed_key(key) => self.typed_char(c, now),
            _ => {}
        }
    }

    fn typed_char(&mut self, c: char, now: Instant) {
        if self.in_refused_burst(now) {
            return;
        }
        if c == '\n' || c == '\r' {
            self.reject_line_end(now);
            return;
        }
        if !self.pending.is_empty() {
            let fast = self.pending_fast
                && self
                    .pending_at
                    .is_some_and(|at| now.saturating_duration_since(at) < KEY_PASTE_BURST);
            self.pending_fast = fast;
            self.pending_at = Some(now);
            let mut candidate = self.pending.clone();
            candidate.push(c);
            if is_deal_prefix(&candidate) || parse_deal(&candidate).is_ok() {
                self.pending = candidate;
                if let Ok(parsed) = parse_deal(&self.pending)
                    && let Some(variant) = parsed.variant
                {
                    self.text = format_deal(variant, parsed.seed);
                    self.caret = self.text.len();
                    self.pending.clear();
                    self.pending_at = None;
                    self.pending_fast = false;
                    self.error = None;
                    self.deal_at = fast.then_some(now);
                    if !fast {
                        self.deal_before = None;
                    }
                }
                return;
            }
            self.refuse(now);
            return;
        }
        if c.is_ascii_digit() {
            self.refresh_deal_burst(now);
            self.insert_char(c);
            return;
        }
        let candidate = c.to_string();
        if is_deal_prefix(&candidate) {
            self.pending = candidate;
            self.pending_at = Some(now);
            self.pending_fast = true;
            self.deal_before = Some((self.text.clone(), self.caret));
            return;
        }
        self.refuse(now);
    }

    fn insert_char(&mut self, c: char) {
        if self.text.len() < MAX_FIELD_LENGTH {
            let pos = self.caret.min(self.text.len());
            self.text.insert(pos, c);
            self.caret = pos + 1;
            self.error = None;
            self.refused_at = None;
        }
    }

    fn delete_before(&mut self, now: Instant) {
        self.refused_at = None;
        self.deal_at = None;
        self.deal_before = None;
        if !self.pending.is_empty() {
            self.pending.pop();
            self.pending_at = (!self.pending.is_empty()).then_some(now);
            return;
        }
        let pos = self.caret.min(self.text.len());
        if pos > 0 {
            self.caret = pos - 1;
            self.text.remove(self.caret);
            self.error = None;
        }
    }

    fn delete_at(&mut self) {
        self.refused_at = None;
        self.deal_at = None;
        self.deal_before = None;
        if !self.pending.is_empty() {
            self.cancel_pending();
            return;
        }
        let pos = self.caret.min(self.text.len());
        if pos < self.text.len() {
            self.text.remove(pos);
            self.error = None;
        }
    }

    /// Handles a click on the field or one of the buttons: the field takes the focus and puts the
    /// caret at the clicked place; the button takes the focus and is pressed.
    pub fn handle_mouse(&mut self, event: &MouseEvent) -> Step {
        let Some(cell) = left_press(event) else {
            return Step::Stay;
        };
        if self.field.is_some_and(|area| contains(area, cell)) {
            self.cancel_pending();
            self.clear_gesture();
            let was_focused = self.stop() == Stop::Field;
            let raw = usize::from(cell.0.saturating_sub(self.text_x));
            let index = if was_focused && raw > self.caret {
                raw - 1
            } else {
                raw
            };
            self.caret = index.min(self.text.len());
            self.focus_on(Stop::Field);
            return Step::Stay;
        }
        let Some(button) = self
            .buttons
            .iter()
            .find(|(_, area)| contains(*area, cell))
            .map(|(button, _)| *button)
        else {
            return Step::Stay;
        };
        self.cancel_pending();
        self.clear_gesture();
        self.focus_on(Stop::Button(button));
        self.press(button)
    }

    fn focus_on(&mut self, stop: Stop) {
        if let Some(index) = STOPS.iter().position(|candidate| *candidate == stop) {
            self.focus = index;
        }
    }

    fn press(&mut self, button: Button) -> Step {
        match button {
            Button::Continue => self.submit(),
            Button::Back => Step::Back,
        }
    }

    fn submit(&mut self) -> Step {
        match parse_deal(&self.text) {
            Ok(parsed) => Step::Submit {
                variant: parsed.variant,
                seed: parsed.seed,
            },
            Err(error) => {
                self.error = Some(error);
                Step::Stay
            }
        }
    }
}

fn is_typed_key(key: &KeyEvent) -> bool {
    !key.modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
}
