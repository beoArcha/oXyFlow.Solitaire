//! The menu sound of every row: a row that reads On or Off toggles, every other value steps.

use ratatui::crossterm::event::KeyCode;

use super::super::options::{Field, SoundField, SoundSlider};
use super::super::tab_fields::canonical_fields;
use super::dependent_rows::open_with;
use super::{canonical_tab, focus_in_tab, value};
use crate::audio::{AudioChannel, SoundCue};
use crate::i18n::t;
use crate::screens::Effect;
use crate::settings::{Aid, Settings};

fn reads_as_switch(field: Field, settings: &Settings) -> bool {
    let text = value(field, settings);
    let on_or_off = text == t("settings.value.on") || text == t("settings.value.off");
    field == Field::Aid(Aid::Aura) || (on_or_off && field != Field::FullScreen)
}

fn expected(field: Field, before: &Settings, after: &Settings) -> SoundCue {
    if before == after {
        return SoundCue::MenuUnavailable;
    }
    match field {
        Field::Sound(SoundField::Slider(SoundSlider::Channel(channel))) => {
            SoundCue::MenuStep(channel)
        }
        _ if reads_as_switch(field, before) => SoundCue::MenuToggle,
        _ => SoundCue::MenuStep(AudioChannel::Menu),
    }
}

#[test]
fn every_row_plays_the_toggle_the_step_or_the_unavailable_cue() {
    let mut settings = Settings::default();
    settings.audio.music.enabled = true;
    for channel in [
        &mut settings.audio.music,
        &mut settings.audio.game,
        &mut settings.audio.win,
        &mut settings.audio.menu,
    ] {
        channel.level = 50;
    }
    let mut h = open_with(settings.clone());
    for field in canonical_fields().filter(|field| !field.is_action()) {
        h.app.apply(Effect::Apply(settings.clone()));
        focus_in_tab(&mut h, canonical_tab(field), field);
        let before = h.app.settings().clone();
        h.audio.borrow_mut().cues.clear();
        h.press(KeyCode::Right);
        let cue = expected(field, &before, h.app.settings());
        assert_eq!(h.audio.borrow().cues, [cue], "{field:?}");
    }
}
