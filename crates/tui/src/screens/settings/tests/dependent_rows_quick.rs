//! Quick options Music dependency on the Sound row (O-147).

use std::time::Instant;

use oxysol_core::{DrawCount, Variant};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::super::dependencies::blocking_switch;
use super::super::options::{Field, SoundField};
use super::super::tabs::Tab;
use super::dependent_rows::{focused_field_of, open_with};
use super::{focus_in_tab, switch_to_tab};
use crate::Modal;
use crate::action::{Action, Nav, Screen};
use crate::app::FontFacts;
use crate::audio::{AudioStatus, MusicGenre, SoundCue};
use crate::caps::ColorDepth;
use crate::effect::Effect;
use crate::glyphs::Glyphs;
use crate::i18n::{Locale, set_locale, t};
use crate::layout::InterfaceSize;
use crate::settings::{Aid, Settings};
use crate::test_support::{Harness, TRUE_COLOR, music_off};
use crate::theme::{Theme, ThemeId};
use crate::view::ViewCtx;
use crate::widgets::overlay::{self, BoardView, QuickOptions};

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const SOUND_ROW: usize = 0;
const EFFECTS_ROW: usize = 2;
const FIRST_AID: usize = 3;
/// Every pair of the Sound and the Music switch.
const SWITCHES: [(bool, bool); 4] = [(true, true), (true, false), (false, true), (false, false)];

fn settings_with(sound_enabled: bool, music_enabled: bool) -> Settings {
    let mut settings = music_off();
    settings.audio.enabled = sound_enabled;
    settings.audio.game_music.enabled = music_enabled;
    settings
}

fn quick_focus(h: &Harness) -> Option<usize> {
    match h.app.modal() {
        Some(Modal::Quick(state)) => Some(state.focus),
        _ => None,
    }
}

fn quick_lines(modal: &Modal, settings: &Settings, audio_status: AudioStatus) -> Vec<String> {
    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let glyphs = Glyphs::new(settings.glyph_mode);
    let ctx = ViewCtx {
        theme: &theme,
        glyphs: &glyphs,
        settings,
        caps: &TRUE_COLOR,
        audio_status,
        sound_styles: &[],
        saved: None,
        waiting_games: &[],
        pointer: None,
        now: Instant::now(),
        font: FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap_or_else(|never| match never {});
    term.draw(|frame| {
        overlay::draw(frame, frame.area(), modal, &BoardView::None, &ctx);
    })
    .unwrap_or_else(|never| match never {});
    crate::test_support::buffer_lines(term.backend().buffer())
}

fn find_music(lines: &[String]) -> &str {
    lines
        .iter()
        .find(|line| line.contains(&*t("settings.row.game_music")))
        .expect("music line")
}

fn step_up_from_the_first_aid(modal: &mut Modal) -> Option<usize> {
    if let Modal::Quick(state) = modal {
        state.focus = FIRST_AID;
    }
    let key = KeyEvent::new(KeyCode::Up, KeyModifiers::NONE);
    assert_eq!(
        overlay::handle(modal, &key, Some(Action::Nav(Nav::Up))),
        None
    );
    match modal {
        Modal::Quick(state) => Some(state.focus),
        _ => None,
    }
}

fn expected_blocker(
    sound: SoundField,
    audio_status: AudioStatus,
    sound_enabled: bool,
    music_enabled: bool,
) -> Option<Field> {
    let independent = matches!(
        sound,
        SoundField::MASTER | SoundField::Celebration | SoundField::Player
    );
    if independent || !audio_status.is_ready() {
        None
    } else if !sound_enabled {
        Some(Field::Sound(SoundField::MASTER))
    } else if matches!(sound, SoundField::Genre(_) | SoundField::FadesOnWin) && !music_enabled {
        Some(Field::Sound(SoundField::GAME_MUSIC))
    } else {
        None
    }
}

#[test]
fn settings_block_the_sound_rows_under_the_same_switches_with_and_without_output() {
    for audio_status in [AudioStatus::Ready, AudioStatus::NoDevice] {
        for (sound_enabled, music_enabled) in SWITCHES {
            let settings = settings_with(sound_enabled, music_enabled);
            for sound in SoundField::ALL {
                assert_eq!(
                    blocking_switch(
                        Field::Sound(sound),
                        &settings,
                        audio_status.is_ready(),
                        FontFacts::default()
                    ),
                    expected_blocker(sound, audio_status, sound_enabled, music_enabled),
                    "{audio_status:?} sound {sound_enabled} music {music_enabled} {sound:?}"
                );
            }
        }
    }
}

#[test]
fn quick_options_skip_music_without_sound_but_reach_it_and_say_why_without_output() {
    for audio_status in [AudioStatus::Ready, AudioStatus::NoDevice] {
        for (sound_enabled, music_enabled) in SWITCHES {
            let case = format!("{audio_status:?} sound {sound_enabled} music {music_enabled}");
            let settings = settings_with(sound_enabled, music_enabled);
            let mut modal = Modal::Quick(QuickOptions::new(&settings, audio_status.is_ready()));
            let blocked = audio_status.is_ready() && !sound_enabled;
            let expected = if blocked { SOUND_ROW } else { EFFECTS_ROW };
            assert_eq!(
                step_up_from_the_first_aid(&mut modal),
                Some(expected),
                "{case}"
            );
            let lines = quick_lines(&modal, &settings, audio_status);
            let music = find_music(&lines);
            assert_eq!(music.contains("100%)"), blocked, "{case}: {music}");
            let reason = t("settings.audio.no_device");
            assert_eq!(
                lines.iter().any(|line| line.contains(&*reason)),
                audio_status == AudioStatus::NoDevice,
                "{case}: {lines:?}"
            );
        }
    }
}

#[test]
fn quick_options_music_follows_sound_switch_and_fits_all_locales() {
    let mut h = Harness::new();
    h.app.apply(Effect::Apply(music_off()));
    h.resize(100, 30);
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(5),
        undo_allowed: true,
    });
    h.type_char('o');
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().audio.enabled);

    let music_line = h
        .lines()
        .into_iter()
        .find(|line| line.contains(&*t("settings.row.game_music")))
        .expect("music line");
    assert!(music_line.contains("(Off "), "{music_line}");

    h.audio.borrow_mut().cues.clear();
    h.press(KeyCode::Down);
    assert_eq!(h.audio.borrow().cues, [SoundCue::MenuMove]);
    assert_eq!(quick_focus(&h), Some(FIRST_AID));

    let track_x = u16::try_from(
        music_line[..music_line.find('[').expect("track")]
            .chars()
            .count(),
    )
    .expect("col")
        + 2;
    let (_, music_row) = h.find(&t("settings.row.game_music")).expect("music row");
    h.audio.borrow_mut().cues.clear();
    h.click(track_x, music_row);
    assert_eq!(h.audio.borrow().cues, [SoundCue::MenuMove]);
    assert_eq!(quick_focus(&h), Some(0));
    assert!(!h.app.settings().audio.game_music.enabled);

    h.press(KeyCode::BackTab);
    assert_eq!(quick_focus(&h), Some(Aid::ALL.len() + FIRST_AID + 4));

    for locale in Locale::ALL {
        set_locale(locale);
        for size in InterfaceSize::ALL {
            let mut settings = Settings {
                locale,
                interface_size: size,
                ..music_off()
            };
            settings.audio.enabled = false;
            let modal = Modal::Quick(QuickOptions::new(&settings, true));
            let lines = quick_lines(&modal, &settings, AudioStatus::Ready);
            let music = find_music(&lines);
            assert!(music.contains("100%)"), "{locale:?} {size:?}: {music}");
        }
    }
    set_locale(Locale::EnUs);
}

fn reopen_settings(h: &mut Harness) {
    let (col, row) = h.find(&t("common.menu.settings")).expect("settings item");
    h.click(col, row);
    assert_eq!(h.app.screen(), Screen::Settings);
}

#[test]
fn settings_reopen_on_popular_and_keep_tab_and_row_across_sub_windows() {
    let mut h = open_with(Settings::default());
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::Player));
    h.press(KeyCode::Enter);
    assert!(matches!(h.app.modal(), Some(Modal::Player(_))));
    h.press(KeyCode::Esc);
    assert_eq!(
        focused_field_of(&mut h, Tab::Sound),
        Some(Field::Sound(SoundField::Player))
    );

    h.press(KeyCode::Char('?'));
    assert!(matches!(h.app.modal(), Some(Modal::Help(_))));
    h.press(KeyCode::Esc);
    assert_eq!(
        focused_field_of(&mut h, Tab::Sound),
        Some(Field::Sound(SoundField::Player))
    );

    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    reopen_settings(&mut h);
    assert!(
        h.text()
            .contains(&format!("[{}]", t(Tab::Popular.label_key()))),
        "reopening from the main menu opens Popular"
    );
    assert_eq!(
        focused_field_of(&mut h, Tab::Popular),
        Some(Tab::Popular.fields()[0]),
        "reopening from the main menu focuses row 0"
    );
}

#[test]
fn focused_row_repairs_upward_when_blocked_while_settings_stays_open() {
    let mut initial = Settings::default();
    initial.audio.game_music.enabled = true;
    initial.audio.menu_music.enabled = true;
    let mut h = open_with(initial);
    focus_in_tab(
        &mut h,
        Tab::Sound,
        Field::Sound(SoundField::Genre(MusicGenre::Jazz)),
    );
    let mut music_off = h.app.settings().clone();
    music_off.audio.game_music.enabled = false;
    music_off.audio.menu_music.enabled = false;
    h.app.apply(Effect::Apply(music_off));
    assert_eq!(
        focused_field_of(&mut h, Tab::Sound),
        Some(Field::Sound(SoundField::MENU_MUSIC))
    );

    switch_to_tab(&mut h, Tab::Popular);
    focus_in_tab(&mut h, Tab::Popular, Field::Sound(SoundField::GAME_MUSIC));
    let mut sound_off = h.app.settings().clone();
    sound_off.audio.enabled = false;
    h.app.apply(Effect::Apply(sound_off));
    assert_eq!(
        focused_field_of(&mut h, Tab::Popular),
        Some(Field::Sound(SoundField::MASTER))
    );
}

#[test]
fn quick_options_block_glow_around_when_glow_style_is_marks_only() {
    use crate::settings::AuraStyle;
    use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};

    let settings = Settings {
        aura_style: AuraStyle::MarksOnly,
        ..music_off()
    };
    let mut modal = Modal::Quick(QuickOptions::new(&settings, true));
    let lines = quick_lines(&modal, &settings, AudioStatus::Ready);
    let glow_label = t(Aid::Aura.label_key());
    let (glow_row, glow_line) = lines
        .iter()
        .enumerate()
        .find(|(_, line)| line.contains(&*glow_label))
        .expect("glow around row");
    assert!(
        glow_line.contains('(') && glow_line.contains(')'),
        "{glow_line}"
    );

    let before = settings.aids();
    let click_col = u16::try_from(glow_line.find(&*glow_label).expect("label col")).expect("col");
    let click_row = u16::try_from(glow_row).expect("row");
    let click = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: click_col,
        row: click_row,
        modifiers: KeyModifiers::NONE,
    };
    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let glyphs = Glyphs::new(settings.glyph_mode);
    let ctx = ViewCtx {
        theme: &theme,
        glyphs: &glyphs,
        settings: &settings,
        caps: &TRUE_COLOR,
        audio_status: AudioStatus::Ready,
        sound_styles: &[],
        saved: None,
        waiting_games: &[],
        pointer: None,
        now: Instant::now(),
        font: FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap_or_else(|never| match never {});
    let area = ratatui::layout::Rect::new(0, 0, 100, 30);
    term.draw(|frame| {
        overlay::draw(frame, frame.area(), &modal, &BoardView::None, &ctx);
    })
    .unwrap_or_else(|never| match never {});
    assert_eq!(overlay::handle_mouse(&mut modal, area, &click), None);
    if let Modal::Quick(state) = &modal {
        assert_eq!(state.aids, before);
    }
    assert!(overlay::take_refused(&mut modal));

    let no_audio = QuickOptions::new(&settings, false);
    assert_eq!(no_audio.focus, FIRST_AID + 1);

    let mut focus_modal = Modal::Quick(QuickOptions::new(&settings, true));
    if let Modal::Quick(state) = &mut focus_modal {
        state.focus = EFFECTS_ROW;
    }
    let down = KeyEvent::new(KeyCode::Down, KeyModifiers::NONE);
    overlay::handle(&mut focus_modal, &down, Some(Action::Nav(Nav::Down)));
    if let Modal::Quick(state) = &focus_modal {
        assert_eq!(state.focus, FIRST_AID + 1);
    }
}
