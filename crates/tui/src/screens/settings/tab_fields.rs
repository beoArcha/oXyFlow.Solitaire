use super::options::Field;
use crate::audio::{AudioChannel, MusicGenre};
use crate::settings::CelebrationFamily;

pub(super) const POPULAR_FIELDS: [Field; 8] = [
    Field::Language,
    Field::Theme,
    Field::LowVision,
    Field::CardSize,
    Field::FrontStyle,
    Field::Master,
    Field::ChannelEnabled(AudioChannel::Music),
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

pub(super) const SCREEN_FIELDS: [Field; 13] = [
    Field::Language,
    Field::LowVision,
    Field::Theme,
    Field::ColorVision,
    Field::InterfaceSize,
    Field::Glyphs,
    Field::Colors,
    Field::FullScreen,
    Field::WindowSize,
    Field::ConsoleFont,
    Field::FontFace,
    Field::FontSize,
    Field::Priority,
];

pub(super) const SOUND_FIELDS: [Field; 19] = [
    Field::Master,
    Field::SoundStyle,
    Field::ChannelEnabled(AudioChannel::Music),
    Field::ChannelLevel(AudioChannel::Music),
    Field::MusicPlace,
    Field::Genre(MusicGenre::Jazz),
    Field::Genre(MusicGenre::Pop),
    Field::Genre(MusicGenre::Electro),
    Field::Genre(MusicGenre::Calm),
    Field::Genre(MusicGenre::Retro),
    Field::ChannelEnabled(AudioChannel::Game),
    Field::ChannelLevel(AudioChannel::Game),
    Field::ChannelEnabled(AudioChannel::Win),
    Field::ChannelLevel(AudioChannel::Win),
    Field::ChannelEnabled(AudioChannel::Menu),
    Field::ChannelLevel(AudioChannel::Menu),
    Field::Celebration(CelebrationFamily::Fireworks),
    Field::Celebration(CelebrationFamily::DrumRoll),
    Field::Celebration(CelebrationFamily::Trumpets),
];

pub(super) const GAMEPLAY_FIELDS: [Field; 10] = [
    Field::GuidePanel,
    Field::MovesPanel,
    Field::AutoFinish,
    Field::QuickMove,
    Field::KlondikePasses,
    Field::KlondikeEmptyColumn,
    Field::SpiderDeal,
    Field::GolfWrap,
    Field::GolfKingStops,
    Field::ClearHistory,
];
