//! The font face and font size rows of the Display tab. In the classic Windows console they
//! change the console font; in every other terminal the face row says that the terminal sets the
//! face and the size row shows the terminal's own zoom shortcut, because only the player can change
//! the font there.

use super::change::cycle;
use super::options::Step;
use crate::console::{CardFontState, FontFacts};
use crate::i18n::{t, tf};
use crate::settings::{CONSOLE_FONT_SIZES, ConsoleFace, Settings, TerminalKind};

/// A font row in Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FontField {
    Face,
    Size,
}

impl FontField {
    /// Every font row, in Display tab order.
    #[cfg(test)]
    pub const ALL: [Self; 2] = [Self::Face, Self::Size];

    /// Localization key of the row label.
    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Face => "settings.row.font_face",
            Self::Size => "settings.row.font_size",
        }
    }

    /// Localization key of the fallback row description.
    pub const fn description_key(self) -> &'static str {
        match self {
            Self::Face => "settings.desc.font_face",
            Self::Size => "settings.desc.font_size",
        }
    }

    /// Localization key of the row description for `facts`.
    pub const fn description_key_for(self, facts: FontFacts) -> &'static str {
        match facts.terminal {
            TerminalKind::WindowsTerminal => return "settings.desc.font_terminal_wt",
            TerminalKind::Linux | TerminalKind::MacOs => {
                return "settings.desc.font_terminal_other";
            }
            TerminalKind::ClassicConsole => {}
        }
        match self {
            Self::Size if facts.size_fitted => "settings.desc.font_size_fitted",
            Self::Size => self.description_key(),
            Self::Face => match facts.card_font {
                CardFontState::Active => "settings.desc.font_face_card",
                CardFontState::Off
                | CardFontState::NotRegistered
                | CardFontState::Refused
                | CardFontState::Unavailable => match facts.face {
                    CardFontState::NotRegistered => "settings.desc.font_face_missing",
                    CardFontState::Refused => "settings.desc.font_face_refused",
                    CardFontState::Off | CardFontState::Active | CardFontState::Unavailable => {
                        self.description_key()
                    }
                },
            },
        }
    }

    /// Columns the row's label is indented.
    pub const fn indent(self) -> usize {
        match self {
            Self::Face | Self::Size => 0,
        }
    }

    /// The value of this row as the settings alone give it.
    pub fn value_text(self, settings: &Settings) -> String {
        match self {
            Self::Face => t(face_key(settings.console_face)).into_owned(),
            Self::Size => size_text(settings.console_font_size),
        }
    }

    /// The value of this row. Where the terminal draws its own font, the face row says so and the
    /// size row names the terminal's zoom shortcut. In the classic console the choice is shown,
    /// with the face the oXySol font holds or why the choice did not take.
    pub fn value(self, settings: &Settings, facts: FontFacts) -> String {
        match (self, facts.terminal.font_keys_key()) {
            (Self::Face, Some(_)) => t("settings.value.terminal_font").into_owned(),
            (Self::Size, Some(keys)) => t(keys).into_owned(),
            (Self::Face | Self::Size, None) => self.console_value(settings, facts),
        }
    }

    fn console_value(self, settings: &Settings, facts: FontFacts) -> String {
        let option = self.value_text(settings);
        match self {
            Self::Size => option,
            Self::Face => {
                if facts.card_font == CardFontState::Active {
                    return t("settings.value.oxysol_font_in_use").into_owned();
                }
                match facts.face.note_key() {
                    Some(reason) => format!("{option} ({})", t(reason)),
                    None => option,
                }
            }
        }
    }

    /// Whether a step on the row changes nothing: the game cannot change the font of this terminal,
    /// or the oXySol font holds the face.
    pub const fn is_unavailable(self, facts: FontFacts) -> bool {
        match facts.card_font {
            CardFontState::Unavailable => true,
            CardFontState::Active => match self {
                Self::Face => true,
                Self::Size => false,
            },
            CardFontState::Off | CardFontState::NotRegistered | CardFontState::Refused => false,
        }
    }

    /// Steps this row's setting in `settings`.
    pub(crate) fn changed(self, settings: &mut Settings, step: Step) {
        match self {
            Self::Face => {
                settings.console_face = cycle(&ConsoleFace::ALL, settings.console_face, step);
            }
            Self::Size => {
                settings.console_font_size =
                    cycle(&CONSOLE_FONT_SIZES, settings.console_font_size, step);
            }
        }
    }
}

const CONSOLE_DEFAULT_KEY: &str = "settings.value.console_default";

/// Localization key of the name of a face choice.
const fn face_key(face: ConsoleFace) -> &'static str {
    match face {
        ConsoleFace::Default => CONSOLE_DEFAULT_KEY,
        ConsoleFace::Consolas => "settings.face.consolas",
        ConsoleFace::LucidaConsole => "settings.face.lucida_console",
        ConsoleFace::CascadiaMono => "settings.face.cascadia_mono",
    }
}

fn size_text(size: u8) -> String {
    if size == 0 {
        return t(CONSOLE_DEFAULT_KEY).into_owned();
    }
    tf("settings.value.pixels", &[("size", &size.to_string())])
}
