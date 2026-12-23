//! The rule for a setting that fell back without telling the player.

use super::rules::{buffer_row_text, is_covered, push_warning};
use super::{LayoutWarning, LintCode, LintInput};

/// `text` without its blanks: a wide character leaves a blank cell behind it, and a note may wrap.
fn squeezed(text: &str) -> String {
    text.split_whitespace().collect()
}

pub(super) fn hidden_fallback(input: &LintInput<'_>, out: &mut Vec<LayoutWarning>) {
    if is_covered(input) {
        return;
    }
    for fallback in &input.trace.fallbacks {
        let shown = squeezed(&buffer_row_text(input.buffer, fallback.place));
        if !shown.contains(&squeezed(&fallback.note)) {
            push_warning(
                out,
                LintCode::HiddenFallback,
                fallback.place,
                input.frame_id,
                format!(
                    "the {} fell back but its note `{}` is not on screen",
                    fallback.setting, fallback.note
                ),
            );
        }
    }
}
