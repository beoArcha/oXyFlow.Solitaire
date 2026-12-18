//! One animation for every place where the solver works: a moving sign beside a localized word,
//! advancing with the 200 ms interface tick, or a still sign with reduced motion.

use std::time::{Duration, Instant};

use crate::i18n::{t, tf};

/// How long one animation frame shows: the tick of the interface loop.
pub const INTERFACE_TICK: Duration = Duration::from_millis(200);

/// How long the solver works before its line also says how long it has worked and how to stop it.
pub const STOP_HINT_AFTER: Duration = Duration::from_secs(1);

/// The key that stops solver work where no dialog has Esc; the line names it once it is long.
pub const STOP_KEY: char = 't';

const UNICODE_FRAMES: [&str; 4] = ["▲", "►", "▼", "◄"];
const ASCII_FRAMES: [&str; 4] = ["|", "/", "-", "\\"];
const UNICODE_STILL: &str = "●";
const ASCII_STILL: &str = "*";

/// A solver work sign beside the text of a localization key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolverWorkWidget {
    frame: usize,
    reduced_motion: bool,
    label_key: &'static str,
}

impl SolverWorkWidget {
    /// The widget at `frame` (counted in [`INTERFACE_TICK`]s), still with `reduced_motion`,
    /// beside the text of `label_key`.
    pub const fn new(frame: usize, reduced_motion: bool, label_key: &'static str) -> Self {
        Self {
            frame,
            reduced_motion,
            label_key,
        }
    }

    /// The frame at `now` for work that started at `started`.
    pub fn frame_at(now: Instant, started: Instant) -> usize {
        let tick = INTERFACE_TICK.as_millis().max(1);
        let ticks = now.saturating_duration_since(started).as_millis() / tick;
        usize::try_from(ticks).unwrap_or(usize::MAX)
    }

    /// Whole seconds worked at `now` once at least [`STOP_HINT_AFTER`] has passed.
    pub fn stop_seconds(now: Instant, started: Instant) -> Option<u64> {
        let elapsed = now.saturating_duration_since(started);
        (elapsed >= STOP_HINT_AFTER).then_some(elapsed.as_secs())
    }

    /// The name of the key that stops work shown without a dialog.
    pub fn stop_key_name() -> String {
        STOP_KEY.to_string()
    }

    /// The sign for a glyph set: the moving frame, or the still sign with reduced motion.
    pub fn sign(&self, unicode: bool) -> &'static str {
        match (unicode, self.reduced_motion) {
            (true, true) => UNICODE_STILL,
            (false, true) => ASCII_STILL,
            (true, false) => UNICODE_FRAMES[self.frame % UNICODE_FRAMES.len()],
            (false, false) => ASCII_FRAMES[self.frame % ASCII_FRAMES.len()],
        }
    }

    /// The sign, a space and the localized label.
    pub fn text(&self, unicode: bool) -> String {
        format!("{} {}", self.sign(unicode), t(self.label_key))
    }

    /// The sign, a space and the localized label with its placeholders filled from `params`.
    pub fn text_with(&self, unicode: bool, params: &[(&str, &str)]) -> String {
        format!("{} {}", self.sign(unicode), tf(self.label_key, params))
    }
}

/// Appends the localized hint `key` with `seconds` and `key` params to `text` once `seconds` is known.
pub fn with_stop_hint(text: String, key: &str, seconds: Option<u64>, key_name: &str) -> String {
    let Some(seconds) = seconds else {
        return text;
    };
    let seconds = seconds.to_string();
    let hint = tf(key, &[("seconds", &seconds), ("key", key_name)]);
    format!("{text} {hint}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glyphs::is_wgl4;
    use crate::i18n::{Locale, set_locale};

    #[test]
    fn unicode_frames_and_still_sign_are_wgl4_and_ascii_ones_are_ascii() {
        for frame in UNICODE_FRAMES {
            assert_eq!(frame.chars().count(), 1);
            assert!(frame.chars().all(is_wgl4), "{frame:?}");
        }
        assert_eq!(UNICODE_STILL.chars().count(), 1);
        assert!(UNICODE_STILL.chars().all(is_wgl4));
        for frame in ASCII_FRAMES {
            assert_eq!(frame.chars().count(), 1);
            assert!(frame.is_ascii(), "{frame:?}");
        }
        assert_eq!(ASCII_STILL.chars().count(), 1);
        assert!(ASCII_STILL.is_ascii());
    }

    #[test]
    fn the_sign_moves_with_the_frame_and_stands_still_with_reduced_motion() {
        let moving: Vec<String> = (0..UNICODE_FRAMES.len())
            .map(|frame| {
                SolverWorkWidget::new(frame, false, "board.header.answer_checking")
                    .sign(true)
                    .to_owned()
            })
            .collect();
        assert_eq!(moving.len(), 4);
        assert!(moving.iter().all(|sign| sign != UNICODE_STILL));
        assert_ne!(moving[0], moving[1]);
        let still: Vec<&str> = (0..4)
            .map(|frame| {
                SolverWorkWidget::new(frame, true, "board.header.answer_checking").sign(true)
            })
            .collect();
        assert!(still.iter().all(|sign| *sign == UNICODE_STILL));
    }

    #[test]
    fn the_frame_advances_every_two_hundred_milliseconds() {
        let base = Instant::now();
        assert_eq!(SolverWorkWidget::frame_at(base, base), 0);
        assert_eq!(
            SolverWorkWidget::frame_at(base + Duration::from_millis(199), base),
            0
        );
        assert_eq!(SolverWorkWidget::frame_at(base + INTERFACE_TICK, base), 1);
        assert_eq!(
            SolverWorkWidget::frame_at(base + INTERFACE_TICK * 5, base),
            5
        );
    }

    #[test]
    fn the_word_stands_beside_the_sign_in_both_sets_and_fills_placeholders() {
        set_locale(Locale::EnUs);
        let widget = SolverWorkWidget::new(0, true, "board.header.answer_checking");
        assert_eq!(widget.text(true), "● checking...");
        assert_eq!(widget.text(false), "* checking...");
        let progress = SolverWorkWidget::new(0, true, "stats.check.running");
        let text = progress.text_with(true, &[("done", "1"), ("total", "3")]);
        assert_eq!(text, "● Checking winnable: 1 of 3");
    }

    #[test]
    fn the_stop_hint_appears_once_a_second_has_passed() {
        let base = Instant::now();
        assert_eq!(
            SolverWorkWidget::stop_seconds(base + Duration::from_millis(999), base),
            None
        );
        assert_eq!(
            SolverWorkWidget::stop_seconds(base + STOP_HINT_AFTER, base),
            Some(1)
        );
        assert_eq!(
            SolverWorkWidget::stop_seconds(base + Duration::from_millis(2500), base),
            Some(2)
        );
    }

    #[test]
    fn the_stop_hint_text_follows_the_seconds_and_key() {
        set_locale(Locale::EnUs);
        let text = "checking...".to_owned();
        assert_eq!(
            with_stop_hint(text.clone(), "board.header.work_stop", None, "t"),
            "checking..."
        );
        assert_eq!(
            with_stop_hint(text, "board.header.work_stop", Some(4), "t"),
            "checking... 4 s, t to stop"
        );
    }
}
