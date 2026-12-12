//! The sample of the Sound tab: what each row asks for, the button, and every way a sample ends.

mod ends;
mod icon;

use std::cell::RefCell;
use std::rc::Rc;

use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use super::{Modal, Screen};
use crate::action::{Nav, SettingsCommand};
use crate::audio::{
    Audio, AudioChannel, AudioSettings, AudioStatus, MusicGenre, MusicGenres, SoundCue, SoundSample,
};
use crate::i18n::{Locale, set_locale, t};
use crate::input::{Input, primary_key};
use crate::screens::Effect;
use crate::screens::settings::options::{Field, SoundField, SoundSlider};
use crate::screens::settings::tabs::Tab;
use crate::settings::{CelebrationChoice, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};

struct Spy {
    status: AudioStatus,
    playing: Option<SoundSample>,
    started: Vec<SoundSample>,
    stopped: usize,
    cues: Vec<SoundCue>,
    configured: usize,
}

struct SpyAudio(Rc<RefCell<Spy>>);

impl Audio for SpyAudio {
    fn status(&self) -> AudioStatus {
        self.0.borrow().status
    }
    fn configure(&mut self, _: &AudioSettings) {
        self.0.borrow_mut().configured += 1;
    }
    fn play(&mut self, cue: SoundCue) {
        self.0.borrow_mut().cues.push(cue);
    }
    fn stop(&mut self, _: AudioChannel) {}
    fn start_sample(&mut self, sample: SoundSample) {
        let mut spy = self.0.borrow_mut();
        assert_eq!(spy.playing, None, "two samples at a time");
        spy.playing = Some(sample);
        spy.started.push(sample);
    }
    fn stop_sample(&mut self) {
        let mut spy = self.0.borrow_mut();
        assert!(spy.playing.take().is_some(), "no sample to stop");
        spy.stopped += 1;
    }
    fn sample_playing(&self) -> bool {
        self.0.borrow().playing.is_some()
    }
}

fn open_sound_tab(settings: Settings, status: AudioStatus) -> (Harness, Rc<RefCell<Spy>>) {
    set_locale(settings.locale);
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 100, 30);
    let spy = Rc::new(RefCell::new(Spy {
        status,
        playing: None,
        started: Vec::new(),
        stopped: 0,
        cues: Vec::new(),
        configured: 0,
    }));
    h.app.audio = Box::new(SpyAudio(Rc::clone(&spy)));
    h.app.apply(Effect::Goto(Screen::Settings));
    for _ in 0..Tab::Sound.index() {
        h.press(KeyCode::Tab);
    }
    spy.borrow_mut().cues.clear();
    (h, spy)
}

fn music_on() -> Settings {
    let mut settings = Settings::default();
    settings.audio.music.enabled = true;
    settings
}

fn focus(h: &mut Harness, field: Field) {
    let place = Tab::Sound.fields().iter().position(|row| *row == field);
    for _ in 0..Tab::Sound.fields().len() {
        if Some(h.app.screens.settings.focus_place().1) == place {
            break;
        }
        h.press(KeyCode::Down);
    }
    assert_eq!(Some(h.app.screens.settings.focus_place().1), place);
}

fn press_listen(h: &mut Harness) {
    h.press(KeyCode::Char('p'));
}

fn button() -> String {
    format!(
        "{} {}",
        primary_key(SettingsCommand::Listen).unwrap_or_default(),
        t("settings.footer.listen")
    )
}

fn click_text(h: &mut Harness, text: &str) {
    let (column, row) = h
        .find(text)
        .unwrap_or_else(|| panic!("{text} is not drawn"));
    h.click(column, row);
}

fn only(genre: MusicGenre) -> SoundSample {
    let mut genres = MusicGenres::NONE;
    genres.set(genre, true);
    SoundSample::Music(genres)
}

#[test]
fn every_row_plays_its_sample_by_key_and_by_button() {
    let settings = Settings {
        celebrations: CelebrationChoice::Trumpets.to_families(),
        ..music_on()
    };
    let win = SoundSample::Win(settings.celebrations);
    let music = SoundSample::Music(settings.audio.genres);
    let fades = SoundSample::FadeOnWin {
        genres: settings.audio.genres,
        families: settings.celebrations,
    };
    let expected = |field| match field {
        Field::Sound(SoundField::MASTER | SoundField::Style) => SoundSample::Overall,
        Field::Sound(SoundField::Slider(SoundSlider::Channel(AudioChannel::Game))) => {
            SoundSample::Game
        }
        Field::Sound(SoundField::Slider(SoundSlider::Channel(AudioChannel::Menu))) => {
            SoundSample::Menu
        }
        Field::Sound(
            SoundField::Slider(SoundSlider::Channel(AudioChannel::Win)) | SoundField::Celebration,
        ) => win,
        Field::Sound(SoundField::Genre(genre)) => only(genre),
        Field::Sound(SoundField::FadesOnWin) => fades,
        _ => music,
    };
    let (mut h, spy) = open_sound_tab(settings, AudioStatus::Ready);
    for field in Tab::Sound.fields().iter().copied() {
        focus(&mut h, field);
        spy.borrow_mut().started.clear();
        press_listen(&mut h);
        press_listen(&mut h);
        click_text(&mut h, &button());
        click_text(&mut h, &button());
        assert_eq!(spy.borrow().started, [expected(field); 2], "{field:?}");
        assert_eq!(spy.borrow().playing, None, "{field:?}");
    }
}

#[test]
fn a_row_that_is_off_plays_its_sample_and_listening_changes_and_saves_nothing() {
    let mut settings = music_on();
    settings.audio.genres.jazz = false;
    for channel in [
        &mut settings.audio.game,
        &mut settings.audio.win,
        &mut settings.audio.menu,
    ] {
        channel.enabled = false;
    }
    let (mut h, spy) = open_sound_tab(settings.clone(), AudioStatus::Ready);
    h.storage.borrow_mut().settings = None;
    let configured = spy.borrow().configured;
    for field in [
        Field::Sound(SoundField::Genre(MusicGenre::Jazz)),
        Field::Sound(SoundField::Slider(SoundSlider::Channel(AudioChannel::Game))),
        Field::Sound(SoundField::Slider(SoundSlider::Channel(AudioChannel::Win))),
        Field::Sound(SoundField::Slider(SoundSlider::Channel(AudioChannel::Menu))),
    ] {
        focus(&mut h, field);
        press_listen(&mut h);
        assert!(spy.borrow().playing.is_some(), "{field:?}");
        press_listen(&mut h);
    }
    assert_eq!(h.storage.borrow().settings, None);
    assert_eq!(*h.app.settings(), settings);
    assert_eq!(spy.borrow().configured, configured);

    settings.audio.music.enabled = false;
    let (mut h, spy) = open_sound_tab(settings, AudioStatus::Ready);
    focus(&mut h, Field::Sound(SoundField::MUSIC));
    press_listen(&mut h);
    assert!(matches!(
        spy.borrow().playing,
        Some(SoundSample::Music(genres)) if !genres.jazz && genres.pop
    ));
}

#[test]
fn the_button_is_dimmed_with_the_reason_while_nothing_can_be_heard() {
    let mut off = Settings::default();
    off.audio.enabled = false;
    for (settings, status, reason) in [
        (off, AudioStatus::Ready, "settings.audio.off"),
        (
            Settings::default(),
            AudioStatus::NoDevice,
            "settings.audio.no_device",
        ),
        (
            Settings::default(),
            AudioStatus::NotBuilt,
            "settings.audio.not_built",
        ),
    ] {
        let (mut h, spy) = open_sound_tab(settings, status);
        for field in [
            Field::Sound(SoundField::MASTER),
            Field::Sound(SoundField::Celebration),
        ] {
            focus(&mut h, field);
            assert!(h.text().contains(&format!("({})", button())), "{reason}");
            assert!(h.text().contains(&*t(reason)), "{reason}");
            spy.borrow_mut().cues.clear();
            press_listen(&mut h);
            assert_eq!(spy.borrow().cues, [SoundCue::MenuUnavailable], "{reason}");
            click_text(&mut h, &button());
            assert_eq!(spy.borrow().started, [], "{reason}");
        }
    }
}

#[test]
fn an_open_preview_does_not_hide_why_there_is_no_sound() {
    let mut settings = Settings::default();
    settings.audio.enabled = false;
    let (mut h, _) = open_sound_tab(settings, AudioStatus::Ready);
    let mut previewed = h.app.settings().clone();
    previewed.interface_size = crate::settings::InterfaceSize::ALL
        .into_iter()
        .find(|size| *size != previewed.interface_size)
        .unwrap_or_default();
    h.app.apply(Effect::Preview(previewed));
    assert!(h.app.previewing());
    assert!(h.text().contains(&*t("settings.audio.off")));
}

#[test]
fn the_button_is_on_the_sound_tab_only_and_p_elsewhere_plays_nothing() {
    let (mut h, spy) = open_sound_tab(Settings::default(), AudioStatus::Ready);
    for _ in 1..Tab::ALL.len() {
        h.press(KeyCode::Tab);
        assert!(!h.text().contains(&button()));
        spy.borrow_mut().cues.clear();
        press_listen(&mut h);
        assert_eq!(spy.borrow().cues, []);
        assert_eq!(h.app.modal(), None);
    }
    assert_eq!(spy.borrow().started, []);
}

#[test]
fn p_is_text_while_a_level_is_typed() {
    let (mut h, spy) = open_sound_tab(Settings::default(), AudioStatus::Ready);
    h.type_char('4');
    h.type_char('p');
    assert!(h.text().contains("[4p_]"));
    assert!(!h.text().contains(&button()));
    assert_eq!(spy.borrow().started, []);
}

#[test]
fn the_key_line_fits_at_100_by_30_in_every_locale() {
    let help = |locale: Locale| {
        set_locale(locale);
        format!(
            "{} {}",
            primary_key(Nav::Help).unwrap_or_default(),
            t("help.action.help")
        )
    };
    for locale in Locale::ALL {
        for (enabled, status) in [
            (true, AudioStatus::Ready),
            (false, AudioStatus::Ready),
            (true, AudioStatus::NoDevice),
        ] {
            let mut settings = Settings {
                locale,
                ..music_on()
            };
            settings.audio.enabled = enabled;
            let (mut h, _) = open_sound_tab(settings, status);
            for field in [
                Field::Sound(SoundField::MASTER),
                Field::Sound(SoundField::Celebration),
            ] {
                focus(&mut h, field);
                let lines = h.lines();
                let line = lines.iter().find(|line| line.contains(&button()));
                let line = line.map(|line| line.trim()).unwrap_or_default();
                assert!(line.ends_with(&help(locale)), "{locale:?}: {line}");
            }
        }
    }
    set_locale(Locale::EnUs);
}
