//! The sample of the Sound tab: what each row asks for, the button, and every way a sample ends.

mod ends;
mod icon;
mod playing;

use std::cell::RefCell;
use std::rc::Rc;

use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use super::Modal;
use crate::action::{Nav, Screen, SettingsCommand};
use crate::audio::{
    Audio, AudioChannel, AudioSettings, AudioStatus, MusicGenre, MusicGenres, PieceInfo, SoundCue,
    SoundSample,
};
use crate::celebration::CelebrationId;
use crate::i18n::{Locale, set_locale, t};
use crate::input::{Input, primary_key};
use crate::screens::Effect;
use crate::screens::settings::options::{Field, SoundField, SoundSlider};
use crate::screens::settings::tabs::{Tab, tab_keys};
use crate::settings::{CelebrationChoice, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_doubles::{sound_pieces, winter_win_pieces};
use crate::test_support::{Harness, TRUE_COLOR, music_off};

struct Spy {
    status: AudioStatus,
    /// How many fitting win pieces a win sample passes over, as a later turn does.
    win_turn: usize,
    playing: Option<SoundSample>,
    started: Vec<SoundSample>,
    stopped: usize,
    cues: Vec<SoundCue>,
    configured: usize,
}

struct SpyAudio {
    spy: Rc<RefCell<Spy>>,
    pieces: Vec<PieceInfo>,
    playing_piece: Option<String>,
}

fn piece_for(sample: SoundSample, pieces: &[PieceInfo], win_turn: usize) -> Option<&str> {
    let music = |genres: MusicGenres| {
        pieces.iter().find(|piece| {
            piece.tags.iter().any(|tag| tag == "music")
                && piece
                    .tags
                    .iter()
                    .filter_map(|tag| MusicGenre::from_id(tag))
                    .any(|genre| genres.contains(genre))
        })
    };
    match sample {
        SoundSample::Overall => None,
        SoundSample::Win(families) => pieces
            .iter()
            .filter(|piece| {
                piece.tags.iter().any(|tag| tag == "win")
                    && CelebrationId::from_id(&piece.id)
                        .is_some_and(|id| families.contains(id.family()))
            })
            .nth(win_turn),
        SoundSample::Music(genres) => music(genres),
        SoundSample::Genre(genre) => {
            let mut only = MusicGenres::NONE;
            only.set(genre, true);
            music(only)
        }
        SoundSample::FadeOnWin { genres, .. } => music(genres),
    }
    .map(|piece| piece.id.as_str())
}

impl Audio for SpyAudio {
    fn status(&self) -> AudioStatus {
        self.spy.borrow().status
    }
    fn configure(&mut self, _: &AudioSettings) {
        self.spy.borrow_mut().configured += 1;
    }
    fn play(&mut self, cue: SoundCue) {
        self.spy.borrow_mut().cues.push(cue);
    }
    fn stop(&mut self, _: AudioChannel) {}
    fn start_sample(&mut self, sample: SoundSample) {
        let mut spy = self.spy.borrow_mut();
        assert_eq!(spy.playing, None, "two samples at a time");
        spy.playing = Some(sample);
        spy.started.push(sample);
        let win_turn = spy.win_turn;
        drop(spy);
        self.playing_piece = piece_for(sample, &self.pieces, win_turn).map(str::to_owned);
    }
    fn stop_sample(&mut self) {
        let mut spy = self.spy.borrow_mut();
        assert!(spy.playing.take().is_some(), "no sample to stop");
        spy.stopped += 1;
        drop(spy);
        self.playing_piece = None;
    }
    fn sample_playing(&self) -> bool {
        self.spy.borrow().playing.is_some()
    }
    fn pieces(&self) -> &[PieceInfo] {
        &self.pieces
    }
    fn playing_piece(&self) -> Option<&str> {
        if self.spy.borrow().playing.is_some() {
            self.playing_piece.as_deref()
        } else {
            None
        }
    }
}

fn open_sound_tab(settings: Settings, status: AudioStatus) -> (Harness, Rc<RefCell<Spy>>) {
    open_sound_tab_with(settings, status, sound_pieces())
}

fn open_sound_tab_with(
    settings: Settings,
    status: AudioStatus,
    pieces: Vec<PieceInfo>,
) -> (Harness, Rc<RefCell<Spy>>) {
    set_locale(settings.locale);
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 100, 30);
    let spy = Rc::new(RefCell::new(Spy {
        status,
        win_turn: 0,
        playing: None,
        started: Vec::new(),
        stopped: 0,
        cues: Vec::new(),
        configured: 0,
    }));
    h.app.audio = Box::new(SpyAudio {
        spy: Rc::clone(&spy),
        pieces,
        playing_piece: None,
    });
    h.app.apply(Effect::Goto(Screen::Settings));
    for _ in tab_keys(Tab::default().index(), Tab::Sound.index()) {
        h.press(KeyCode::Tab);
    }
    spy.borrow_mut().cues.clear();
    (h, spy)
}

fn music_on() -> Settings {
    let mut settings = music_off();
    settings.audio.game_music.enabled = true;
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

fn stop_button() -> String {
    format!(
        "{} {}",
        primary_key(SettingsCommand::Listen).unwrap_or_default(),
        t("settings.footer.stop")
    )
}

fn click_text(h: &mut Harness, text: &str) {
    let (column, row) = h
        .find(text)
        .unwrap_or_else(|| panic!("{text} is not drawn"));
    h.click(column, row);
}

#[test]
fn every_button_row_plays_its_literal_sample_by_key_and_by_the_footer_button() {
    let settings = Settings {
        celebrations: CelebrationChoice::Trumpets.to_families(),
        ..music_on()
    };
    let expected: [(Field, SoundSample); 9] = [
        (Field::Sound(SoundField::Style), SoundSample::Overall),
        (
            Field::Sound(SoundField::MUSIC),
            SoundSample::Music(MusicGenres::CLASSIC),
        ),
        (
            Field::Sound(SoundField::Genre(MusicGenre::Jazz)),
            SoundSample::Genre(MusicGenre::Jazz),
        ),
        (
            Field::Sound(SoundField::Genre(MusicGenre::Pop)),
            SoundSample::Genre(MusicGenre::Pop),
        ),
        (
            Field::Sound(SoundField::Genre(MusicGenre::Electro)),
            SoundSample::Genre(MusicGenre::Electro),
        ),
        (
            Field::Sound(SoundField::Genre(MusicGenre::Calm)),
            SoundSample::Genre(MusicGenre::Calm),
        ),
        (
            Field::Sound(SoundField::Genre(MusicGenre::Holiday)),
            SoundSample::Genre(MusicGenre::Holiday),
        ),
        (
            Field::Sound(SoundField::FadesOnWin),
            SoundSample::FadeOnWin {
                genres: MusicGenres::CLASSIC,
                families: settings.celebrations,
            },
        ),
        (
            Field::Sound(SoundField::Celebration),
            SoundSample::Win(settings.celebrations),
        ),
    ];
    let (mut h, spy) = open_sound_tab(settings, AudioStatus::Ready);
    for (field, sample) in expected {
        focus(&mut h, field);
        spy.borrow_mut().started.clear();
        press_listen(&mut h);
        assert_eq!(spy.borrow().playing, Some(sample), "{field:?}");
        press_listen(&mut h);
        click_text(&mut h, &button());
        assert_eq!(spy.borrow().playing, Some(sample), "{field:?}");
        click_text(&mut h, &stop_button());
        assert_eq!(spy.borrow().started, [sample; 2], "{field:?}");
        assert_eq!(spy.borrow().playing, None, "{field:?}");
    }
}

#[test]
fn a_button_row_that_is_off_plays_its_sample_and_listening_changes_and_saves_nothing() {
    let mut settings = music_on();
    settings.audio.genres.jazz = false;
    let (mut h, spy) = open_sound_tab(settings.clone(), AudioStatus::Ready);
    h.storage.borrow_mut().settings = None;
    let configured = spy.borrow().configured;
    focus(&mut h, Field::Sound(SoundField::Genre(MusicGenre::Jazz)));
    press_listen(&mut h);
    assert!(spy.borrow().playing.is_some());
    press_listen(&mut h);
    assert_eq!(h.storage.borrow().settings, None);
    assert_eq!(*h.app.settings(), settings);
    assert_eq!(spy.borrow().configured, configured);

    settings.audio.game_music.enabled = false;
    let (mut h, spy) = open_sound_tab(settings, AudioStatus::Ready);
    focus(&mut h, Field::Sound(SoundField::MUSIC));
    press_listen(&mut h);
    assert!(matches!(
        spy.borrow().playing,
        Some(SoundSample::Music(genres)) if !genres.jazz && genres.pop
    ));
}

#[test]
fn p_on_a_silent_row_plays_the_unavailable_cue_and_the_reason_line_says_why() {
    let mut off = music_on();
    off.audio.enabled = false;
    let mut master_zero = music_on();
    master_zero.audio.master = 0;
    let mut music_zero = music_on();
    music_zero.audio.game_music.level = 0;
    let both_rows = [
        Field::Sound(SoundField::MUSIC),
        Field::Sound(SoundField::Celebration),
    ];
    for (settings, status, reason, fields) in [
        (
            off,
            AudioStatus::Ready,
            "settings.audio.off",
            vec![
                Field::Sound(SoundField::MASTER),
                Field::Sound(SoundField::Celebration),
            ],
        ),
        (
            music_on(),
            AudioStatus::NoDevice,
            "settings.audio.no_device",
            both_rows.to_vec(),
        ),
        (
            music_on(),
            AudioStatus::NotBuilt,
            "settings.audio.not_built",
            both_rows.to_vec(),
        ),
        (
            master_zero,
            AudioStatus::Ready,
            "settings.audio.level_zero",
            both_rows.to_vec(),
        ),
        (
            music_zero,
            AudioStatus::Ready,
            "settings.audio.level_zero",
            vec![Field::Sound(SoundField::MUSIC)],
        ),
    ] {
        let (mut h, spy) = open_sound_tab(settings, status);
        for field in fields {
            focus(&mut h, field);
            let text = h.text();
            assert!(!text.contains(&button()), "{reason} {field:?}");
            assert!(!text.contains(&stop_button()), "{reason} {field:?}");
            assert!(text.contains(&*t(reason)), "{reason} {field:?}");
            spy.borrow_mut().cues.clear();
            press_listen(&mut h);
            assert_eq!(spy.borrow().cues, [SoundCue::MenuUnavailable], "{reason}");
            assert_eq!(spy.borrow().started, [], "{reason}");
        }
    }
}

#[test]
fn p_on_a_row_without_a_button_plays_the_unavailable_cue() {
    let (mut h, spy) = open_sound_tab(music_on(), AudioStatus::Ready);
    for field in [
        Field::Sound(SoundField::MASTER),
        Field::Sound(SoundField::MusicPlace),
        Field::Sound(SoundField::Slider(SoundSlider::Channel(
            AudioChannel::Effects,
        ))),
        Field::Sound(SoundField::Slider(SoundSlider::Channel(
            AudioChannel::WinMusic,
        ))),
        Field::Sound(SoundField::Slider(SoundSlider::MenuEffects)),
    ] {
        focus(&mut h, field);
        let text = h.text();
        assert!(!text.contains(&button()), "{field:?}");
        assert!(!text.contains(&stop_button()), "{field:?}");
        spy.borrow_mut().cues.clear();
        press_listen(&mut h);
        assert_eq!(spy.borrow().cues, [SoundCue::MenuUnavailable], "{field:?}");
        assert_eq!(spy.borrow().started, [], "{field:?}");
    }
}

#[test]
fn changing_another_setting_does_not_hide_why_there_is_no_sound() {
    let mut settings = Settings::default();
    settings.audio.enabled = false;
    let (mut h, _) = open_sound_tab(settings, AudioStatus::Ready);
    let mut next = h.app.settings().clone();
    next.interface_size = crate::settings::InterfaceSize::ALL
        .into_iter()
        .find(|size| *size != next.interface_size)
        .unwrap_or_default();
    h.app.apply(Effect::Apply(next));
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
    let footer_line = |h: &mut Harness, locale: Locale| {
        let tail = help(locale);
        h.lines()
            .into_iter()
            .find(|line| line.trim().ends_with(&tail))
            .map(|line| line.trim().to_owned())
            .unwrap_or_default()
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
                let line = footer_line(&mut h, locale);
                assert!(line.ends_with(&help(locale)), "{locale:?}: {line}");
                let expect_listen = field == Field::Sound(SoundField::Celebration)
                    && enabled
                    && status == AudioStatus::Ready;
                assert_eq!(
                    line.contains(&button()),
                    expect_listen,
                    "{locale:?} {field:?}: {line}"
                );
            }
        }
        let mut settings = Settings {
            locale,
            ..music_on()
        };
        settings.audio.master = 0;
        let (mut h, _) = open_sound_tab(settings, AudioStatus::Ready);
        focus(&mut h, Field::Sound(SoundField::MUSIC));
        let line = footer_line(&mut h, locale);
        assert!(line.ends_with(&help(locale)), "{locale:?}: {line}");
        assert!(!line.contains(&button()), "{locale:?}: {line}");
        assert!(
            h.text().contains(&*t("settings.audio.level_zero")),
            "{locale:?}"
        );

        let settings = Settings {
            locale,
            ..music_on()
        };
        let (mut h, _) = open_sound_tab(settings, AudioStatus::Ready);
        focus(&mut h, Field::Sound(SoundField::MUSIC));
        press_listen(&mut h);
        let line = footer_line(&mut h, locale);
        assert!(line.ends_with(&help(locale)), "{locale:?}: {line}");
        assert!(line.contains(&stop_button()), "{locale:?}: {line}");
    }
    set_locale(Locale::EnUs);
}
