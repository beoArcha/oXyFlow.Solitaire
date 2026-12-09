//! Sound-tab rows and their changes, kept separate from the settings screen and shared widget.

use super::change::{cycle, cycle_str};
use super::options::Step;
use crate::audio::{
    AudioChannel, ChannelSettings, MusicGenre, MusicGenres, MusicPlace, SoundSample, StyleInfo,
};
use crate::i18n::t;
use crate::settings::{CelebrationChoice, Settings};
use crate::widgets::slider::TRACK_WIDTH;
use crate::widgets::sound_row;

const TIMBRE_DEFAULT: &str = "default";
const TIMBRE_RETRO: &str = "retro";

/// A combined sound row (switch, track and typed percentage).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundSlider {
    Master,
    Channel(AudioChannel),
}

/// Any row of the Sound tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundField {
    Style,
    Slider(SoundSlider),
    Genre(MusicGenre),
    MusicPlace,
    FadesOnWin,
    Celebration,
}

impl SoundSlider {
    /// Every combined sound row, in slot order.
    #[cfg(test)]
    pub const ALL: [Self; 5] = [
        Self::Master,
        Self::Channel(AudioChannel::Music),
        Self::Channel(AudioChannel::Game),
        Self::Channel(AudioChannel::Win),
        Self::Channel(AudioChannel::Menu),
    ];

    /// Stable slot index of this slider in `SettingsScreen::sound_rows`.
    pub const fn slot(self) -> usize {
        match self {
            Self::Master => 0,
            Self::Channel(AudioChannel::Music) => 1,
            Self::Channel(AudioChannel::Game) => 2,
            Self::Channel(AudioChannel::Win) => 3,
            Self::Channel(AudioChannel::Menu) => 4,
        }
    }

    /// Localization key of the row label.
    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Master => "settings.row.master",
            Self::Channel(AudioChannel::Music) => "settings.row.music_enabled",
            Self::Channel(AudioChannel::Game) => "settings.row.game_enabled",
            Self::Channel(AudioChannel::Win) => "settings.row.win_enabled",
            Self::Channel(AudioChannel::Menu) => "settings.row.menu_enabled",
        }
    }

    /// Localization key of the row description.
    pub const fn description_key(self) -> &'static str {
        match self {
            Self::Master => "settings.desc.master",
            Self::Channel(AudioChannel::Music) => "settings.desc.music_enabled",
            Self::Channel(AudioChannel::Game | AudioChannel::Win | AudioChannel::Menu) => {
                "settings.desc.channel_enabled"
            }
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
            Self::Channel(AudioChannel::Music) => next.audio.music = clamped,
            Self::Channel(AudioChannel::Game) => next.audio.game = clamped,
            Self::Channel(AudioChannel::Win) => next.audio.win = clamped,
            Self::Channel(AudioChannel::Menu) => next.audio.menu = clamped,
        }
        next
    }

    /// Formatted value string for this slider, including the typed buffer if active.
    pub fn row_value(self, settings: &Settings, unicode: bool, typed: Option<&str>) -> String {
        sound_row::value_text(self.channel_settings(settings), TRACK_WIDTH, unicode, typed)
    }

    /// Current level of this slider, for tests.
    #[cfg(test)]
    pub fn level(self, settings: &Settings) -> u8 {
        self.channel_settings(settings).level
    }

    /// The sample played when listening on this slider row.
    pub fn sample(self, settings: &Settings) -> SoundSample {
        match self {
            Self::Master => SoundSample::Overall,
            Self::Channel(channel) => SoundSample::of_channel(channel, settings),
        }
    }

    /// Copy of `settings` after stepping this slider one increment.
    pub fn changed(self, settings: &Settings, step: Step) -> Settings {
        let updated = sound_row::step_value(self.channel_settings(settings), step == Step::Next);
        self.with_channel_settings(settings, updated)
    }
}

impl SoundField {
    pub const MASTER: Self = Self::Slider(SoundSlider::Master);
    pub const MUSIC: Self = Self::Slider(SoundSlider::Channel(AudioChannel::Music));

    /// Every Sound tab row, in canonical order.
    #[cfg(test)]
    pub const ALL: [Self; 13] = [
        Self::MASTER,
        Self::Style,
        Self::MUSIC,
        Self::MusicPlace,
        Self::Genre(MusicGenre::Jazz),
        Self::Genre(MusicGenre::Pop),
        Self::Genre(MusicGenre::Electro),
        Self::Genre(MusicGenre::Calm),
        Self::FadesOnWin,
        Self::Slider(SoundSlider::Channel(AudioChannel::Game)),
        Self::Slider(SoundSlider::Channel(AudioChannel::Win)),
        Self::Slider(SoundSlider::Channel(AudioChannel::Menu)),
        Self::Celebration,
    ];

    /// Whether this row needs audio output to be available.
    pub const fn needs_output(self) -> bool {
        match self {
            Self::Style
            | Self::Slider(
                SoundSlider::Master
                | SoundSlider::Channel(
                    AudioChannel::Music
                    | AudioChannel::Game
                    | AudioChannel::Win
                    | AudioChannel::Menu,
                ),
            )
            | Self::Genre(
                MusicGenre::Jazz | MusicGenre::Pop | MusicGenre::Electro | MusicGenre::Calm,
            )
            | Self::MusicPlace
            | Self::FadesOnWin => true,
            Self::Celebration => false,
        }
    }

    /// Whether this row is a combined slider row.
    pub const fn is_slider(self) -> bool {
        match self {
            Self::Slider(
                SoundSlider::Master
                | SoundSlider::Channel(
                    AudioChannel::Music
                    | AudioChannel::Game
                    | AudioChannel::Win
                    | AudioChannel::Menu,
                ),
            ) => true,
            Self::Style
            | Self::Genre(
                MusicGenre::Jazz | MusicGenre::Pop | MusicGenre::Electro | MusicGenre::Calm,
            )
            | Self::MusicPlace
            | Self::FadesOnWin
            | Self::Celebration => false,
        }
    }

    /// Columns the row's label is indented under Music.
    pub const fn indent(self) -> usize {
        match self {
            Self::MusicPlace
            | Self::Genre(
                MusicGenre::Jazz | MusicGenre::Pop | MusicGenre::Electro | MusicGenre::Calm,
            )
            | Self::FadesOnWin => 2,
            Self::Style
            | Self::Slider(
                SoundSlider::Master
                | SoundSlider::Channel(
                    AudioChannel::Music
                    | AudioChannel::Game
                    | AudioChannel::Win
                    | AudioChannel::Menu,
                ),
            )
            | Self::Celebration => 0,
        }
    }

    /// Localization key of the row label.
    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Style => "settings.row.sound_style",
            Self::Slider(slider) => slider.label_key(),
            Self::Genre(genre) => genre.label_key(),
            Self::MusicPlace => "settings.row.music_place",
            Self::FadesOnWin => "settings.row.fades_on_win",
            Self::Celebration => "settings.row.win_celebration",
        }
    }

    /// Localization key of the row description.
    pub const fn description_key(self) -> &'static str {
        match self {
            Self::Style => "settings.desc.sound_style",
            Self::Slider(slider) => slider.description_key(),
            Self::Genre(
                MusicGenre::Jazz | MusicGenre::Pop | MusicGenre::Electro | MusicGenre::Calm,
            ) => "settings.desc.genre",
            Self::MusicPlace => "settings.desc.music_place",
            Self::FadesOnWin => "settings.desc.fades_on_win",
            Self::Celebration => "settings.desc.celebration",
        }
    }

    /// The value of this row as the player reads it.
    pub fn value_text(self, settings: &Settings, sound_styles: &[StyleInfo]) -> String {
        let audio = settings.audio;
        match self {
            Self::Style => timbre_name(&settings.sound_style, sound_styles),
            Self::Slider(slider) => slider.row_value(settings, true, None),
            Self::Genre(genre) => switch_text(audio.genres.contains(genre)),
            Self::MusicPlace => t(match audio.music_place {
                MusicPlace::InGameOnly => "settings.value.in_game_only",
                MusicPlace::Everywhere => "settings.value.everywhere",
            })
            .into_owned(),
            Self::FadesOnWin => switch_text(audio.fades_on_win),
            Self::Celebration => {
                t(CelebrationChoice::from_families(settings.celebrations).label_key()).into_owned()
            }
        }
    }

    /// `settings` after one step on this row.
    pub fn changed(self, settings: &Settings, step: Step, sound_styles: &[StyleInfo]) -> Settings {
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
            Self::MusicPlace => {
                next.audio.music_place = cycle(
                    &[MusicPlace::InGameOnly, MusicPlace::Everywhere],
                    settings.audio.music_place,
                    step,
                );
            }
            Self::FadesOnWin => next.audio.fades_on_win = !settings.audio.fades_on_win,
            Self::Celebration => {
                let current = CelebrationChoice::from_families(settings.celebrations);
                next.celebrations = cycle(&CelebrationChoice::ALL, current, step).to_families();
            }
        }
        next
    }

    /// The sample played when listening on this row.
    pub fn sample(self, settings: &Settings) -> SoundSample {
        match self {
            Self::Style => SoundSample::Overall,
            Self::Slider(slider) => slider.sample(settings),
            Self::MusicPlace => SoundSample::of_channel(AudioChannel::Music, settings),
            Self::FadesOnWin => SoundSample::FadeOnWin {
                genres: settings.audio.genres,
                families: settings.celebrations,
            },
            Self::Genre(genre) => {
                let mut only = MusicGenres::NONE;
                only.set(genre, true);
                SoundSample::Music(only)
            }
            Self::Celebration => SoundSample::Win(settings.celebrations),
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

fn switch_text(on: bool) -> String {
    t(if on {
        "settings.value.on"
    } else {
        "settings.value.off"
    })
    .into_owned()
}
