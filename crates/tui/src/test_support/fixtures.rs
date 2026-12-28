//! What the test fixtures share: the version string, two terminal capability sets and two sets of
//! settings that do not follow the defaults.

use oxysol_core::{DrawCount, FreeCellRules, PyramidRules, SuitCount, Variant};

use crate::audio::{AudioOptions, ChannelSettings, MusicPlace};
use crate::caps::{ColorDepth, TerminalCaps};
use crate::settings::Settings;

/// The version string the test harness gives the menu.
pub const TEST_VERSION: &str = "1.2.3-test";

pub const TRUE_COLOR: TerminalCaps = TerminalCaps {
    color: ColorDepth::TrueColor,
    unicode: true,
    remote: false,
};

/// The variants the board tests draw in their frame checks: the four board shapes.
pub const GAMES: [Variant; 4] = [
    Variant::Klondike(DrawCount::Three),
    Variant::Spider(SuitCount::Two),
    Variant::FreeCell(FreeCellRules::Classic),
    Variant::Pyramid(PyramidRules::Relaxed),
];

pub const PLAIN: TerminalCaps = TerminalCaps {
    color: ColorDepth::Ansi16,
    unicode: false,
    remote: false,
};

/// Both panels beside the board, the fullest a wide screen gets.
pub fn both_panels() -> Settings {
    Settings {
        guide_panel: true,
        moves_panel: true,
        ..Settings::default()
    }
}

/// Sound on at 70 with the music off, every channel at 100 and music for the game only.
pub fn music_off() -> Settings {
    Settings {
        audio: AudioOptions {
            enabled: true,
            master: 70,
            game_music: ChannelSettings {
                enabled: false,
                ..ChannelSettings::FULL
            },
            menu_music: ChannelSettings {
                enabled: false,
                ..ChannelSettings::FULL
            },
            win_music: ChannelSettings::FULL,
            effects: ChannelSettings::FULL,
            music_place: MusicPlace::InGameOnly,
            ..AudioOptions::default()
        },
        ..Settings::default()
    }
}
