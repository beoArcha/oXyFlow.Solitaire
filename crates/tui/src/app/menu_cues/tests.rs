//! The five cues that split the old select: what earns each one, by keyboard and by mouse, and which
//! one wins when several fit.

use oxysol_core::{GameOptions, StockPasses};
use ratatui::crossterm::event::{KeyCode, MouseButton, MouseEventKind};

use super::super::menu_cues_tests::{click_label, cues_of, key, mouse, playing, settings_screen};
use super::*;
use crate::audio::{AudioChannel, SoundCue};
use crate::dialog::DialogRequest;
use crate::effect::CheckTarget;
use crate::i18n::t;
use crate::screens::Effect;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{AudioCall, Harness, TRUE_COLOR, music_off};
use crate::widgets::overlay::QuickOptions;

const MENU_STEP: SoundCue = SoundCue::MenuStep(AudioChannel::Effects);
const WIN_STEP: SoundCue = SoundCue::MenuStep(AudioChannel::WinMusic);
const STATISTICS_STEPS: usize = 2;
const CLASSIC_KLONDIKE_LEVELS: usize = 3;

fn place_for(screen: Screen) -> Place {
    let screens = crate::app::screen::Screens::new(
        None,
        "",
        crate::app::Zone::Utc,
        oxysol_core::Catalog::STANDARD,
        crate::clock::Instant::now(),
    );
    Place {
        screen,
        cues: screens.active(screen).cues(),
        modal: None,
        win_playing: None,
        field_open: false,
        modal_takes_keys: false,
        focus: (0, 0),
        settings: Settings::default(),
        sample_playing: false,
    }
}

#[test]
fn the_first_cue_of_the_order_wins() {
    let all = Outcome {
        acted: true,
        refused: true,
    };
    let refused = Outcome {
        acted: false,
        refused: true,
    };
    let before = Place {
        field_open: true,
        ..place_for(Screen::Settings)
    };
    let mut after = Place {
        modal: Some(modal_kind(&Modal::help())),
        focus: (0, 1),
        ..place_for(Screen::MainMenu)
    };
    after.settings.audio.effects.level = 5;
    after.settings.audio.win_music.enabled = false;
    assert_eq!(menu_cue(&before, &after, all), Some(SoundCue::MenuOpen));
    after.modal = None;
    assert_eq!(menu_cue(&before, &after, all), Some(SoundCue::MenuBack));
    after.screen = before.screen;
    after.cues = before.cues;
    assert_eq!(
        menu_cue(&before, &after, all),
        Some(SoundCue::MenuStep(AudioChannel::Effects))
    );
    after.settings.audio.effects = before.settings.audio.effects;
    assert_eq!(menu_cue(&before, &after, all), Some(SoundCue::MenuToggle));
    after.settings = before.settings.clone();
    assert_eq!(menu_cue(&before, &after, all), Some(SoundCue::MenuSelect));
    assert_eq!(menu_cue(&before, &after, refused), Some(SoundCue::MenuBack));
    after.field_open = true;
    assert_eq!(menu_cue(&before, &after, refused), Some(SoundCue::MenuMove));
    after.focus = before.focus;
    assert_eq!(
        menu_cue(&before, &after, refused),
        Some(SoundCue::MenuUnavailable)
    );
}

#[test]
fn a_music_step_during_a_sample_is_dropped_but_another_channel_step_is_not() {
    let outcome = Outcome {
        acted: true,
        refused: false,
    };
    let mut before = place_for(Screen::Settings);
    before.sample_playing = true;
    let mut after = before.clone();
    after.settings.audio.game_music.level = 55;
    assert_eq!(menu_cue(&before, &after, outcome), None);
    after.settings = before.settings.clone();
    after.settings.audio.menu_music.level = 55;
    assert_eq!(menu_cue(&before, &after, outcome), None);
    after.settings = before.settings.clone();
    after.settings.audio.win_music.level = 55;
    assert_eq!(menu_cue(&before, &after, outcome), None);
    after.settings = before.settings.clone();
    after.settings.audio.effects.level = 55;
    assert_eq!(
        menu_cue(&before, &after, outcome),
        Some(SoundCue::MenuStep(AudioChannel::Effects))
    );
    before.sample_playing = false;
    after.settings = before.settings.clone();
    after.settings.audio.game_music.level = 55;
    assert_eq!(
        menu_cue(&before, &after, outcome),
        Some(SoundCue::MenuStep(AudioChannel::GameMusic))
    );
}

#[test]
fn escape_and_the_close_button_play_the_back() {
    let mut h = settings_screen();
    assert_eq!(key(&mut h, KeyCode::Esc), [SoundCue::MenuBack]);
    h.app
        .apply(Effect::Open(DialogRequest::alert("common.error.storage")));
    assert_eq!(
        click_label(&mut h, &t("common.dialog.ok")),
        [SoundCue::MenuBack]
    );
    assert!(h.app.modal().is_none());
}

#[test]
fn a_button_that_acts_plays_the_select_and_one_that_declines_the_back() {
    let mut h = playing();
    for (label, cue) in [
        ("common.dialog.yes", SoundCue::MenuSelect),
        ("common.dialog.no", SoundCue::MenuBack),
    ] {
        h.app.apply(Effect::Open(DialogRequest::confirm(
            "board.confirm.restart",
            Effect::Restart,
        )));
        assert_eq!(click_label(&mut h, &t(label)), [cue]);
    }
}

#[test]
fn a_settings_tab_opens_by_key_and_by_click() {
    let mut h = settings_screen();
    assert_eq!(key(&mut h, KeyCode::Tab), [SoundCue::MenuOpen]);
    assert_eq!(
        click_label(&mut h, &t("settings.tab.sound")),
        [SoundCue::MenuOpen]
    );
}

#[test]
fn a_step_names_the_adjusted_channel_and_comes_after_the_new_settings() {
    for (label, channel) in [
        ("settings.row.master", AudioChannel::Effects),
        ("settings.row.music_enabled", AudioChannel::GameMusic),
        ("settings.row.game_enabled", AudioChannel::Effects),
        ("settings.row.win_enabled", AudioChannel::WinMusic),
        ("settings.row.menu_enabled", AudioChannel::Effects),
    ] {
        let mut h = settings_screen();
        click_label(&mut h, &t("settings.tab.sound"));
        let dotted = format!("{} .", t(label));
        click_label(&mut h, &dotted);
        h.type_char('1');
        h.type_char('0');
        h.type_char('0');
        h.press(KeyCode::Enter);
        h.audio.borrow_mut().calls.clear();
        let step = SoundCue::MenuStep(channel);
        assert_eq!(key(&mut h, KeyCode::Left), [step], "{label}");
        let new_settings = AudioCall::Configure(h.app.settings().audio());
        assert_eq!(
            h.audio.borrow().calls,
            [new_settings, AudioCall::Play(step)]
        );

        let (_, row) = h.find(&dotted).expect("sound row");
        let line = h.lines().remove(usize::from(row));
        let track = line[..line.find('[').expect("track")].chars().count() + 3;
        let column = u16::try_from(track).expect("column");
        let press = MouseEventKind::Down(MouseButton::Left);
        assert_eq!(mouse(&mut h, press, column, row), [step], "{label}");
        assert_eq!(key(&mut h, KeyCode::Enter), [SoundCue::MenuToggle]);
    }
}

#[test]
fn a_typed_level_steps_once_when_it_is_applied_and_goes_back_when_it_is_dropped() {
    let mut h = settings_screen();
    click_label(&mut h, &t("settings.tab.sound"));
    assert_eq!(key(&mut h, KeyCode::Char('4')), []);
    assert_eq!(key(&mut h, KeyCode::Char('0')), []);
    assert_eq!(key(&mut h, KeyCode::Enter), [MENU_STEP]);
    assert_eq!(key(&mut h, KeyCode::Char('5')), []);
    assert_eq!(key(&mut h, KeyCode::Esc), [SoundCue::MenuBack]);
}

#[test]
fn an_inert_settings_row_is_unavailable_by_key_and_by_click_and_says_so() {
    let mut h = settings_screen();
    click_label(&mut h, &t("settings.tab.display"));
    let label = t("settings.row.window_size");
    assert_eq!(click_label(&mut h, &label), [SoundCue::MenuMove]);
    assert_eq!(
        click_label(&mut h, &t("settings.value.unavailable")),
        [SoundCue::MenuUnavailable]
    );
    for code in [KeyCode::Enter, KeyCode::Left, KeyCode::Right] {
        assert_eq!(key(&mut h, code), [SoundCue::MenuUnavailable]);
    }
    let (_, row) = h.find(&label).expect("window size row");
    let line = h.lines().remove(usize::from(row));
    assert!(!line.contains('◄'), "{line}");
}

#[test]
fn a_click_on_a_blocked_row_is_unavailable_once_its_switch_has_the_focus() {
    let mut h = settings_screen();
    h.app.apply(Effect::Apply(music_off()));
    click_label(&mut h, &t("settings.tab.sound"));
    let jazz = t("audio.genre.jazz");
    assert_eq!(click_label(&mut h, &jazz), [SoundCue::MenuMove]);
    assert_eq!(click_label(&mut h, &jazz), [SoundCue::MenuUnavailable]);
}

#[test]
fn the_sound_rows_of_the_quick_options_are_unavailable_without_a_device() {
    let mut h = playing();
    let state = QuickOptions::new(h.app.settings(), false);
    h.app.open_modal(Modal::Quick(state));
    let sound = t("board.options.sound");
    assert_eq!(click_label(&mut h, &sound), [SoundCue::MenuMove]);
    assert_eq!(click_label(&mut h, &sound), [SoundCue::MenuUnavailable]);
    for code in [KeyCode::Enter, KeyCode::Left, KeyCode::Right] {
        assert_eq!(key(&mut h, code), [SoundCue::MenuUnavailable]);
    }
}

#[test]
fn an_empty_history_refuses_its_actions() {
    let mut h = Harness::new();
    for _ in 0..STATISTICS_STEPS {
        h.press(KeyCode::Down);
    }
    h.press(KeyCode::Enter);
    for code in [KeyCode::Enter, KeyCode::Char('c'), KeyCode::Char('w')] {
        assert_eq!(key(&mut h, code), [SoundCue::MenuUnavailable]);
    }
    assert_eq!(key(&mut h, KeyCode::Char('z')), []);
    assert!(!Effect::CheckWinnable(Vec::<CheckTarget>::new()).is_silent());
}

#[test]
fn a_seed_option_that_cannot_open_is_unavailable_and_its_notice_says_why() {
    let settings = Settings {
        game_options: GameOptions {
            klondike_passes: StockPasses::One,
            ..GameOptions::DEFAULT
        },
        ..Settings::default()
    };
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Down);
    assert_eq!(key(&mut h, KeyCode::Enter), [SoundCue::MenuOpen]);
    for _ in 0..CLASSIC_KLONDIKE_LEVELS {
        assert_eq!(key(&mut h, KeyCode::Down), [SoundCue::MenuMove]);
    }
    assert_eq!(key(&mut h, KeyCode::Enter), [SoundCue::MenuUnavailable]);
    assert!(h.find(&t("menu.seed.levels_standard_only")).is_some());
    h.press(KeyCode::Up);
    assert_eq!(key(&mut h, KeyCode::Enter), [SoundCue::MenuUnavailable]);
    assert!(h.find(&t("menu.seed.played_none")).is_some());
    assert_eq!(key(&mut h, KeyCode::Esc), [SoundCue::MenuBack]);
}

#[test]
fn escape_closes_the_search_of_the_game_list_with_a_back() {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    h.type_char('/');
    assert_eq!(cues_of(&mut h, |h| h.type_char('g')), []);
    assert_eq!(key(&mut h, KeyCode::Esc), [SoundCue::MenuBack]);
    assert_eq!(h.app.screen(), Screen::GameSelect);
    assert_eq!(key(&mut h, KeyCode::Esc), [SoundCue::MenuBack]);
    assert_eq!(h.app.screen(), Screen::MainMenu);
}

#[test]
fn the_win_dialog_steps_its_channel_and_refuses_a_second_mute() {
    let mut h = playing();
    h.app.apply(Effect::Open(DialogRequest::Win));
    assert_eq!(key(&mut h, KeyCode::Char('-')), [WIN_STEP]);
    assert_eq!(key(&mut h, KeyCode::Char('+')), [WIN_STEP]);
    assert_eq!(key(&mut h, KeyCode::Char('+')), []);
    assert_eq!(key(&mut h, KeyCode::Char('x')), [SoundCue::MenuSelect]);
    assert_eq!(key(&mut h, KeyCode::Char('x')), [SoundCue::MenuUnavailable]);
    assert!(h.find(&t("common.dialog.win_muted_now")).is_some());
    assert_eq!(key(&mut h, KeyCode::Char('X')), [SoundCue::MenuToggle]);
}

#[test]
fn the_low_vision_offer_toggles_on_yes_and_goes_back_on_not_now() {
    for (code, cue) in [
        (KeyCode::Null, SoundCue::MenuToggle),
        (KeyCode::Right, SoundCue::MenuBack),
    ] {
        let mut h = Harness::new();
        h.press(KeyCode::Right);
        h.press(code);
        assert_eq!(key(&mut h, KeyCode::Enter), [cue]);
        assert!(h.app.settings().low_vision_offered);
    }
}
