//! Loading the embedded audio library and naming the `menu_step` sound shared by every level
//! slider on the effects channel.

use oxysol_audio::{Library, LibraryError};
#[cfg(any(feature = "audio", test))]
use oxysol_tui::audio::AudioChannel;

use super::assets;

const MENU_STEP: &str = "menu_step";

#[cfg(any(feature = "audio", test))]
pub(super) const fn sound_id(_channel: AudioChannel) -> &'static str {
    MENU_STEP
}

pub(super) fn load_library(sample_rate: u32) -> Result<Library, LibraryError> {
    Library::load(assets::embedded(), sample_rate)
}
