//! Dependent rows (O-147): dependency rule, visual states without color, keyboard/wheel/mouse
//! skipping, clicks moving focus to the blocking switch, and focus repair from quick options.

use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseEvent, MouseEventKind};

use super::super::dependencies::blocking_switch;
use super::super::options::{Field, SoundField, SoundSlider};
use super::super::tabs::Tab;
use super::super::values::line;
use super::{
    bare, focus_in_tab, is_focused_row, line_of, open_settings, settings_menu_index, switch_to_tab,
};
use crate::app::{FontFacts, Screen};
use crate::audio::{AudioChannel, MusicGenre, SoundCue};
use crate::caps::ColorDepth;
use crate::i18n::{Locale, set_locale, t};
use crate::input::Input;
use crate::settings::{Aid, AuraStyle, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR, sound_styles};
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
    for _ in 0..settings_menu_index() {
        h.press(KeyCode::Down);
    }
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Settings);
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
    let mut sound_off = Settings::default();
    sound_off.audio.enabled = false;
    sound_off.audio.music.enabled = true;
    for field in [
        Field::Sound(SoundField::Style),
        Field::Sound(SoundField::MUSIC),
        Field::Sound(SoundField::MusicPlace),
        Field::Sound(SoundField::Genre(MusicGenre::Jazz)),
        Field::Sound(SoundField::FadesOnWin),
        Field::Sound(SoundField::Slider(SoundSlider::Channel(AudioChannel::Game))),
        Field::Sound(SoundField::Slider(SoundSlider::Channel(AudioChannel::Win))),
        Field::Sound(SoundField::Slider(SoundSlider::Channel(AudioChannel::Menu))),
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
    let music_off = Settings::default();
    for field in [
        Field::Sound(SoundField::MusicPlace),
        Field::Sound(SoundField::Genre(MusicGenre::Calm)),
        Field::Sound(SoundField::FadesOnWin),
    ] {
        assert_eq!(
            blocking_switch(field, &music_off, true, FontFacts::default()),
            Some(Field::Sound(SoundField::MUSIC))
        );
    }
    assert_eq!(
        blocking_switch(
            Field::Sound(SoundField::Style),
            &music_off,
            true,
            FontFacts::default()
        ),
        None
    );
    let marks_only = Settings {
        aura_style: AuraStyle::MarksOnly,
        ..Settings::default()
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
    let mut sound_off = Settings::default();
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
    assert!(unavailable.ends_with(" (unavailable)"), "{unavailable}");
    assert!(!unavailable.ends_with("))"), "{unavailable}");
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
}

#[test]
fn keyboard_and_wheel_skip_blocked_rows_in_both_directions_and_wrap() {
    let mut sound_off = Settings::default();
    sound_off.audio.enabled = false;
    let mut h = open_with(sound_off);
    switch_to_tab(&mut h, Tab::Sound);
    assert_eq!(
        focused_field_of(&mut h, Tab::Sound),
        Some(Field::Sound(SoundField::MASTER))
    );

    for expected in [
        Field::Sound(SoundField::Celebration),
        Field::Sound(SoundField::MASTER),
    ] {
        assert_eq!(
            cues_for(&mut h, |h| h.press(KeyCode::Down)),
            [SoundCue::MenuMove]
        );
        assert_eq!(focused_field_of(&mut h, Tab::Sound), Some(expected));
    }
    for expected in [
        Field::Sound(SoundField::Celebration),
        Field::Sound(SoundField::MASTER),
    ] {
        let cues = cues_for(&mut h, |h| send_mouse(h, MouseEventKind::ScrollUp, 20, 10));
        assert_eq!(cues, [SoundCue::MenuMove]);
        assert_eq!(focused_field_of(&mut h, Tab::Sound), Some(expected));
    }
    let cues = cues_for(&mut h, |h| {
        send_mouse(h, MouseEventKind::ScrollDown, 20, 10)
    });
    assert_eq!(cues, [SoundCue::MenuMove]);
    assert_eq!(
        focused_field_of(&mut h, Tab::Sound),
        Some(Field::Sound(SoundField::Celebration))
    );

    let marks_only = Settings {
        aura_style: AuraStyle::MarksOnly,
        ..Settings::default()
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
    let mut sound_off = Settings::default();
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
            AudioChannel::Game,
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
        Some(Field::Sound(SoundField::MUSIC))
    );
    assert!(!h.app.settings().audio.music.enabled);
}

#[test]
fn switching_off_keeps_focus_and_celebrations_stay_editable_with_sound_off() {
    let mut h = open_settings();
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
