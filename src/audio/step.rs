//! Loading the embedded audio library and naming the `menu_step` sound. All level steps now play
//! on the single effects channel, so `menu_step.mid` needs no duplicate route entries.

use oxysol_audio::{Library, LibraryError};
#[cfg(any(feature = "audio", test))]
use oxysol_tui::audio::AudioChannel;

use super::assets;

const MENU_STEP: &str = "menu_step";

#[cfg(any(feature = "audio", test))]
pub(super) const fn sound_id(_channel: AudioChannel) -> &'static str {
    MENU_STEP
}

/// The embedded library at `sample_rate`.
pub(super) fn load_library(sample_rate: u32) -> Result<Library, LibraryError> {
    Library::load(assets::embedded(), sample_rate)
}
