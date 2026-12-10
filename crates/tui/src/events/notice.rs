//! Timed notice queue shown on the board and main menu.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use crate::i18n::tf;
use crate::widgets::text::clip;

/// Default display time for a queued notice, driven by the application clock.
pub const NOTICE_DURATION: Duration = Duration::from_secs(4);
/// Maximum columns for a notice in a footer or status row.
const MAX_NOTICE_WIDTH: usize = 64;

/// Glyph pair for a notice icon in Unicode and ASCII modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Icon {
    pub unicode: &'static str,
    pub ascii: &'static str,
}

impl Icon {
    /// Creates an icon with explicit Unicode and ASCII text.
    pub const fn new(unicode: &'static str, ascii: &'static str) -> Self {
        Self { unicode, ascii }
    }

    /// Returns the glyph string for `unicode` mode.
    pub const fn for_mode(self, unicode: bool) -> &'static str {
        if unicode { self.unicode } else { self.ascii }
    }
}

/// A localized notification with an icon, key arguments and display duration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub icon: Icon,
    pub key: &'static str,
    pub args: Vec<(&'static str, String)>,
    pub duration: Duration,
}

impl Notice {
    /// Builds a notice with [`NOTICE_DURATION`] and no arguments.
    pub fn new(icon: Icon, key: &'static str) -> Self {
        Self {
            icon,
            key,
            args: Vec::new(),
            duration: NOTICE_DURATION,
        }
    }

    /// Appends one localization argument.
    pub fn with_arg(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.args.push((name, value.into()));
        self
    }

    /// Overrides the display duration.
    pub const fn with_duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// Renders the localized message text without the icon.
    pub fn text(&self) -> String {
        let params: Vec<(&str, &str)> = self
            .args
            .iter()
            .map(|(name, value)| (*name, value.as_str()))
            .collect();
        tf(self.key, &params)
    }

    /// Renders the icon (if non-empty) followed by the plain localized message text.
    pub fn formatted(&self, unicode: bool) -> String {
        let icon = self.icon.for_mode(unicode);
        let text = self.text();
        if icon.is_empty() {
            text
        } else {
            format!("{icon} {text}")
        }
    }

    /// Clips this notice to share a row of `row_width` columns with a centered key bar of
    /// `keys_width` columns. Returns the clipped text, the key bar width, and whether the key bar
    /// can stay centered without overlapping.
    pub fn fit_right(
        &self,
        row_width: u16,
        keys_width: usize,
        unicode: bool,
    ) -> (String, u16, bool) {
        let total = usize::from(row_width);
        let room = total.saturating_sub(keys_width + 2);
        let shown = clip(&self.formatted(unicode), MAX_NOTICE_WIDTH.min(room));
        let notice_width = shown.chars().count();
        let centered_end = (total.saturating_sub(keys_width)) / 2 + keys_width;
        if centered_end + 2 <= total.saturating_sub(notice_width) {
            (shown, row_width, true)
        } else {
            let kept = u16::try_from(total.saturating_sub(notice_width + 2)).unwrap_or(0);
            (shown, kept, false)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ActiveNotice {
    notice: Notice,
    expires_at: Instant,
}

/// FIFO queue that shows one notice at a time for its duration without overwriting an active one.
#[derive(Debug, Default, Clone)]
pub struct NoticeQueue {
    current: Option<ActiveNotice>,
    pending: VecDeque<Notice>,
}

impl NoticeQueue {
    /// Adds `notice` to the end of the queue, showing it immediately at `now` if idle.
    pub fn push(&mut self, notice: Notice, now: Instant) {
        self.advance(now);
        if self.current.is_none() {
            self.show(notice, now);
        } else {
            self.pending.push_back(notice);
        }
    }

    /// Expires the current notice if its time has elapsed at `now` and promotes the next one.
    pub fn advance(&mut self, now: Instant) {
        if let Some(active) = &self.current
            && now >= active.expires_at
        {
            self.current = None;
        }
        if self.current.is_none()
            && let Some(next) = self.pending.pop_front()
        {
            self.show(next, now);
        }
    }

    /// The currently visible notice, if any.
    pub fn current(&self) -> Option<&Notice> {
        self.current.as_ref().map(|active| &active.notice)
    }

    fn show(&mut self, notice: Notice, now: Instant) {
        super::log::notice_shown(&notice);
        let expires_at = now + notice.duration;
        self.current = Some(ActiveNotice { notice, expires_at });
    }
}
