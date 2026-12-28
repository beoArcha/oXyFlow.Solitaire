//! The cue of a changed setting: a level or a value steps, a switch toggles.

use oxysol_core::Variant;

use crate::audio::{AudioChannel, AudioOptions, SoundCue};
use crate::settings::{Aid, GameGroup, Settings};

/// The level comes first: a press on the track of a row that is off switches it on and sets a
/// level, and the player listens for the level.
pub(super) fn settings_cue(before: &Settings, after: &Settings) -> Option<SoundCue> {
    if before == after {
        return None;
    }
    if let Some(channel) = stepped_channel(&before.audio, &after.audio) {
        return Some(SoundCue::MenuStep(channel));
    }
    if switches(before) != switches(after) || lists(before) != lists(after) {
        return Some(SoundCue::MenuToggle);
    }
    if before.low_vision_offered != after.low_vision_offered
        || !before.seasons.answers().eq(after.seasons.answers())
    {
        return Some(SoundCue::MenuBack);
    }
    Some(SoundCue::MenuStep(AudioChannel::Effects))
}

fn stepped_channel(before: &AudioOptions, after: &AudioOptions) -> Option<AudioChannel> {
    if before.master != after.master {
        return Some(AudioChannel::Effects);
    }
    AudioChannel::ALL
        .into_iter()
        .find(|channel| before.channel(*channel).level != after.channel(*channel).level)
}

/// Every setting the player reads as on or off.
fn switches(settings: &Settings) -> impl PartialEq + use<> {
    let aids = settings.aids();
    let audio = settings.audio;
    (
        [
            settings.low_vision,
            settings.console_font,
            settings.four_color_deck,
            settings.reduced_motion,
            settings.undo_allowed,
            settings.winnable_only,
            audio.enabled,
            audio.fades_on_win,
        ],
        AudioChannel::ALL.map(|channel| audio.channel(channel).enabled),
        audio.genres,
        Aid::ALL.map(|aid| aid != Aid::WasteKey && aid.is_on(&aids)),
    )
}

/// The starred games, the folded groups of the game list and the seasons that are on: each entry is
/// a switch of its own.
fn lists(settings: &Settings) -> (&[Variant], &[GameGroup], Vec<&str>) {
    (
        &settings.favourites,
        &settings.folded_families,
        settings.seasons.ids_on().collect(),
    )
}
