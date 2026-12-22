//! `menu_step` on the channel that is being adjusted. The tags of a sound decide which switch and
//! level it obeys, so the one file of each style is listed once more for every other effects channel,
//! with the tag of that channel.

use oxysol_audio::{Assets, Library, LibraryError};
#[cfg(any(feature = "audio", test))]
use oxysol_tui::audio::AudioChannel;

use super::{TAG_BOARD, TAG_WIN, assets};

const MENU_STEP: &str = "menu_step";
const BOARD_STEP: &str = "menu_step_board";
const WIN_STEP: &str = "menu_step_win";
const ROUTES: [(&str, &str); 2] = [(BOARD_STEP, TAG_BOARD), (WIN_STEP, TAG_WIN)];

#[cfg(any(feature = "audio", test))]
pub(super) const fn sound_id(channel: AudioChannel) -> &'static str {
    match channel {
        AudioChannel::Game => BOARD_STEP,
        AudioChannel::Win => WIN_STEP,
        AudioChannel::Music | AudioChannel::Menu => MENU_STEP,
    }
}

/// The embedded library with the step of every channel.
pub(super) fn load_library(sample_rate: u32) -> Result<Library, LibraryError> {
    let embedded = assets::embedded();
    let manifest = with_routes(embedded);
    Library::load(
        &Assets {
            manifest: &manifest,
            ..*embedded
        },
        sample_rate,
    )
}

fn with_routes(embedded: &Assets<'_>) -> String {
    let mut manifest = embedded.manifest.to_owned();
    for style in embedded.styles {
        for (id, tag) in ROUTES {
            manifest.push_str(&route(style.id, id, tag));
        }
    }
    manifest
}

fn route(style: &str, id: &str, tag: &str) -> String {
    format!(
        "\n[[sound]]\nid = \"{id}\"\nstyle = \"{style}\"\nkind = \"effect\"\ntitle = \"{id}\"\n\
         tags = [\"{tag}\"]\nfile = \"{style}/{MENU_STEP}.mid\"\n"
    )
}
