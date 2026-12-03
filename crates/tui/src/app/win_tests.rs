use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use super::*;
use crate::audio::{Audio, AudioChannel, AudioSettings, AudioStatus, SoundCue};
use crate::celebration::CelebrationFrame;
use crate::clipboard::NullClipboard;
use crate::i18n::{Locale, set_locale, t};
use crate::input::Input;
use crate::screens::Effect;
use crate::settings::Settings;
use crate::solver::NullSolver;
use crate::storage::memory::MemoryStorage;
use crate::test_doubles::{SharedStorage, sound_styles};
use crate::test_support::{Harness, TRUE_COLOR};
use crate::theme::UserTheme;

static TEST_FRAMES: [CelebrationFrame; 4] = [
    CelebrationFrame {
        unicode: &["WIN_FRAME_0"],
        ascii: &["WIN_FRAME_0"],
    },
    CelebrationFrame {
        unicode: &["WIN_FRAME_1"],
        ascii: &["WIN_FRAME_1"],
    },
    CelebrationFrame {
        unicode: &["WIN_FRAME_2"],
        ascii: &["WIN_FRAME_2"],
    },
    CelebrationFrame {
        unicode: &["WIN_FRAME_3"],
        ascii: &["WIN_FRAME_3"],
    },
];

#[derive(Default)]
struct SpyState {
    played: Vec<SoundCue>,
    stopped: Vec<AudioChannel>,
    configured: Vec<AudioSettings>,
}

struct SpyAudio {
    status: AudioStatus,
    state: Rc<RefCell<SpyState>>,
}

impl Audio for SpyAudio {
    fn status(&self) -> AudioStatus {
        self.status
    }

    fn configure(&mut self, settings: &AudioSettings) {
        self.state.borrow_mut().configured.push(settings.clone());
    }

    fn play(&mut self, cue: SoundCue) {
        self.state.borrow_mut().played.push(cue);
    }

    fn stop(&mut self, channel: AudioChannel) {
        self.state.borrow_mut().stopped.push(channel);
    }
}

fn setup_app(
    settings: Settings,
    status: AudioStatus,
) -> (
    App,
    Rc<RefCell<MemoryStorage>>,
    Rc<RefCell<SpyState>>,
    Instant,
) {
    set_locale(Locale::EnUs);
    let mut memory = MemoryStorage::new();
    memory.settings = Some(settings);
    let storage = Rc::new(RefCell::new(memory));
    let spy = Rc::new(RefCell::new(SpyState::default()));
    let app = App::new(Deps {
        storage: Box::new(SharedStorage(Rc::clone(&storage))),
        audio: Box::new(SpyAudio {
            status,
            state: Rc::clone(&spy),
        }),
        clipboard: Box::new(NullClipboard),
        caps: TRUE_COLOR,
        seeds: Box::new(|| 1),
        celebration_seed: 0,
        start_seed: None,
        sound_styles: sound_styles(),
        user_theme: UserTheme::Missing,
        solver: Box::new(NullSolver::default()),
        display: DisplayDeps::none(),
        version: "0.6.0-test",
        zone: Zone::Utc,
    });
    (app, storage, spy, Instant::now())
}

fn draw_app(app: &mut App) -> (ratatui::buffer::Buffer, String) {
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).expect("terminal");
    terminal.draw(|frame| app.draw(frame)).expect("draw");
    let buf = terminal.backend().buffer().clone();
    let text = (0..30)
        .map(|y| (0..100).map(|x| buf[(x, y)].symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    (buf, text)
}

fn press(app: &mut App, now: Instant, code: KeyCode) {
    app.handle(Input::Key(KeyEvent::new(code, KeyModifiers::NONE)), now);
}

fn type_ch(app: &mut App, now: Instant, ch: char) {
    let mods = if ch.is_ascii_uppercase() {
        KeyModifiers::SHIFT
    } else {
        KeyModifiers::NONE
    };
    app.handle(Input::Key(KeyEvent::new(KeyCode::Char(ch), mods)), now);
}

fn click(app: &mut App, now: Instant, x: u16, y: u16) {
    app.handle(
        Input::Mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: x,
            row: y,
            modifiers: KeyModifiers::NONE,
        }),
        now,
    );
    app.handle(
        Input::Mouse(MouseEvent {
            kind: MouseEventKind::Up(MouseButton::Left),
            column: x,
            row: y,
            modifiers: KeyModifiers::NONE,
        }),
        now,
    );
}

fn find_in(text: &str, needle: &str) -> (u16, u16) {
    for (y, line) in text.lines().enumerate() {
        if let Some(byte) = line.find(needle) {
            let x = line[..byte].chars().count();
            return (u16::try_from(x).expect("x"), u16::try_from(y).expect("y"));
        }
    }
    panic!("could not find {needle:?} in:\n{text}");
}

#[test]
fn playback_advances_on_200ms_ticks_and_stops_changing_once_finished() {
    let (mut app, _, _, mut now) = setup_app(Settings::default(), AudioStatus::Ready);
    app.set_celebration_frames(Some(&TEST_FRAMES));
    app.handle(Input::Resize(100, 30), now);
    app.apply(Effect::Open(Modal::win()));

    let (buf0, text0) = draw_app(&mut app);
    assert!(text0.contains("WIN_FRAME_0"));
    assert!(text0.contains("Skip [Esc]"));
    assert!(text0.contains("You won"));

    now += Duration::from_millis(100);
    app.handle(Input::Tick, now);
    let (buf_mid, _) = draw_app(&mut app);
    assert_eq!(buf0, buf_mid);

    now += Duration::from_millis(100);
    app.handle(Input::Tick, now);
    let (_, text1) = draw_app(&mut app);
    assert!(text1.contains("WIN_FRAME_1"));

    now += Duration::from_millis(200);
    app.handle(Input::Tick, now);
    let (_, text2) = draw_app(&mut app);
    assert!(text2.contains("WIN_FRAME_2"));

    now += Duration::from_millis(200);
    app.handle(Input::Tick, now);
    let (buf_done, text_done) = draw_app(&mut app);
    assert!(text_done.contains("WIN_FRAME_3"));
    assert!(!text_done.contains("Skip [Esc]"));
    assert!(text_done.contains("Esc: close"));

    now += Duration::from_secs(2);
    app.handle(Input::Tick, now);
    let (buf_later, _) = draw_app(&mut app);
    assert_eq!(buf_done, buf_later);
}

#[test]
fn skip_by_esc_and_mouse_stops_animation_and_win_sound_then_second_esc_closes() {
    let (mut app, _, spy, now) = setup_app(Settings::default(), AudioStatus::Ready);
    app.set_celebration_frames(Some(&TEST_FRAMES));
    app.handle(Input::Resize(100, 30), now);
    app.apply(Effect::Open(Modal::win()));

    press(&mut app, now, KeyCode::Esc);
    assert!(matches!(app.modal(), Some(Modal::Win { .. })));
    assert_eq!(spy.borrow().stopped, vec![AudioChannel::Win]);
    let (_, text) = draw_app(&mut app);
    assert!(text.contains("WIN_FRAME_3"));
    assert!(!text.contains("Skip [Esc]"));

    press(&mut app, now, KeyCode::Esc);
    assert!(app.modal().is_none());
    assert_eq!(
        spy.borrow().stopped,
        vec![AudioChannel::Win, AudioChannel::Win]
    );

    app.apply(Effect::Open(Modal::win()));
    let (_, text) = draw_app(&mut app);
    let (x, y) = find_in(&text, "Skip [Esc]");
    click(&mut app, now, x, y);
    assert!(matches!(app.modal(), Some(Modal::Win { .. })));
    let (_, after) = draw_app(&mut app);
    assert!(after.contains("WIN_FRAME_3"));
    assert!(!after.contains("Skip [Esc]"));
}

#[test]
fn reduced_motion_opens_on_static_frame_and_still_plays_win_sound() {
    let settings = Settings {
        reduced_motion: true,
        ..Settings::default()
    };
    let (mut app, _, spy, now) = setup_app(settings, AudioStatus::Ready);
    app.set_celebration_frames(Some(&TEST_FRAMES));
    app.handle(Input::Resize(100, 30), now);
    app.apply(Effect::Open(Modal::win()));

    let (_, text) = draw_app(&mut app);
    assert!(text.contains("WIN_FRAME_3"));
    assert!(!text.contains("Skip [Esc]"));
    assert!(
        spy.borrow()
            .played
            .iter()
            .any(|c| c.channel() == AudioChannel::Win)
    );

    press(&mut app, now, KeyCode::Esc);
    assert!(app.modal().is_none());
}

#[test]
fn reduced_motion_returns_after_interface_size_on_screen_tab_and_persists() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 100, 30);
    set_locale(Locale::EnUs);
    h.app.apply(Effect::Goto(Screen::Settings));
    let (tab_x, tab_y) = h.find(&t("settings.tab.screen")).expect("screen tab");
    h.click(tab_x, tab_y);
    let text = h.text();
    let iface_y = find_in(&text, "Interface size").1;
    let rm_y = find_in(&text, "Reduced motion").1;
    assert_eq!(rm_y, iface_y + 1);
    for _ in 0..20 {
        if h.text().contains("► Reduced motion") {
            break;
        }
        h.press(KeyCode::Down);
    }
    assert!(h.text().contains("► Reduced motion"), "{}", h.text());
    h.press(KeyCode::Enter);
    assert!(h.app.settings().reduced_motion);
    assert!(
        h.storage
            .borrow()
            .settings
            .as_ref()
            .is_some_and(|s| s.reduced_motion)
    );
}

#[test]
fn win_sound_controls_update_audio_and_settings_by_key_and_mouse() {
    let (mut app, storage, spy, now) = setup_app(Settings::default(), AudioStatus::Ready);
    app.set_celebration_frames(Some(&TEST_FRAMES));
    app.handle(Input::Resize(100, 30), now);
    app.apply(Effect::Open(Modal::win()));
    let initial_win = app.settings().audio.win;

    type_ch(&mut app, now, 'x');
    assert_eq!(spy.borrow().stopped, vec![AudioChannel::Win]);
    assert_eq!(app.settings().audio.win, initial_win);

    type_ch(&mut app, now, '-');
    assert_eq!(app.settings().audio.win.level, initial_win.level - 5);
    assert_eq!(
        storage
            .borrow()
            .settings
            .as_ref()
            .map(|s| s.audio.win.level),
        Some(initial_win.level - 5)
    );
    type_ch(&mut app, now, '+');
    assert_eq!(app.settings().audio.win.level, initial_win.level);

    type_ch(&mut app, now, 'X');
    assert!(!app.settings().audio.win.enabled);
    assert!(
        spy.borrow()
            .configured
            .last()
            .is_some_and(|a| !a.audio.win.enabled)
    );
    type_ch(&mut app, now, 'X');
    assert!(app.settings().audio.win.enabled);
    assert!(
        spy.borrow()
            .configured
            .last()
            .is_some_and(|a| a.audio.win.enabled)
    );

    for _ in 0..10 {
        if draw_app(&mut app).1.contains("► Win effects") {
            break;
        }
        press(&mut app, now, KeyCode::Tab);
    }
    assert!(draw_app(&mut app).1.contains("► Win effects"));
    press(&mut app, now, KeyCode::Left);
    assert_eq!(app.settings().audio.win.level, initial_win.level - 5);
    press(&mut app, now, KeyCode::Right);
    assert_eq!(app.settings().audio.win.level, initial_win.level);
    press(&mut app, now, KeyCode::Home);
    assert_eq!(app.settings().audio.win.level, 0);
    press(&mut app, now, KeyCode::End);
    assert_eq!(app.settings().audio.win.level, 100);

    let (_, text) = draw_app(&mut app);
    let mute_pos = find_in(&text, "Mute always [Shift+X]");
    click(&mut app, now, mute_pos.0, mute_pos.1);
    assert!(!app.settings().audio.win.enabled);

    type_ch(&mut app, now, 'X');
    assert!(app.settings().audio.win.enabled);
    let (_, text) = draw_app(&mut app);
    let (_, row_y) = find_in(&text, "Win effects");
    let line = text.lines().nth(usize::from(row_y)).expect("slider line");
    let left_col =
        u16::try_from(line[..line.find('[').expect("track")].chars().count()).expect("x");
    click(&mut app, now, left_col + 1, row_y);
    assert_eq!(app.settings().audio.win.level, 0);
    app.handle(
        Input::Mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: left_col + 2,
            row: row_y,
            modifiers: KeyModifiers::NONE,
        }),
        now,
    );
    app.handle(
        Input::Mouse(MouseEvent {
            kind: MouseEventKind::Drag(MouseButton::Left),
            column: left_col + 6,
            row: row_y,
            modifiers: KeyModifiers::NONE,
        }),
        now,
    );
    app.handle(
        Input::Mouse(MouseEvent {
            kind: MouseEventKind::Up(MouseButton::Left),
            column: left_col + 6,
            row: row_y,
            modifiers: KeyModifiers::NONE,
        }),
        now,
    );
    assert_eq!(app.settings().audio.win.level, 25);
}

#[test]
fn clicking_mute_now_stops_win_sound_without_changing_settings() {
    let (mut app, storage, spy, now) = setup_app(Settings::default(), AudioStatus::Ready);
    app.set_celebration_frames(Some(&TEST_FRAMES));
    app.handle(Input::Resize(100, 30), now);
    app.apply(Effect::Open(Modal::win()));
    let before = app.settings().audio.win;

    let (_, text) = draw_app(&mut app);
    let (x, y) = find_in(&text, "Mute now [x]");
    click(&mut app, now, x, y);
    assert_eq!(spy.borrow().stopped, vec![AudioChannel::Win]);
    assert_eq!(app.settings().audio.win, before);
    assert!(
        storage
            .borrow()
            .settings
            .as_ref()
            .is_none_or(|s| s.audio.win == before)
    );
    let (_, after) = draw_app(&mut app);
    assert!(after.contains("Muted now"));
    assert!(!after.contains("x: mute now"));
}

#[test]
fn unavailable_audio_shows_reason_and_ignores_sound_shortcuts() {
    let (mut app, _, _, now) = setup_app(Settings::default(), AudioStatus::NoDevice);
    app.handle(Input::Resize(100, 30), now);
    app.apply(Effect::Open(Modal::win()));
    let before = app.settings().audio.win;

    let (_, text) = draw_app(&mut app);
    let collapsed = text
        .replace(['║', '╚', '╝', '╔', '╗'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let expected = t("settings.audio.no_device")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(collapsed.contains(&expected), "{collapsed}");
    type_ch(&mut app, now, 'X');
    type_ch(&mut app, now, '+');
    assert_eq!(app.settings().audio.win, before);
}
