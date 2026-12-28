//! The Sound and Music rows of the quick options dialog seen from the application: both change
//! the settings at once for every game, keep the aids of the running game out of the saved
//! settings, and keep their remembered level while off, also across a restart.

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

use super::*;
use crate::action::Nav;
use crate::app::{Deps, DisplayDeps, Zone};
use crate::audio::{AudioOptions, AudioSettings, AudioStatus, NullAudio, SILENT};
use crate::export::NullExporter;
use crate::i18n::{Locale, set_locale, t, tf};
use crate::input::{Input, primary_key};
use crate::layout::InterfaceSize;
use crate::settings::{Aid, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_doubles::{ClipboardLog, RecordingClipboard, SharedStorage, sound_styles};
use crate::test_support::{Harness, PLAIN, StubSolver, StubState, TRUE_COLOR, music_off};
use crate::theme::{Theme, Token};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use std::cell::RefCell;
use std::rc::Rc;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const SOUND: usize = 0;
const MUSIC: usize = 1;
const AURA: usize = 3;

fn game(settings: Settings, size: (u16, u16)) -> Harness {
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, size.0, size.1);
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(5),
        undo_allowed: true,
    });
    h.lines();
    h
}

fn dialog_focus(h: &Harness) -> Option<usize> {
    match h.app.modal() {
        Some(Modal::Quick(state)) => Some(state.focus),
        _ => None,
    }
}

fn open(h: &mut Harness) {
    h.type_char('o');
    assert!(dialog_focus(h).is_some(), "{}", h.text());
}

fn focus(h: &mut Harness, index: usize) {
    for _ in 0..index {
        h.press(KeyCode::Down);
    }
    assert_eq!(dialog_focus(h), Some(index));
}

fn saved(h: &Harness) -> Option<Settings> {
    h.storage.borrow().settings.clone()
}

fn configured(h: &Harness) -> Option<AudioSettings> {
    h.audio.borrow().configured.last().cloned()
}

fn mouse(h: &mut Harness, kind: MouseEventKind, column: u16, row: u16) {
    h.send(Input::Mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }));
}

fn down_at(h: &mut Harness, column: u16, row: u16) {
    mouse(h, MouseEventKind::Down(MouseButton::Left), column, row);
}

fn drag_to(h: &mut Harness, column: u16, row: u16) {
    mouse(h, MouseEventKind::Drag(MouseButton::Left), column, row);
}

fn up_at(h: &mut Harness, column: u16, row: u16) {
    mouse(h, MouseEventKind::Up(MouseButton::Left), column, row);
}

fn track_ends(h: &mut Harness, label_key: &str) -> (u16, u16, u16) {
    let label = t(label_key).into_owned();
    let (_, row) = h.find(&label).expect("sound row");
    let lines = h.lines();
    let line = &lines[usize::from(row)];
    let start = line.find('[').expect("track");
    let end = line.find(']').expect("track");
    let left = u16::try_from(line[..start].chars().count()).expect("columns") + 1;
    let right = u16::try_from(line[..end].chars().count()).expect("columns") - 1;
    (left, right, row)
}

#[test]
fn sound_off_saves_at_once_and_left_or_right_switches_on_at_remembered_level() {
    let mut h = game(music_off(), (100, 30));
    open(&mut h);
    let playing = configured(&h).expect("audio configured");
    focus(&mut h, SOUND);
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 70);
    assert_eq!(
        configured(&h).map(|s| s.audio),
        Some(AudioOptions {
            enabled: false,
            master: SILENT,
            ..playing.audio
        })
    );
    h.press(KeyCode::Right);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 70);
    h.press(KeyCode::Char(' '));
    assert!(!h.app.settings().audio.enabled);
    h.press(KeyCode::Left);
    assert!(!h.app.settings().audio.enabled);
    h.press(KeyCode::Right);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 70);
}

#[test]
fn music_row_toggles_steps_and_keeps_remembered_level_when_off() {
    let mut h = game(music_off(), (100, 30));
    open(&mut h);
    focus(&mut h, MUSIC);
    assert!(!h.app.settings().audio.game_music.enabled);
    assert_eq!(h.app.settings().audio.game_music.level, 100);
    h.press(KeyCode::Left);
    assert!(!h.app.settings().audio.game_music.enabled);
    assert_eq!(h.app.settings().audio.game_music.level, 100);
    h.press(KeyCode::Right);
    assert!(h.app.settings().audio.game_music.enabled);
    assert_eq!(h.app.settings().audio.game_music.level, 100);
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().audio.game_music.level, 95);
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().audio.game_music.enabled);
    assert_eq!(h.app.settings().audio.game_music.level, 95);
    let music_line = h
        .lines()
        .into_iter()
        .find(|line| line.contains(&*t("settings.row.game_music")))
        .expect("music line");
    assert!(
        music_line.contains("Off  [░░░░░░░░░░░░░░░░░░░░░]  95%"),
        "{music_line}"
    );
}

#[test]
fn the_level_returns_after_closing_the_window_and_a_restart() {
    let mut h = game(music_off(), (100, 30));
    open(&mut h);
    focus(&mut h, SOUND);
    h.press(KeyCode::Left);
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 65);
    h.press(KeyCode::Esc);
    let stored = saved(&h).expect("saved settings");

    let mut restarted = game(stored, (100, 30));
    open(&mut restarted);
    let sound_line = restarted
        .lines()
        .into_iter()
        .find(|line| line.contains(&*t("settings.row.master")))
        .expect("sound line");
    assert!(
        sound_line.contains("Off  [░░░░░░░░░░░░░░░░░░░░░]  65%"),
        "{sound_line}"
    );
    focus(&mut restarted, SOUND);
    restarted.press(KeyCode::Enter);
    assert!(restarted.app.settings().audio.enabled);
    assert_eq!(restarted.app.settings().audio.master, 65);
    assert_eq!(configured(&restarted).map(|s| s.audio.master), Some(65));
}

#[test]
fn home_end_and_track_clicks_switch_on_also_at_zero_and_digits_do_not_open_typing() {
    let mut h = game(music_off(), (100, 30));
    open(&mut h);
    focus(&mut h, SOUND);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Home);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, SILENT);
    h.press(KeyCode::End);
    assert_eq!(h.app.settings().audio.master, 100);

    h.type_char('5');
    assert!(!h.text().contains("[5_]"));
    assert_eq!(h.app.settings().audio.master, 100);
    let (pct_col, pct_row) = h.find("100%").expect("percentage");
    h.click(pct_col, pct_row);
    assert!(!h.text().contains("[100_]"));
    assert!(h.app.settings().audio.enabled);

    h.press(KeyCode::Enter);
    assert!(!h.app.settings().audio.enabled);
    let (left_col, right_col, row) = track_ends(&mut h, "settings.row.master");
    down_at(&mut h, left_col, row);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, SILENT);
    drag_to(&mut h, right_col, row);
    up_at(&mut h, right_col, row);
    assert_eq!(h.app.settings().audio.master, 100);
}

#[test]
fn label_click_toggles_and_same_step_drag_writes_nothing() {
    let mut h = game(music_off(), (100, 30));
    open(&mut h);
    let (col, row) = h.find(&t("settings.row.master")).expect("sound");
    h.click(col, row);
    assert!(!h.app.settings().audio.enabled);

    let (left_col, _, row) = track_ends(&mut h, "settings.row.master");
    down_at(&mut h, left_col, row);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, SILENT);

    h.storage.borrow_mut().settings = None;
    drag_to(&mut h, left_col, row);
    assert_eq!(h.storage.borrow().settings, None);
    up_at(&mut h, left_col, row);
    assert_eq!(h.storage.borrow().settings, None);
}

#[test]
fn o_enter_mutes_and_o_enter_again_restores_the_level() {
    let mut settings = music_off();
    settings.audio.master = 55;
    let mut h = game(settings, (100, 30));

    open(&mut h);
    assert_eq!(dialog_focus(&h), Some(SOUND));
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 55);
    assert_eq!(configured(&h).map(|s| s.audio.master), Some(SILENT));

    h.type_char('o');
    assert!(dialog_focus(&h).is_none());

    open(&mut h);
    assert_eq!(dialog_focus(&h), Some(SOUND));
    h.press(KeyCode::Enter);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 55);
    assert_eq!(configured(&h).map(|s| s.audio.master), Some(55));
}

#[test]
fn without_a_sound_device_sound_rows_are_dimmed_show_reason_and_focus_starts_on_aura() {
    let storage = Rc::new(RefCell::new(MemoryStorage::new()));
    let clipboard = Rc::new(RefCell::new(ClipboardLog::default()));
    let mut app = App::new(
        Deps {
            storage: Box::new(SharedStorage(Rc::clone(&storage))),
            audio: Box::new(NullAudio::new(AudioStatus::NoDevice)),
            clipboard: Box::new(RecordingClipboard(Rc::clone(&clipboard))),
            exporter: Box::new(NullExporter),
            caps: TRUE_COLOR,
            seeds: Box::new(|| 5),
            unix_ms: Box::new(|| 0),
            seasons_follow_date: false,
            celebration_seed: 0,
            start_seed: None,
            start_game: None,
            start_locale: None,
            start_ascii: false,
            sound_styles: sound_styles(),
            user_theme: crate::theme::UserTheme::Missing,
            solver: Box::new(StubSolver(Rc::new(RefCell::new(StubState::default())))),
            display: DisplayDeps::none(),
            version: crate::test_support::TEST_VERSION,
            zone: Zone::Utc,
            catalog: oxysol_core::Catalog::STANDARD,
        },
        std::time::Instant::now(),
    );
    app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(5),
        undo_allowed: true,
    });
    let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap_or_else(|never| match never {});
    let draw = |app: &mut App, term: &mut Terminal<TestBackend>| {
        term.draw(|frame| app.draw(frame))
            .unwrap_or_else(|never| match never {});
        let buf = term.backend().buffer().clone();
        let text: Vec<String> = (0..buf.area.height)
            .map(|y| (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect())
            .collect();
        (buf, text)
    };

    app.handle(
        Input::Key(ratatui::crossterm::event::KeyEvent::new(
            KeyCode::Char('o'),
            KeyModifiers::NONE,
        )),
        std::time::Instant::now(),
    );
    assert!(matches!(
        app.modal(),
        Some(Modal::Quick(state)) if state.focus == AURA
    ));
    let (buf, lines) = draw(&mut app, &mut term);
    let theme = Theme::new(app.settings().theme, TRUE_COLOR.color);
    let muted = theme.color(Token::TextMuted);
    let surface = theme.color(Token::Surface);
    for label_key in [
        "settings.row.master",
        "settings.row.game_music",
        "settings.row.effects",
    ] {
        let needle = format!("{} .", t(label_key));
        let (col, row) = lines
            .iter()
            .enumerate()
            .find_map(|(r, line)| {
                let b = line.find(&needle)?;
                Some((
                    u16::try_from(line[..b].chars().count()).ok()?,
                    u16::try_from(r).ok()?,
                ))
            })
            .expect("sound row drawn");
        let cell = &buf[(col, row)];
        assert_eq!((cell.fg, cell.bg), (muted, surface), "{label_key}");
    }

    let (music_col, music_row) = lines
        .iter()
        .enumerate()
        .find_map(|(r, line)| {
            let b = line.find(&*t("settings.row.game_music"))?;
            Some((
                u16::try_from(line[..b].chars().count()).ok()?,
                u16::try_from(r).ok()?,
            ))
        })
        .expect("music row");
    storage.borrow_mut().settings = None;
    app.handle(
        Input::Mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: music_col,
            row: music_row,
            modifiers: KeyModifiers::NONE,
        }),
        std::time::Instant::now(),
    );
    assert!(matches!(
        app.modal(),
        Some(Modal::Quick(state)) if state.focus == MUSIC
    ));
    let (_, lines) = draw(&mut app, &mut term);
    let joined = lines.join("\n");
    assert!(joined.contains(&*t("settings.audio.no_device")), "{joined}");

    app.handle(
        Input::Key(ratatui::crossterm::event::KeyEvent::new(
            KeyCode::Enter,
            KeyModifiers::NONE,
        )),
        std::time::Instant::now(),
    );
    app.handle(
        Input::Key(ratatui::crossterm::event::KeyEvent::new(
            KeyCode::Up,
            KeyModifiers::NONE,
        )),
        std::time::Instant::now(),
    );
    assert!(matches!(
        app.modal(),
        Some(Modal::Quick(state)) if state.focus == SOUND
    ));
    let (_, lines) = draw(&mut app, &mut term);
    let joined = lines.join("\n");
    assert!(joined.contains(&*t("settings.audio.no_device")), "{joined}");
    assert!(storage.borrow().settings.is_none());
}

#[test]
fn quick_options_fit_100_by_30_in_every_locale_and_interface_size_and_ascii_works() {
    for locale in Locale::offered() {
        set_locale(locale);
        let close = tf(
            "help.rules.close",
            &[("key", &primary_key(Nav::Back).unwrap_or_default())],
        );
        for size in InterfaceSize::ALL {
            let settings = Settings {
                locale,
                interface_size: size,
                ..music_off()
            };
            let mut h = game(settings, (100, 30));
            open(&mut h);
            let lines = h.lines();
            assert!(lines.len() <= 30, "{locale:?} {size:?}");
            assert!(
                lines.iter().all(|line| line.chars().count() <= 100),
                "{locale:?} {size:?}"
            );
            let text = lines.join("\n");
            for word in t("board.options.sound_desc").split_whitespace() {
                assert!(text.contains(word), "{locale:?} {size:?}: {word}");
            }
            assert!(
                text.contains(&*t("settings.row.master")),
                "{locale:?} {size:?}"
            );
            assert!(
                text.contains(&*t("settings.row.game_music")),
                "{locale:?} {size:?}"
            );
            assert!(
                text.contains(&*t("settings.row.effects")),
                "{locale:?} {size:?}"
            );
            for aid in Aid::ALL {
                assert!(
                    text.contains(&*t(aid.label_key())),
                    "{locale:?} {size:?} {aid:?}"
                );
            }
            assert!(
                text.contains(&*t("board.options.note")),
                "{locale:?} {size:?}"
            );
            assert!(text.contains("]  70%"), "{locale:?} {size:?}");
            assert!(text.contains(&close), "{locale:?} {size:?}");
        }
    }
    set_locale(Locale::EnUs);
    let storage = MemoryStorage {
        settings: Some(Settings {
            audio: music_off().audio,
            ..Settings::for_caps(&PLAIN)
        }),
        ..MemoryStorage::default()
    };
    let mut ascii = Harness::with(storage, PLAIN, 100, 30);
    ascii.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(5),
        undo_allowed: true,
    });
    open(&mut ascii);
    let text = ascii.text();
    assert!(text.contains(":::::::::::::::::::::"), "{text}");
    assert!(text.is_ascii(), "{text}");
}
