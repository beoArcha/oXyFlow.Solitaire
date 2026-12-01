use super::*;
use crate::audio::AudioChannel;

#[test]
fn audio_levels_are_clamped() {
    let mut settings = Settings::default();
    settings.audio.master = 250;
    settings.audio.music.level = 250;
    settings.audio.game.level = 250;
    settings.audio.win.level = 250;
    settings.audio.menu.level = 250;
    let audio = settings.audio().audio;
    assert_eq!(audio.master, 100);
    for channel in AudioChannel::ALL {
        assert_eq!(audio.channel(channel).level, 100);
    }
}

#[test]
fn old_audio_settings_keep_the_same_audible_result() {
    let parsed = toml::from_str::<Settings>("volume = 25\ncues = false\nmusic = true");
    let Ok(old) = parsed else {
        panic!("the old settings parse");
    };
    let audio = old.audio().audio;
    assert_eq!(audio.master, 25);
    assert!(audio.music.enabled);
    for channel in [AudioChannel::Game, AudioChannel::Win, AudioChannel::Menu] {
        assert!(!audio.channel(channel).enabled);
    }
    for channel in AudioChannel::ALL {
        assert_eq!(audio.channel(channel).level, 100);
    }
    let saved = toml::to_string(&old).unwrap_or_default();
    assert!(!saved.contains("[audio]"));
    let reparsed = toml::from_str::<Settings>(&saved);
    assert!(matches!(reparsed, Ok(ref next) if next.audio() == old.audio()));
}
