use oxysol_core::{DrawCount, Variant};

use super::*;
use crate::audio::{ChannelSettings, MusicGenre, MusicGenres};
use crate::caps::ColorDepth;
use crate::i18n::Locale;
use crate::settings::{AuraSize, CardSizeSetting, FullScreen, GameGroup, LOW_VISION_MIN_FONT_SIZE};
use crate::theme::ThemeId;

const UNICODE: TerminalCaps = TerminalCaps {
    color: ColorDepth::TrueColor,
    unicode: true,
    remote: false,
};
const ASCII: TerminalCaps = TerminalCaps {
    unicode: false,
    ..UNICODE
};

fn on_at(level: u8) -> ChannelSettings {
    ChannelSettings {
        enabled: true,
        level,
    }
}

fn changed_by_a_player() -> Settings {
    let mut settings = Settings {
        locale: Locale::PlPl,
        theme: ThemeId::Light,
        font_confirmed: true,
        low_vision_offered: true,
        moves_panel: true,
        undo_allowed: false,
        stock_memory: 9,
        favourites: vec![Variant::Klondike(DrawCount::Three)],
        folded_families: vec![GameGroup::Favourites],
        ..Settings::default()
    }
    .with_low_vision(true, true);
    settings.audio.enabled = false;
    settings.audio.game_music.enabled = false;
    settings.audio.menu_music.enabled = false;
    settings.game_options.golf_wrap = !settings.game_options.golf_wrap;
    settings
}

#[test]
fn a_new_player_hears_music_and_every_effect_at_the_chosen_levels() {
    let audio = Settings::default().audio;
    assert_eq!(audio.sound(), on_at(80));
    assert_eq!(audio.game_music, on_at(40));
    assert_eq!(audio.menu_music, on_at(40));
    assert_eq!(audio.win_music, on_at(100));
    assert_eq!(audio.effects, on_at(100));
    assert_eq!(audio.genres, MusicGenres::CLASSIC);
    assert!(!audio.genres.contains(MusicGenre::Holiday));
    assert!(!audio.genres.contains(MusicGenre::Carnival));
    assert!(!audio.genres.contains(MusicGenre::Valentine));
}

#[test]
fn a_new_player_starts_with_the_guide_and_without_the_moves_panel() {
    let settings = Settings::default();
    assert!(settings.guide_panel);
    assert!(!settings.moves_panel);
    assert!(settings.best_move);
    assert!(!settings.winnable_only);
    assert_eq!(settings.full_screen, FullScreen::Auto);
}

#[test]
fn switching_the_sound_off_and_on_gives_back_the_same_sound() {
    let mut settings = Settings::default();
    let before = settings.clone();
    let sound = settings.audio.sound();
    settings.audio.set_sound(ChannelSettings {
        enabled: false,
        ..sound
    });
    assert_eq!(settings.audio().audio.master, 0);
    settings.audio.set_sound(ChannelSettings {
        enabled: true,
        ..settings.audio.sound()
    });
    assert_eq!(settings, before);
}

#[test]
fn a_reset_gives_the_first_start_and_keeps_what_is_not_a_preference() {
    let base = Settings::for_caps(&UNICODE);
    let player = changed_by_a_player();
    let expected = Settings {
        locale: Locale::PlPl,
        font_confirmed: true,
        low_vision_offered: true,
        favourites: vec![Variant::Klondike(DrawCount::Three)],
        folded_families: vec![GameGroup::Favourites],
        ..base.with_low_vision(true, true)
    };
    let reset = player.reset(&UNICODE);
    assert_eq!(reset, expected);

    let after_off = reset.with_low_vision(false, true);
    assert_eq!(after_off.theme, base.theme);
    assert_eq!(after_off.card_size, base.card_size);
    assert_eq!(after_off.aura_size, base.aura_size);
    assert_eq!(after_off.console_font_size, base.console_font_size);

    let without_low_vision = Settings {
        low_vision: false,
        low_vision_saved: None,
        ..player
    };
    let expected_plain = Settings {
        locale: Locale::PlPl,
        font_confirmed: true,
        low_vision_offered: true,
        favourites: vec![Variant::Klondike(DrawCount::Three)],
        folded_families: vec![GameGroup::Favourites],
        ..base
    };
    assert_eq!(without_low_vision.reset(&UNICODE), expected_plain);
}

#[test]
fn a_reset_under_low_vision_drops_what_the_player_chose_over_it() {
    let base = Settings::for_caps(&UNICODE);
    for (chosen, preset) in [(28, LOW_VISION_MIN_FONT_SIZE), (0, 0)] {
        let player = Settings {
            theme: ThemeId::Dracula,
            card_size: CardSizeSetting::Small,
            aura_size: AuraSize::Thin,
            console_font_size: chosen,
            ..base.with_low_vision(true, true)
        };
        let reset = player.reset(&UNICODE);
        assert_eq!(reset.theme, ThemeId::HighContrast);
        assert_eq!(reset.card_size, CardSizeSetting::Auto);
        assert_eq!(reset.aura_size, AuraSize::Thick);
        assert_eq!(reset.console_font_size, preset);
        assert_eq!(reset.with_low_vision(false, true), base);
    }
}

#[test]
fn a_reset_fits_the_symbols_to_the_terminal() {
    let player = changed_by_a_player();
    assert_eq!(player.reset(&ASCII).glyph_mode, GlyphMode::Ascii);
    assert_eq!(player.reset(&UNICODE).glyph_mode, GlyphMode::Unicode);
}

#[test]
fn a_reset_of_the_first_start_changes_nothing() {
    for caps in [UNICODE, ASCII] {
        let first = Settings::for_caps(&caps);
        assert_eq!(first.reset(&caps), first);
    }
}
