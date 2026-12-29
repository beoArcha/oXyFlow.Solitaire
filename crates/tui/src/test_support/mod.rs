//! Doubles and helpers shared by the tests of this crate: shared-state storage and audio,
//! and a harness that drives `App` on a `TestBackend` terminal.

mod audio;
mod fixtures;
mod harness;
mod layout;
mod log;
mod menu;
mod pane;
mod render;
mod scrollbar;
mod solver;

pub use crate::test_doubles::{
    ClipboardLog, ExporterLog, RecordingClipboard, RecordingExporter, SharedStorage, sound_styles,
};
pub use audio::{AudioCall, AudioLog, RecordingAudio};
pub use fixtures::{GAMES, PLAIN, TEST_VERSION, TRUE_COLOR, both_panels, music_off};
pub use harness::Harness;
pub use layout::{compute, compute_on_screen, compute_with, compute_within};
pub use log::capture_logs;
pub use pane::pane_bounds;
pub use render::{
    buffer_lines, char_at_cell, contains_wrapped, lines_without_pane, pane_cells, slice_cells,
};
pub use scrollbar::{BarFrame, bar_column, bar_column_in, bar_x_in, open_screen, wheel};
pub use solver::{StubSolver, StubState};

use crate::action::{Action, BoardCommand, Nav};
use crate::glyphs::is_wgl4;
use crate::i18n::t;
use crate::input::primary_key;
use crate::widgets::controls::keys::{keyed, labelled};

/// The label of the button that closes a window, in the current language.
pub fn close_label() -> String {
    keyed(Nav::Back, &t("menu.footer.close"))
}

/// The label of the Close button of a window that `toggle`, the key that opened it, closes too.
pub fn close_label_of(toggle: BoardCommand) -> String {
    let keys =
        [toggle.into(), Action::Nav(Nav::Back)].map(|key| primary_key(key).unwrap_or_default());
    labelled(&keys.join("/"), &t("menu.footer.close"))
}

/// Romanian comma-below letters fall outside WGL4: drawn locale text may contain them (a classic
/// console whose font lacks them shows boxes there), while glyph art may not.
pub(crate) const ROMANIAN_COMMA_BELOW: [char; 4] = ['ș', 'ț', 'Ș', 'Ț'];

/// `text` with its signs as ASCII mode draws them.
pub fn in_ascii_mode(text: &str) -> String {
    text.chars()
        .map(|ch| {
            let symbol = ch.to_string();
            crate::glyphs::plain_sign(&symbol).map_or(symbol, str::to_owned)
        })
        .collect()
}

/// Whether `ch` belongs to the CJK, kana, or full-width punctuation blocks used by the offered
/// `zh-CN` and `ja-JP` locales (excluding box-drawing, arrow, and symbol blocks so non-WGL4 glyph
/// art is still caught).
fn is_cjk_locale_char(ch: char) -> bool {
    matches!(
        ch,
        '\u{3000}'..='\u{30FF}'
            | '\u{3400}'..='\u{4DBF}'
            | '\u{4E00}'..='\u{9FFF}'
            | '\u{FF01}'..='\u{FF60}'
    )
}

/// Whether a character of drawn text is allowed on screen: ASCII, a WGL4 character, a Romanian
/// comma-below letter, or a character from the CJK/kana blocks of `zh-CN` and `ja-JP`.
pub(crate) fn is_wgl4_or_locale_script(ch: char) -> bool {
    ch.is_ascii() || is_wgl4(ch) || ROMANIAN_COMMA_BELOW.contains(&ch) || is_cjk_locale_char(ch)
}
