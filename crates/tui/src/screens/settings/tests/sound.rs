use std::time::Instant;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;
use ratatui::style::Color;

use super::super::listen::draw_icon;
use super::super::options::{Field, SoundField, SoundSlider};
use super::super::tabs::Tab;
use super::{focus_in_tab, goto_settings, line_of, open_settings};
use crate::app::FontFacts;
use crate::audio::{AudioChannel, AudioStatus, MusicGenre, MusicPlace, SILENT};
use crate::caps::ColorDepth;
use crate::glyphs::Glyphs;
use crate::i18n::t;
use crate::input::Input;
use crate::screens::{Effect, ViewCtx};
use crate::settings::{GlyphMode, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};
use crate::theme::Theme;
use crate::theme::ThemeId;
use crate::theme::Token;
use crate::theme::contrast::contrast_ratio;

const SOUND_ROWS: [SoundSlider; 5] = SoundSlider::ALL;

fn level(h: &Harness, slider: SoundSlider) -> u8 {
    slider.level(h.app.settings())
}

fn enabled(h: &Harness, slider: SoundSlider) -> bool {
    slider.channel_settings(h.app.settings()).enabled
}

fn replace_typed(h: &mut Harness, text: &str) {
    h.type_char('0');
    h.press(KeyCode::Backspace);
    for c in text.chars() {
        h.type_char(c);
    }
    h.press(KeyCode::Enter);
}

fn track(h: &mut Harness, field: Field) -> (u16, u16, u16) {
    let (_, row) = h
        .find(&format!("{} .", t(field.label_key())))
        .unwrap_or_default();
    let lines = h.lines();
    let line = lines
        .get(usize::from(row))
        .map(String::as_str)
        .unwrap_or_default();
    let start = line.find('[').unwrap_or_default();
    let end = line[start + 1..]
        .find(']')
        .map_or(start + 1, |at| start + 1 + at);
    let first = line[..start].chars().count() + 1;
    let last = first + line[start + 1..end].chars().count();
    let first = u16::try_from(first).unwrap_or_default();
    let last = u16::try_from(last).unwrap_or_default();
    (first, last.saturating_sub(1), row)
}

fn drag(h: &mut Harness, kind: MouseEventKind, column: u16, row: u16) {
    h.send(Input::Mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }));
}

#[test]
fn sound_owns_every_audio_row_and_the_other_canonical_tabs_own_none() {
    assert_eq!(Tab::Sound.fields().len(), 15);
    for tab in [Tab::Cards, Tab::Screen, Tab::Gameplay] {
        assert!(
            tab.fields().iter().all(|field| !field.is_audio()),
            "{tab:?} owns an audio row"
        );
    }
    for sound in SoundField::ALL {
        assert!(Tab::Sound.fields().contains(&Field::Sound(sound)));
    }
}

#[test]
fn every_sound_row_steps_and_reaches_bounds_by_keyboard() {
    for slider in SOUND_ROWS {
        let field = Field::Sound(SoundField::Slider(slider));
        let mut h = open_settings();
        focus_in_tab(&mut h, Tab::Sound, field);
        h.press(KeyCode::Home);
        assert!(enabled(&h, slider), "{field:?}");
        assert_eq!(level(&h, slider), 0, "{field:?}");
        h.press(KeyCode::Right);
        assert_eq!(level(&h, slider), 5, "{field:?}");
        h.press(KeyCode::End);
        assert_eq!(level(&h, slider), 100, "{field:?}");
        h.press(KeyCode::Left);
        assert_eq!(level(&h, slider), 95, "{field:?}");
        assert_eq!(
            h.storage
                .borrow()
                .settings
                .as_ref()
                .map(|s| slider.level(s)),
            Some(95)
        );
    }
}

#[test]
fn every_sound_row_supports_mouse_click_and_drag() {
    for slider in SOUND_ROWS {
        let field = Field::Sound(SoundField::Slider(slider));
        let mut h = open_settings();
        h.resize(130, 40);
        focus_in_tab(&mut h, Tab::Sound, field);
        let (start, end, row) = track(&mut h, field);
        h.click(start, row);
        assert!(enabled(&h, slider), "{field:?} click");
        assert_eq!(level(&h, slider), 0, "{field:?} click");
        let _ = h.lines();
        drag(&mut h, MouseEventKind::Drag(MouseButton::Left), end, row);
        drag(&mut h, MouseEventKind::Up(MouseButton::Left), end, row);
        assert_eq!(level(&h, slider), 100, "{field:?} drag");
        assert_eq!(
            h.storage
                .borrow()
                .settings
                .as_ref()
                .map(|s| slider.level(s)),
            Some(100)
        );
    }
}

#[test]
fn a_drag_on_a_channel_track_changes_its_level_and_music_children_keep_their_indent() {
    let slider = SoundSlider::Channel(AudioChannel::Music);
    let field = Field::Sound(SoundField::Slider(slider));
    let mut h = open_settings();
    h.resize(130, 40);
    focus_in_tab(&mut h, Tab::Sound, field);
    h.press(KeyCode::Enter);
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::MusicPlace));
    let place = line_of(&mut h, &t(Field::Sound(SoundField::MusicPlace).label_key()));
    assert!(
        place.trim_start().starts_with("►   "),
        "two-column indent missing: {place}"
    );
    focus_in_tab(&mut h, Tab::Sound, field);
    let (start, end, row) = track(&mut h, field);
    h.click(start, row);
    assert!(enabled(&h, slider), "click");
    assert_eq!(level(&h, slider), 0, "click");
    drag(&mut h, MouseEventKind::Drag(MouseButton::Left), end, row);
    drag(&mut h, MouseEventKind::Up(MouseButton::Left), end, row);
    assert_eq!(level(&h, slider), 100, "drag");
}

fn sound_off() -> Settings {
    let mut settings = Settings::default();
    settings.audio.enabled = false;
    settings
}

#[test]
fn left_and_right_on_an_off_row_switch_on_at_remembered_level() {
    let mut h = open_settings();
    h.app.apply(Effect::Apply(sound_off()));
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::MASTER));
    assert_eq!(level(&h, SoundSlider::Master), 70);
    h.press(KeyCode::Right);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 70);
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 70);
    h.press(KeyCode::Left);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 70);
}

#[test]
fn a_click_or_drag_on_the_track_switches_on_including_at_zero() {
    let mut h = open_settings();
    h.resize(130, 40);
    h.app.apply(Effect::Apply(sound_off()));
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::MASTER));
    let (start, end, row) = track(&mut h, Field::Sound(SoundField::MASTER));
    drag(&mut h, MouseEventKind::Down(MouseButton::Left), start, row);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, SILENT);
    drag(&mut h, MouseEventKind::Drag(MouseButton::Left), end, row);
    drag(&mut h, MouseEventKind::Up(MouseButton::Left), end, row);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 100);
}

#[test]
fn typing_a_level_switches_on_also_for_zero() {
    let mut h = open_settings();
    h.app.apply(Effect::Apply(sound_off()));
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::MASTER));
    replace_typed(&mut h, "0");
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, SILENT);
    h.press(KeyCode::Char(' '));
    assert!(!h.app.settings().audio.enabled);
    replace_typed(&mut h, "40");
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 40);
}

#[test]
fn typed_values_apply_exactly_and_invalid_input_is_visible_and_cancellable() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::MASTER));
    for (text, expected) in [("0", 0), ("100", 100), ("37", 37)] {
        replace_typed(&mut h, text);
        assert_eq!(h.app.settings().audio.master, expected);
    }
    replace_typed(&mut h, "101");
    assert_eq!(h.app.settings().audio.master, 37);
    assert!(
        h.text()
            .contains(t("settings.value.invalid_level").as_ref())
    );
    h.press(KeyCode::Esc);
    assert!(
        !h.text()
            .contains(t("settings.value.invalid_level").as_ref())
    );
    assert_eq!(h.app.settings().audio.master, 37);

    replace_typed(&mut h, "abc");
    assert_eq!(h.app.settings().audio.master, 37);
    assert!(
        h.text()
            .contains(t("settings.value.invalid_level").as_ref())
    );
    h.press(KeyCode::Esc);
    assert_eq!(h.app.settings().audio.master, 37);
}

#[test]
fn clicking_another_row_cancels_the_typed_field() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::MASTER));
    let (pct_col, pct_row) = h.find("70%").expect("percentage");
    h.click(pct_col, pct_row);
    assert!(h.text().contains("[70_]"));
    let music = Field::Sound(SoundField::MUSIC);
    let (column, row) = h.find(&t(music.label_key())).unwrap_or_default();
    h.click(column, row);
    assert!(!h.text().contains("[70_]"));
    assert!(h.app.settings().audio.music.enabled);
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().audio.master, 70);
    assert_eq!(level(&h, SoundSlider::Channel(AudioChannel::Music)), 95);
}

#[test]
fn sound_settings_persist_into_a_new_app_instance() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::MASTER));
    replace_typed(&mut h, "37");
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::MUSIC));
    h.press(KeyCode::Enter);
    focus_in_tab(
        &mut h,
        Tab::Sound,
        Field::Sound(SoundField::Genre(MusicGenre::Jazz)),
    );
    h.press(KeyCode::Enter);
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::MusicPlace));
    h.press(KeyCode::Enter);
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::FadesOnWin));
    h.press(KeyCode::Enter);
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::Celebration));
    h.press(KeyCode::Right);

    let saved = MemoryStorage {
        settings: h.storage.borrow().settings.clone(),
        ..MemoryStorage::new()
    };
    let restarted = Harness::with(saved, TRUE_COLOR, 120, 40);
    let settings = restarted.app.settings();
    assert_eq!(settings.audio.master, 37);
    assert!(settings.audio.music.enabled);
    assert!(!settings.audio.genres.jazz);
    assert_eq!(settings.audio.music_place, MusicPlace::Everywhere);
    assert!(!settings.audio.fades_on_win);
    assert!(settings.celebrations.drum_roll);
    assert!(!settings.celebrations.trumpets);
}

#[test]
fn only_button_rows_have_a_sample_and_it_is_the_literal_one() {
    use crate::audio::{AudioStatus, MusicGenres, SoundSample};
    use crate::screens::settings::SettingsScreen;
    use crate::settings::CelebrationFamilies;

    let settings = Settings::default();
    let expected: [(SoundField, Option<SoundSample>); 14] = [
        (SoundField::MASTER, None),
        (SoundField::Style, Some(SoundSample::Overall)),
        (
            SoundField::MUSIC,
            Some(SoundSample::Music(MusicGenres::DEFAULT)),
        ),
        (SoundField::MusicPlace, None),
        (
            SoundField::Genre(MusicGenre::Jazz),
            Some(SoundSample::Genre(MusicGenre::Jazz)),
        ),
        (
            SoundField::Genre(MusicGenre::Pop),
            Some(SoundSample::Genre(MusicGenre::Pop)),
        ),
        (
            SoundField::Genre(MusicGenre::Electro),
            Some(SoundSample::Genre(MusicGenre::Electro)),
        ),
        (
            SoundField::Genre(MusicGenre::Calm),
            Some(SoundSample::Genre(MusicGenre::Calm)),
        ),
        (
            SoundField::Genre(MusicGenre::Holiday),
            Some(SoundSample::Genre(MusicGenre::Holiday)),
        ),
        (
            SoundField::FadesOnWin,
            Some(SoundSample::FadeOnWin {
                genres: MusicGenres::DEFAULT,
                families: CelebrationFamilies::CLASSIC,
            }),
        ),
        (
            SoundField::Slider(SoundSlider::Channel(AudioChannel::Game)),
            None,
        ),
        (
            SoundField::Slider(SoundSlider::Channel(AudioChannel::Win)),
            None,
        ),
        (
            SoundField::Slider(SoundSlider::Channel(AudioChannel::Menu)),
            None,
        ),
        (
            SoundField::Celebration,
            Some(SoundSample::Win(CelebrationFamilies::CLASSIC)),
        ),
    ];
    for (sound, sample) in expected {
        assert_eq!(sound.sample(&settings), sample, "{sound:?}");
    }
    let screen = SettingsScreen::new();
    assert_eq!(screen.sample(&settings, AudioStatus::Ready), None);
}

#[test]
fn the_playing_sign_reaches_the_text_contrast_target_in_every_theme_on_both_rows() {
    for id in ThemeId::ALL {
        let theme = Theme::new(id, ColorDepth::TrueColor);
        let glyphs = Glyphs::new(GlyphMode::Unicode);
        let settings = Settings::default();
        let ctx = ViewCtx {
            theme: &theme,
            glyphs: &glyphs,
            settings: &settings,
            caps: &TRUE_COLOR,
            audio_status: AudioStatus::Ready,
            sound_styles: &[],
            saved: None,
            pointer: None,
            now: Instant::now(),
            font: FontFacts::default(),
            notice: None,
            latest_achievement: None,
            playing_sample: None,
        };
        for focused in [true, false] {
            let row_style = if focused { theme.focus() } else { theme.base() };
            let mut term =
                Terminal::new(TestBackend::new(3, 1)).unwrap_or_else(|never| match never {});
            term.draw(|frame| {
                draw_icon(frame, Rect::new(0, 0, 3, 1), true, focused, row_style, &ctx);
            })
            .unwrap_or_else(|never| match never {});
            let cell = &term.backend().buffer()[(1, 0)];
            let (Color::Rgb(fr, fg, fb), Color::Rgb(br, bg, bb)) = (cell.fg, cell.bg) else {
                panic!(
                    "{id:?} focused={focused}: sign drawn as {:?} on {:?}",
                    cell.fg, cell.bg
                );
            };
            let ratio = contrast_ratio([fr, fg, fb], [br, bg, bb]);
            assert!(
                ratio >= id.contrast_target(),
                "{id:?} focused={focused}: contrast {ratio}"
            );
        }
    }
}

#[test]
fn a_focused_settings_slider_keeps_its_filled_part_visible_in_every_theme_and_glyphset() {
    let slider = SOUND_ROWS[0];
    let field = Field::Sound(SoundField::Slider(slider));
    for theme_id in [ThemeId::Dark, ThemeId::Light, ThemeId::HighContrast] {
        for glyph_mode in [GlyphMode::Unicode, GlyphMode::Ascii] {
            let mut h = open_settings();
            h.app.apply(Effect::Apply(Settings {
                theme: theme_id,
                glyph_mode,
                ..Settings::default()
            }));
            focus_in_tab(&mut h, Tab::Sound, field);
            h.press(KeyCode::Home);
            for _ in 0..10 {
                h.press(KeyCode::Right);
            }
            assert_eq!(level(&h, slider), 50, "{theme_id:?} {glyph_mode:?}");
            let (first, last, row) = track(&mut h, field);
            let theme = Theme::new(theme_id, ColorDepth::TrueColor);
            let buffer = h.terminal.backend().buffer().clone();
            let filled = &buffer[(first, row)];
            assert_eq!(
                Some(filled.fg),
                theme.style(Token::Accent, Token::Surface).fg,
                "{theme_id:?} {glyph_mode:?}: filled cell"
            );
            assert_ne!(
                Some(filled.fg),
                theme.focus().fg,
                "{theme_id:?} {glyph_mode:?}: filled cell under the focus bar"
            );
            let (Color::Rgb(fr, fg, fb), Color::Rgb(br, bg, bb)) = (filled.fg, filled.bg) else {
                panic!(
                    "{theme_id:?} {glyph_mode:?}: filled cell drawn as {:?} on {:?}",
                    filled.fg, filled.bg
                );
            };
            assert!(
                contrast_ratio([fr, fg, fb], [br, bg, bb]) >= 4.5,
                "{theme_id:?} {glyph_mode:?}: filled part contrast"
            );
            let empty = &buffer[(last, row)];
            assert_eq!(
                Some(empty.fg),
                theme.focus().fg,
                "{theme_id:?} {glyph_mode:?}: empty cell keeps the focus style"
            );
        }
    }
}

#[test]
fn the_range_of_a_sound_level_has_a_dash_in_unicode_and_a_hyphen_in_ascii() {
    for (caps, shown) in [(TRUE_COLOR, "0–100"), (PLAIN, "0-100")] {
        let mut h = Harness::with(MemoryStorage::new(), caps, 120, 40);
        goto_settings(&mut h);
        focus_in_tab(
            &mut h,
            Tab::Sound,
            Field::Sound(SoundField::Slider(SoundSlider::Master)),
        );
        let text = h.text();
        assert!(text.contains(shown), "{text}");
        assert!(caps.unicode || text.is_ascii(), "{text}");
    }
}
