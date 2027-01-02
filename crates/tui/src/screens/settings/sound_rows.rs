//! Sound-tab rows and their changes, kept separate from the settings screen and shared widget.

use super::change::{cycle, cycle_str};
use super::options::NESTED_INDENT_COLUMNS;
use crate::audio::{AudioChannel, ChannelSettings, SoundSample, StyleInfo};
use crate::i18n::t;
use crate::settings::{
    CelebrationChoice, SeasonWin, Settings, SoundField, SoundSlider, Step, VALUE_OFF_KEY,
    VALUE_ON_KEY,
};
use crate::widgets::slider::TRACK_WIDTH;
use crate::widgets::sound_row;

const TIMBRE_DEFAULT: &str = "default";
const TIMBRE_RETRO: &str = "retro";
/// Highest percentage level of a sound channel.
pub(super) const MAX_LEVEL: u8 = 100;
/// Combined sound rows, one per slider slot of `SettingsScreen::sound_rows`.
pub(super) const SLIDER_ROWS: usize = 5;

impl SoundSlider {
    /// Every combined sound row, in slot order.
    #[cfg(test)]
    pub const ALL: [Self; SLIDER_ROWS] = [
        Self::Master,
        Self::Channel(AudioChannel::GameMusic),
        Self::Channel(AudioChannel::MenuMusic),
        Self::Channel(AudioChannel::WinMusic),
        Self::Channel(AudioChannel::Effects),
    ];

    /// Stable slot index of this slider in `SettingsScreen::sound_rows`.
    pub const fn slot(self) -> usize {
        match self {
            Self::Master => 0,
            Self::Channel(AudioChannel::GameMusic) => 1,
            Self::Channel(AudioChannel::MenuMusic) => 2,
            Self::Channel(AudioChannel::WinMusic) => 3,
            Self::Channel(AudioChannel::Effects) => 4,
        }
    }

    /// Localization key of the row label.
    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Master => "settings.row.master",
            Self::Channel(AudioChannel::GameMusic) => "settings.row.game_music",
            Self::Channel(AudioChannel::MenuMusic) => "settings.row.menu_music",
            Self::Channel(AudioChannel::WinMusic) => "settings.row.win_music",
            Self::Channel(AudioChannel::Effects) => "settings.row.effects",
        }
    }

    /// Localization key of the row description.
    pub const fn description_key(self) -> &'static str {
        match self {
            Self::Master => "settings.desc.master",
            Self::Channel(AudioChannel::GameMusic) => "settings.desc.game_music",
            Self::Channel(AudioChannel::MenuMusic) => "settings.desc.menu_music",
            Self::Channel(AudioChannel::WinMusic) => "settings.desc.win_music",
            Self::Channel(AudioChannel::Effects) => "settings.desc.effects",
        }
    }

    /// Current switch and level of this slider in `settings`.
    pub fn channel_settings(self, settings: &Settings) -> ChannelSettings {
        match self {
            Self::Master => settings.audio.sound(),
            Self::Channel(channel) => settings.audio.channel(channel).clamped(),
        }
    }

    /// Copy of `settings` with this slider's switch and level replaced by `value`.
    pub fn with_channel_settings(self, settings: &Settings, value: ChannelSettings) -> Settings {
        let clamped = value.clamped();
        let mut next = settings.clone();
        match self {
            Self::Master => next.audio.set_sound(clamped),
            Self::Channel(AudioChannel::GameMusic) => next.audio.game_music = clamped,
            Self::Channel(AudioChannel::MenuMusic) => next.audio.menu_music = clamped,
            Self::Channel(AudioChannel::WinMusic) => next.audio.win_music = clamped,
            Self::Channel(AudioChannel::Effects) => next.audio.effects = clamped,
        }
        next
    }

    /// Formatted value string for this slider, including the typed buffer if active.
    pub fn row_value(
        self,
        settings: &Settings,
        track_width: u16,
        unicode: bool,
        typed: Option<&str>,
    ) -> String {
        sound_row::value_text(self.channel_settings(settings), track_width, unicode, typed)
    }

    /// Current level of this slider, for tests.
    #[cfg(test)]
    pub fn level(self, settings: &Settings) -> u8 {
        self.channel_settings(settings).level
    }

    /// Copy of `settings` after stepping this slider one increment.
    pub(crate) fn changed(self, settings: &Settings, step: Step) -> Settings {
        let updated = sound_row::step_value(self.channel_settings(settings), step == Step::Next);
        self.with_channel_settings(settings, updated)
    }
}

impl SoundField {
    /// Whether this row needs audio output to be available.
    pub const fn needs_output(self) -> bool {
        match self {
            Self::Style | Self::Slider(_) | Self::Genre(_) | Self::FadesOnWin => true,
            Self::Celebration | Self::Player => false,
        }
    }

    /// Whether this row opens something instead of changing a setting.
    pub const fn is_action(self) -> bool {
        match self {
            Self::Player => true,
            Self::Style
            | Self::Slider(_)
            | Self::Genre(_)
            | Self::FadesOnWin
            | Self::Celebration => false,
        }
    }

    /// Whether this row is a combined slider row.
    pub const fn is_slider(self) -> bool {
        match self {
            Self::Slider(_) => true,
            Self::Style | Self::Genre(_) | Self::FadesOnWin | Self::Celebration | Self::Player => {
                false
            }
        }
    }

    /// Columns the row's label is indented under Music.
    pub const fn indent(self) -> usize {
        match self {
            Self::Genre(_) | Self::FadesOnWin => NESTED_INDENT_COLUMNS,
            Self::Style | Self::Slider(_) | Self::Celebration | Self::Player => 0,
        }
    }

    /// Localization key of the row label.
    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Style => "settings.row.sound_style",
            Self::Slider(slider) => slider.label_key(),
            Self::Genre(genre) => genre.label_key(),
            Self::FadesOnWin => "settings.row.fades_on_win",
            Self::Celebration => "settings.row.win_celebration",
            Self::Player => "settings.row.player",
        }
    }

    /// Localization key of the row description.
    pub const fn description_key(self) -> &'static str {
        match self {
            Self::Style => "settings.desc.sound_style",
            Self::Slider(slider) => slider.description_key(),
            Self::Genre(_) => "settings.desc.genre",
            Self::FadesOnWin => "settings.desc.fades_on_win",
            Self::Celebration => "settings.desc.celebration_general",
            Self::Player => "settings.desc.player",
        }
    }

    /// Localization key describing the currently selected win celebration choice.
    pub(super) fn celebration_description_key(settings: &Settings) -> &'static str {
        if settings.has_win_season() {
            settings.season_win.description_key()
        } else {
            CelebrationChoice::from_families(settings.celebrations).description_key()
        }
    }

    /// The value of this row as the player reads it.
    pub fn value_text(self, settings: &Settings, sound_styles: &[StyleInfo]) -> String {
        let audio = settings.audio;
        match self {
            Self::Style => timbre_name(&settings.sound_style, sound_styles),
            Self::Slider(slider) => slider.row_value(settings, TRACK_WIDTH, true, None),
            Self::Genre(genre) => switch_text(audio.genres.contains(genre)),
            Self::FadesOnWin => switch_text(audio.fades_on_win),
            Self::Celebration if settings.has_win_season() => {
                t(settings.season_win.label_key()).into_owned()
            }
            Self::Celebration => {
                t(CelebrationChoice::from_families(settings.celebrations).label_key()).into_owned()
            }
            Self::Player => t("settings.value.open").into_owned(),
        }
    }

    /// `settings` after one step on this row.
    pub(crate) fn changed(
        self,
        settings: &Settings,
        step: Step,
        sound_styles: &[StyleInfo],
    ) -> Settings {
        let mut next = settings.clone();
        match self {
            Self::Style => {
                let ids: Vec<&str> = sound_styles.iter().map(|style| style.id.as_str()).collect();
                next.sound_style = cycle_str(&ids, &settings.sound_style, step);
            }
            Self::Slider(slider) => return slider.changed(settings, step),
            Self::Genre(genre) => {
                next.audio.genres = settings.audio.genres.toggled(genre);
            }
            Self::FadesOnWin => next.audio.fades_on_win = !settings.audio.fades_on_win,
            Self::Celebration if settings.has_win_season() => {
                next.season_win = cycle(&SeasonWin::ALL, settings.season_win, step);
            }
            Self::Celebration => {
                let current = CelebrationChoice::from_families(settings.celebrations);
                next.celebrations = cycle(&CelebrationChoice::ALL, current, step).to_families();
            }
            Self::Player => {}
        }
        next
    }

    /// The sample played when listening on this row, or `None` on a row without a listen button.
    pub fn sample(self, settings: &Settings) -> Option<SoundSample> {
        match self {
            Self::Style => Some(SoundSample::Overall),
            Self::Slider(SoundSlider::Channel(AudioChannel::GameMusic)) => {
                Some(SoundSample::Music(settings.audio.genres))
            }
            Self::FadesOnWin => Some(SoundSample::FadeOnWin {
                genres: settings.audio.genres,
                families: settings.win_families(),
            }),
            Self::Genre(genre) => Some(SoundSample::Genre(genre)),
            Self::Celebration => Some(SoundSample::Win(settings.win_families())),
            Self::Slider(SoundSlider::Master | SoundSlider::Channel(_)) | Self::Player => None,
        }
    }
}

fn timbre_name(id: &str, sound_styles: &[StyleInfo]) -> String {
    match id {
        TIMBRE_DEFAULT => t("settings.timbre.default").into_owned(),
        TIMBRE_RETRO => t("settings.timbre.retro").into_owned(),
        _ => sound_styles
            .iter()
            .find(|style| style.id == id)
            .map_or_else(|| id.to_owned(), |style| style.name.clone()),
    }
}

pub(super) fn switch_text(on: bool) -> String {
    t(if on { VALUE_ON_KEY } else { VALUE_OFF_KEY }).into_owned()
}
