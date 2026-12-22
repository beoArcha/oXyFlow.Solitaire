use std::sync::LazyLock;

use super::options::{Field, FontField, SoundField, SoundSlider};
#[cfg(test)]
use super::tabs::Tab;
use crate::audio::{AudioChannel, MusicGenre};
use crate::screens::option_ui::all_option_defs;
use crate::settings::Aid;

pub(super) const POPULAR_FIELDS: &[Field] = &[
    Field::Language,
    Field::Theme,
    Field::LowVision,
    Field::CardSize,
    Field::FrontStyle,
    Field::Sound(SoundField::MASTER),
    Field::Sound(SoundField::MUSIC),
    Field::Aid(Aid::AutoFinish),
];

pub(super) const CARDS_FIELDS: &[Field] = &[
    Field::FrontStyle,
    Field::CardFace,
    Field::FourColorDeck,
    Field::BackStyle,
    Field::CardBack,
    Field::CardSize,
    Field::TableColour,
    Field::TableFeel,
    Field::AuraStyle,
    Field::AuraColour,
    Field::AuraSize,
    Field::Aid(Aid::Aura),
    Field::Aid(Aid::TargetMarks),
];

pub(super) const SCREEN_FIELDS: &[Field] = &[
    Field::Language,
    Field::LowVision,
    Field::Theme,
    Field::ColorVision,
    Field::InterfaceSize,
    Field::ReducedMotion,
    Field::Glyphs,
    Field::Colors,
    Field::FullScreen,
    Field::WindowSize,
    Field::ConsoleFont,
    Field::Font(FontField::Face),
    Field::Font(FontField::Size),
    Field::Priority,
];

pub(super) const SOUND_FIELDS: &[Field] = &[
    Field::Sound(SoundField::MASTER),
    Field::Sound(SoundField::Style),
    Field::Sound(SoundField::MUSIC),
    Field::Sound(SoundField::MusicPlace),
    Field::Sound(SoundField::Genre(MusicGenre::Jazz)),
    Field::Sound(SoundField::Genre(MusicGenre::Pop)),
    Field::Sound(SoundField::Genre(MusicGenre::Electro)),
    Field::Sound(SoundField::Genre(MusicGenre::Calm)),
    Field::Sound(SoundField::Genre(MusicGenre::Holiday)),
    Field::Sound(SoundField::FadesOnWin),
    Field::Sound(SoundField::Slider(SoundSlider::Channel(AudioChannel::Game))),
    Field::Sound(SoundField::Slider(SoundSlider::Channel(AudioChannel::Win))),
    Field::Sound(SoundField::Slider(SoundSlider::Channel(AudioChannel::Menu))),
    Field::Sound(SoundField::Celebration),
    Field::Sound(SoundField::Player),
];

pub(super) static GAMEPLAY_FIELDS: LazyLock<Vec<Field>> = LazyLock::new(|| {
    let mut fields = vec![
        Field::Aid(Aid::GuidePanel),
        Field::Aid(Aid::MovesPanel),
        Field::Aid(Aid::AutoFinish),
        Field::Aid(Aid::QuickMove),
        Field::Aid(Aid::WasteKey),
        Field::Aid(Aid::NoMovesDialog),
        Field::Aid(Aid::HintKnowledge),
        Field::Aid(Aid::StockMemory),
        Field::Aid(Aid::BestMove),
        Field::WinnableOnly,
        Field::ExportView,
        Field::ExportFormat,
    ];
    fields.extend(
        all_option_defs()
            .iter()
            .map(|def| Field::GameOption(def.id)),
    );
    fields.push(Field::ClearHistory);
    fields
});

/// Every canonical tab, in the order its rows are listed.
#[cfg(test)]
pub(crate) const CANONICAL_TABS: [Tab; 4] = [Tab::Cards, Tab::Screen, Tab::Sound, Tab::Gameplay];

/// Every setting row once, in canonical tab order.
#[cfg(test)]
pub(crate) fn canonical_fields() -> impl Iterator<Item = Field> {
    CANONICAL_TABS
        .into_iter()
        .flat_map(|tab| tab.fields().iter().copied())
}
