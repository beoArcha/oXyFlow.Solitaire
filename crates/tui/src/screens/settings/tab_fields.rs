use super::options::Field;
use crate::audio::{AudioChannel, MusicGenre};

pub(super) const POPULAR_FIELDS: [Field; 8] = [
    Field::Language,
    Field::Theme,
    Field::LowVision,
    Field::CardSize,
    Field::FrontStyle,
    Field::Master,
    Field::Channel(AudioChannel::Music),
    Field::AutoFinish,
];

pub(super) const CARDS_FIELDS: [Field; 13] = [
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
    Field::Aura,
    Field::TargetMarks,
];

pub(super) const SCREEN_FIELDS: [Field; 14] = [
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
    Field::FontFace,
    Field::FontSize,
    Field::Priority,
];

pub(super) const SOUND_FIELDS: [Field; 13] = [
    Field::Master,
    Field::SoundStyle,
    Field::Channel(AudioChannel::Music),
    Field::MusicPlace,
    Field::Genre(MusicGenre::Jazz),
    Field::Genre(MusicGenre::Pop),
    Field::Genre(MusicGenre::Electro),
    Field::Genre(MusicGenre::Calm),
    Field::FadesOnWin,
    Field::Channel(AudioChannel::Game),
    Field::Channel(AudioChannel::Win),
    Field::Channel(AudioChannel::Menu),
    Field::Celebration,
];

pub(super) const GAMEPLAY_FIELDS: [Field; 13] = [
    Field::GuidePanel,
    Field::MovesPanel,
    Field::AutoFinish,
    Field::QuickMove,
    Field::WasteKey,
    Field::KlondikePasses,
    Field::KlondikeEmptyColumn,
    Field::SpiderDeal,
    Field::FreeCellCells,
    Field::GolfWrap,
    Field::GolfKingStops,
    Field::TriPeaksWrap,
    Field::ClearHistory,
];
