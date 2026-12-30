//! Dependent rows (O-147): dependency rule, visual states without color, keyboard/wheel/mouse
//! skipping, clicks moving focus to the blocking switch, and focus repair from quick options.

use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseEvent, MouseEventKind};

use super::super::dependencies::blocking_switch;
use super::super::options::{Field, SoundField, SoundSlider};
use super::super::tabs::Tab;
use super::super::values::line;
use super::{bare, focus_in_tab, goto_settings, is_focused_row, line_of, switch_to_tab};
use crate::app::FontFacts;
use crate::audio::{AudioChannel, MusicGenre, SoundCue};
use crate::caps::ColorDepth;
use crate::i18n::{Locale, set_locale, t};
use crate::input::Input;
use crate::settings::{Aid, AuraStyle, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR, music_off, sound_styles};
use crate::theme::{Theme, ThemeId, Token};

fn send_mouse(h: &mut Harness, kind: MouseEventKind, column: u16, row: u16) {
    h.send(Input::Mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }));
}

pub(super) fn open_with(settings: Settings) -> Harness {
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    goto_settings(&mut h);
    h
}

pub(super) fn focused_field_of(h: &mut Harness, tab: Tab) -> Option<Field> {
    let lines = h.lines_without_pane();
    tab.fields()
        .iter()
        .copied()
        .find(|field| lines.iter().any(|line| is_focused_row(line, *field)))
}

fn cues_for(h: &mut Harness, f: impl FnOnce(&mut Harness)) -> Vec<SoundCue> {
    h.audio.borrow_mut().cues.clear();
    f(h);
    h.audio.borrow().cues.clone()
}

#[test]
fn one_rule_defines_every_dependency_and_unavailable_rows_are_never_blocked() {
    let mut sound_off = music_off();
    sound_off.audio.enabled = false;
    sound_off.audio.game_music.enabled = true;
    for field in [
        Field::Sound(SoundField::Style),
        Field::Sound(SoundField::GAME_MUSIC),
        Field::Sound(SoundField::MENU_MUSIC),
        Field::Sound(SoundField::Genre(MusicGenre::Jazz)),
        Field::Sound(SoundField::FadesOnWin),
        Field::Sound(SoundField::WIN_MUSIC),
        Field::Sound(SoundField::EFFECTS),
    ] {
        assert_eq!(
            blocking_switch(field, &sound_off, true, FontFacts::default()),
            Some(Field::Sound(SoundField::MASTER)),
            "{field:?}"
        );
        assert_eq!(
            blocking_switch(field, &sound_off, false, FontFacts::default()),
            None,
            "{field:?} unavailable"
        );
    }
    assert_eq!(
        blocking_switch(
            Field::Sound(SoundField::Celebration),
            &sound_off,
            true,
            FontFacts::default()
        ),
        None
    );
    let quiet = music_off();
    for field in [
        Field::Sound(SoundField::Genre(MusicGenre::Calm)),
        Field::Sound(SoundField::FadesOnWin),
    ] {
        assert_eq!(
            blocking_switch(field, &quiet, true, FontFacts::default()),
            Some(Field::Sound(SoundField::GAME_MUSIC))
        );
    }
    let mut menu_only = music_off();
    menu_only.audio.menu_music.enabled = true;
    assert_eq!(
        blocking_switch(
            Field::Sound(SoundField::Genre(MusicGenre::Calm)),
            &menu_only,
            true,
            FontFacts::default()
        ),
        None
    );
    assert_eq!(
        blocking_switch(
            Field::Sound(SoundField::FadesOnWin),
            &menu_only,
            true,
            FontFacts::default()
        ),
        Some(Field::Sound(SoundField::GAME_MUSIC))
    );
    assert_eq!(
        blocking_switch(
            Field::Sound(SoundField::Style),
            &quiet,
            true,
            FontFacts::default()
        ),
        None
    );
    let marks_only = Settings {
        aura_style: AuraStyle::MarksOnly,
        ..music_off()
    };
    for field in [Field::AuraColour, Field::AuraSize, Field::Aid(Aid::Aura)] {
        assert_eq!(
            blocking_switch(field, &marks_only, true, FontFacts::default()),
            Some(Field::AuraStyle)
        );
    }
    assert_eq!(
        blocking_switch(
            Field::Aid(Aid::TargetMarks),
            &marks_only,
            true,
            FontFacts::default()
        ),
        None
    );
}

#[test]
fn active_blocked_and_unavailable_are_distinct_without_color_and_aligned() {
    set_locale(Locale::EnUs);
    let mut sound_off = music_off();
    sound_off.audio.enabled = false;
    let styles = sound_styles();
    let facts = (200, FontFacts::default());
    let active = line(
        Field::Sound(SoundField::Celebration),
        &sound_off,
        true,
        &styles,
        facts,
        None,
    );
    let blocked = line(
        Field::Sound(SoundField::Style),
        &sound_off,
        true,
        &styles,
        facts,
        None,
    );
    let unavailable = line(
        Field::Sound(SoundField::Style),
        &sound_off,
        false,
        &styles,
        facts,
        None,
    );

    assert!(active.ends_with("  Random"), "{active}");
    assert!(blocked.ends_with(" (Soft)"), "{blocked}");
    assert!(unavailable.ends_with("  Soft"), "{unavailable}");
    assert!(!unavailable.contains("unavailable"), "{unavailable}");
    assert!(!blocked.contains("unavailable"), "{blocked}");

    let mut h = open_with(sound_off);
    switch_to_tab(&mut h, Tab::Sound);
    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let muted = theme.style(Token::TextMuted, Token::Background).fg;
    let (col, row) = h
        .find(&t(Field::Sound(SoundField::Style).label_key()))
        .expect("sound style");
    assert_eq!(Some(h.terminal.backend().buffer()[(col, row)].fg), muted);
    let (cel_col, cel_row) = h
        .find(&t(Field::Sound(SoundField::Celebration).label_key()))
        .expect("celebration");
    assert_ne!(
        Some(h.terminal.backend().buffer()[(cel_col, cel_row)].fg),
        muted
    );

    let mut popular_screen = crate::screens::settings::SettingsScreen::new();
    let settings = Settings::default();
    let glyphs = crate::glyphs::Glyphs::new(settings.glyph_mode);
    let popular_ctx = crate::view::ViewCtx {
        theme: &theme,
        glyphs: &glyphs,
        settings: &settings,
        caps: &crate::test_support::TRUE_COLOR,
        audio_status: crate::audio::AudioStatus::NoDevice,
        sound_styles: &styles,
        saved: None,
        waiting_games: &[],
        pointer: None,
        now: std::time::Instant::now(),
        font: FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30))
        .unwrap_or_else(|never| match never {});
    term.draw(|frame| popular_screen.draw(frame, frame.area(), &popular_ctx))
        .unwrap_or_else(|never| match never {});
    let buf = term.backend().buffer();
    let popular_lines = crate::test_support::buffer_lines(buf);
    let popular_text = popular_lines.join("\n");
    let reason = t("settings.audio.no_device");
    assert_eq!(
        popular_text.matches(&*reason).count(),
        1,
        "Popular shows the unavailability reason once while focused on Theme:\n{popular_text}"
    );
    let sound_label = format!("{} .", t(Field::Sound(SoundField::MASTER).label_key()));
    let (sound_col, sound_row) = popular_lines
        .iter()
        .enumerate()
        .find_map(|(r, line)| {
            let b = line.find(&*sound_label)?;
            Some((
                u16::try_from(line[..b].chars().count()).ok()?,
                u16::try_from(r).ok()?,
            ))
        })
        .expect("sound on popular");
    assert_eq!(Some(buf[(sound_col, sound_row)].fg), muted);
}

#[test]
fn keyboard_and_wheel_skip_blocked_rows_in_both_directions_and_wrap() {
    let mut sound_off = music_off();
    sound_off.audio.enabled = false;
    let mut h = open_with(sound_off);
    switch_to_tab(&mut h, Tab::Sound);
    assert_eq!(
        focused_field_of(&mut h, Tab::Sound),
        Some(Field::Sound(SoundField::MASTER))
    );

    for expected in [
        Field::Sound(SoundField::Celebration),
        Field::Sound(SoundField::Player),
        Field::Sound(SoundField::MASTER),
    ] {
        assert_eq!(
            cues_for(&mut h, |h| h.press(KeyCode::Down)),
            [SoundCue::MenuMove]
        );
        assert_eq!(focused_field_of(&mut h, Tab::Sound), Some(expected));
    }
    assert_eq!(
        cues_for(&mut h, |h| send_mouse(h, MouseEventKind::ScrollUp, 20, 10)),
        []
    );
    assert_eq!(
        focused_field_of(&mut h, Tab::Sound),
        Some(Field::Sound(SoundField::MASTER))
    );
    for expected in [
        Field::Sound(SoundField::Celebration),
        Field::Sound(SoundField::Player),
    ] {
        let cues = cues_for(&mut h, |h| {
            send_mouse(h, MouseEventKind::ScrollDown, 20, 10)
        });
        assert_eq!(cues, [SoundCue::MenuMove]);
        assert_eq!(focused_field_of(&mut h, Tab::Sound), Some(expected));
    }
    assert_eq!(
        cues_for(&mut h, |h| {
            send_mouse(h, MouseEventKind::ScrollDown, 20, 10)
        }),
        []
    );
    assert_eq!(
        focused_field_of(&mut h, Tab::Sound),
        Some(Field::Sound(SoundField::Player))
    );
    for expected in [
        Field::Sound(SoundField::Celebration),
        Field::Sound(SoundField::MASTER),
    ] {
        let cues = cues_for(&mut h, |h| send_mouse(h, MouseEventKind::ScrollUp, 20, 10));
        assert_eq!(cues, [SoundCue::MenuMove]);
        assert_eq!(focused_field_of(&mut h, Tab::Sound), Some(expected));
    }

    let marks_only = Settings {
        aura_style: AuraStyle::MarksOnly,
        ..music_off()
    };
    let mut cards = open_with(marks_only);
    focus_in_tab(&mut cards, Tab::Cards, Field::AuraStyle);
    cards.press(KeyCode::Down);
    assert_eq!(
        focused_field_of(&mut cards, Tab::Cards),
        Some(Field::Aid(Aid::TargetMarks))
    );
    cards.press(KeyCode::Up);
    assert_eq!(
        focused_field_of(&mut cards, Tab::Cards),
        Some(Field::AuraStyle)
    );
}

#[test]
fn clicking_a_blocked_row_moves_focus_to_its_switch_plays_move_and_changes_nothing() {
    let mut sound_off = music_off();
    sound_off.audio.enabled = false;
    let mut h = open_with(sound_off);
    switch_to_tab(&mut h, Tab::Sound);
    h.press(KeyCode::Down);
    h.storage.borrow_mut().settings = None;
    let before = h.app.settings().clone();

    let (col, row) = h
        .find(&t(
            Field::Sound(SoundField::Genre(MusicGenre::Jazz)).label_key()
        ))
        .expect("jazz");
    assert_eq!(
        cues_for(&mut h, |h| h.click(col, row)),
        [SoundCue::MenuMove]
    );
    assert_eq!(
        focused_field_of(&mut h, Tab::Sound),
        Some(Field::Sound(SoundField::MASTER))
    );
    assert_eq!(h.app.settings(), &before);
    assert_eq!(h.storage.borrow().settings, None);

    let (game_col, game_row) = h
        .find(&t(Field::Sound(SoundField::Slider(SoundSlider::Channel(
            AudioChannel::Effects,
        )))
        .label_key()))
        .expect("game effects");
    h.press(KeyCode::Down);
    assert_eq!(
        cues_for(&mut h, |h| h.click(game_col, game_row)),
        [SoundCue::MenuMove]
    );
    assert_eq!(
        focused_field_of(&mut h, Tab::Sound),
        Some(Field::Sound(SoundField::MASTER))
    );
    assert_eq!(h.app.settings(), &before);

    h.press(KeyCode::Enter);
    assert!(h.app.settings().audio.enabled);
    let (jazz_col, jazz_row) = h
        .find(&t(
            Field::Sound(SoundField::Genre(MusicGenre::Jazz)).label_key()
        ))
        .expect("jazz");
    assert_eq!(
        cues_for(&mut h, |h| h.click(jazz_col, jazz_row)),
        [SoundCue::MenuMove]
    );
    assert_eq!(
        focused_field_of(&mut h, Tab::Sound),
        Some(Field::Sound(SoundField::GAME_MUSIC))
    );
    assert!(!h.app.settings().audio.game_music.enabled);
}

#[test]
fn switching_off_keeps_focus_and_celebrations_stay_editable_with_sound_off() {
    let mut h = open_with(music_off());
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::MASTER));
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().audio.enabled);
    assert_eq!(
        focused_field_of(&mut h, Tab::Sound),
        Some(Field::Sound(SoundField::MASTER))
    );

    h.press(KeyCode::Down);
    assert_eq!(
        focused_field_of(&mut h, Tab::Sound),
        Some(Field::Sound(SoundField::Celebration))
    );
    h.press(KeyCode::Enter);
    assert!(h.app.settings().celebrations.drum_roll);
    assert!(!h.app.settings().celebrations.trumpets);
    assert!(bare(&line_of(&mut h, &t("settings.row.win_celebration"))).ends_with("Drum roll"));
}
