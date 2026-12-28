//! Which rows each tab has, in what order and under which headings.

use super::options::{Field, FontField, SoundField, SoundSlider};
#[cfg(test)]
use super::tabs::Tab;
use crate::audio::{AudioChannel, MusicGenre};
use crate::game_ui::option_ui::all_option_defs;
use crate::settings::Aid;

/// Rows that belong together, and the localization key of the heading above them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Section {
    pub heading: Option<&'static str>,
    pub fields: Vec<Field>,
}

fn titled(heading: &'static str, fields: &[Field]) -> Section {
    Section {
        heading: Some(heading),
        fields: fields.to_vec(),
    }
}

fn plain(fields: &[Field]) -> Section {
    Section {
        heading: None,
        fields: fields.to_vec(),
    }
}

pub(super) fn display() -> Vec<Section> {
    vec![
        titled(
            "settings.heading.appearance",
            &[
                Field::Theme,
                Field::Language,
                Field::InterfaceSize,
                Field::ReducedMotion,
            ],
        ),
        titled(
            "settings.heading.easier_to_see",
            &[Field::LowVision, Field::ColorVision],
        ),
        titled(
            "settings.heading.terminal",
            &[
                Field::FullScreen,
                Field::WindowSize,
                Field::Glyphs,
                Field::Colors,
                Field::ConsoleFont,
                Field::Font(FontField::Face),
                Field::Font(FontField::Size),
            ],
        ),
    ]
}

pub(super) fn cards() -> Vec<Section> {
    vec![
        titled(
            "settings.heading.faces",
            &[
                Field::FrontStyle,
                Field::CardFace,
                Field::FourColorDeck,
                Field::CardSize,
            ],
        ),
        titled(
            "settings.heading.backs",
            &[Field::BackStyle, Field::CardBack],
        ),
        titled(
            "settings.heading.table",
            &[Field::TableColour, Field::TableFeel],
        ),
        titled(
            "settings.heading.glow",
            &[
                Field::AuraStyle,
                Field::AuraColour,
                Field::AuraSize,
                Field::Aid(Aid::Aura),
                Field::Aid(Aid::TargetMarks),
            ],
        ),
    ]
}

pub(super) fn sound() -> Vec<Section> {
    let channel = |channel| Field::Sound(SoundField::Slider(SoundSlider::Channel(channel)));
    let genre = |genre| Field::Sound(SoundField::Genre(genre));
    vec![
        plain(&[
            Field::Sound(SoundField::MASTER),
            Field::Sound(SoundField::Style),
        ]),
        plain(&[
            Field::Sound(SoundField::MUSIC),
            Field::Sound(SoundField::MusicPlace),
            genre(MusicGenre::Jazz),
            genre(MusicGenre::Pop),
            genre(MusicGenre::Electro),
            genre(MusicGenre::Calm),
            genre(MusicGenre::Holiday),
            Field::Sound(SoundField::FadesOnWin),
        ]),
        plain(&[
            channel(AudioChannel::Effects),
            channel(AudioChannel::WinMusic),
            Field::Sound(SoundField::Slider(SoundSlider::MenuEffects)),
        ]),
        plain(&[
            Field::Sound(SoundField::Celebration),
            Field::Sound(SoundField::Player),
        ]),
    ]
}

/// Second places of the rows a player changes most often; every row has its first place on
/// another tab.
pub(super) fn popular() -> Vec<Section> {
    vec![
        plain(&[Field::Theme, Field::LowVision, Field::CardSize]),
        plain(&[
            Field::Sound(SoundField::MASTER),
            Field::Sound(SoundField::MUSIC),
        ]),
        plain(&[Field::Aid(Aid::AutoFinish), Field::WinnableOnly]),
        plain(&[Field::Language]),
    ]
}

pub(super) fn gameplay() -> Vec<Section> {
    vec![
        titled(
            "settings.heading.moving_cards",
            &[
                Field::Aid(Aid::AutoFinish),
                Field::Aid(Aid::QuickMove),
                Field::Aid(Aid::WasteKey),
            ],
        ),
        titled(
            "settings.heading.hints",
            &[
                Field::Aid(Aid::HintKnowledge),
                Field::Aid(Aid::StockMemory),
                Field::Aid(Aid::BestMove),
                Field::Aid(Aid::NoMovesDialog),
            ],
        ),
        titled(
            "settings.heading.side_panels",
            &[Field::Aid(Aid::GuidePanel), Field::Aid(Aid::MovesPanel)],
        ),
    ]
}

pub(super) fn rules() -> Vec<Section> {
    let options: Vec<Field> = all_option_defs()
        .iter()
        .map(|def| Field::GameOption(def.id))
        .collect();
    vec![
        plain(&[Field::WinnableOnly]),
        titled("settings.heading.next_game", &options),
    ]
}

pub(super) fn system() -> Vec<Section> {
    vec![
        titled(
            "settings.heading.export",
            &[Field::ExportView, Field::ExportFormat],
        ),
        titled("settings.heading.computer", &[Field::Priority]),
        titled(
            "settings.heading.start_over",
            &[Field::ResetAll, Field::ClearHistory],
        ),
    ]
}

/// Every tab whose rows stand there in their first place, in bar order: all but Popular.
#[cfg(test)]
pub(crate) const CANONICAL_TABS: [Tab; 6] = [
    Tab::Display,
    Tab::Cards,
    Tab::Sound,
    Tab::Gameplay,
    Tab::Rules,
    Tab::System,
];

/// Every setting row once, in canonical tab order.
#[cfg(test)]
pub(crate) fn canonical_fields() -> impl Iterator<Item = Field> {
    CANONICAL_TABS
        .into_iter()
        .flat_map(|tab| tab.fields().iter().copied())
}
