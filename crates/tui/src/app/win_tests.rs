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
use crate::celebration::{self, CelebrationFrame, CelebrationId, Pace};
use crate::clipboard::NullClipboard;
use crate::clock::INTERFACE_TICK;
use crate::dialog::DialogRequest;
use crate::effect::Effect;
use crate::export::NullExporter;
use crate::i18n::{Locale, set_locale, t};
use crate::input::Input;
use crate::settings::Settings;
use crate::solver::NullSolver;
use crate::storage::memory::MemoryStorage;
use crate::test_doubles::{SharedStorage, sound_styles};
use crate::test_support::{Harness, TRUE_COLOR};
use crate::theme::UserTheme;
use crate::widgets::overlay::WinState;

const F0: CelebrationFrame = CelebrationFrame {
    unicode: &["WIN_FRAME_0"],
    ascii: &["WIN_FRAME_0"],
};
const F1: CelebrationFrame = CelebrationFrame {
    unicode: &["WIN_FRAME_1"],
    ascii: &["WIN_FRAME_1"],
};
const F2: CelebrationFrame = CelebrationFrame {
    unicode: &["WIN_FRAME_2"],
    ascii: &["WIN_FRAME_2"],
};
const F3: CelebrationFrame = CelebrationFrame {
    unicode: &["WIN_FRAME_3"],
    ascii: &["WIN_FRAME_3"],
};
static TEST_FRAMES: [CelebrationFrame; 4] = [F0, F1, F2, F3];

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

type WinApp = (
    App,
    Rc<RefCell<MemoryStorage>>,
    Rc<RefCell<SpyState>>,
    Instant,
);

fn setup_app(settings: Settings, status: AudioStatus) -> WinApp {
    set_locale(Locale::EnUs);
    let mut memory = MemoryStorage::new();
    memory.settings = Some(settings);
    let storage = Rc::new(RefCell::new(memory));
    let spy = Rc::new(RefCell::new(SpyState::default()));
    let app = App::new(
        Deps {
            storage: Box::new(SharedStorage(Rc::clone(&storage))),
            audio: Box::new(SpyAudio {
                status,
                state: Rc::clone(&spy),
            }),
            clipboard: Box::new(NullClipboard),
            exporter: Box::new(NullExporter),
            caps: TRUE_COLOR,
            seeds: Box::new(|| 1),
            unix_ms: Box::new(|| 0),
            seasons_follow_date: false,
            celebration_seed: 0,
            start_seed: None,
            start_game: None,
            start_locale: None,
            start_ascii: false,
            sound_styles: sound_styles(),
            user_theme: UserTheme::Missing,
            solver: Box::new(NullSolver::default()),
            display: DisplayDeps::none(),
            version: "0.6.0-test",
            zone: Zone::Utc,
            catalog: oxysol_core::Catalog::STANDARD,
        },
        Instant::now(),
    );
    (app, storage, spy, Instant::now())
}

fn open_win(app: &mut App, now: Instant, status: AudioStatus, frames: &'static [CelebrationFrame]) {
    app.handle(Input::Resize(100, 30), now);
    app.apply(Effect::Goto(Screen::Board));
    app.apply(Effect::Open(DialogRequest::Win));
    let next = WinState::open(frames, now, app.settings(), status);
    if let Some(Modal::Win(dialog)) = &mut app.overlays.modal {
        dialog.win = next;
    }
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

fn mouse(app: &mut App, now: Instant, kind: MouseEventKind, x: u16, y: u16) {
    let ev = MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    };
    app.handle(Input::Mouse(ev), now);
}

fn click(app: &mut App, now: Instant, x: u16, y: u16) {
    mouse(app, now, MouseEventKind::Down(MouseButton::Left), x, y);
    mouse(app, now, MouseEventKind::Up(MouseButton::Left), x, y);
}

fn find_in(text: &str, needle: &str) -> (u16, u16) {
    for (y, line) in text.lines().enumerate() {
        if let Some(byte) = line.find(needle) {
            return (
                u16::try_from(line[..byte].chars().count()).expect("x"),
                u16::try_from(y).expect("y"),
            );
        }
    }
    panic!("could not find {needle:?} in:\n{text}");
}

fn focus_slider(app: &mut App, now: Instant) {
    for _ in 0..10 {
        if draw_app(app).1.contains("► Win music") {
            return;
        }
        press(app, now, KeyCode::Tab);
    }
    panic!("slider did not receive focus");
}

#[test]
fn playback_advances_on_200ms_ticks_and_stops_changing_once_finished() {
    let (mut app, _, _, mut now) = setup_app(Settings::default(), AudioStatus::Ready);
    open_win(&mut app, now, AudioStatus::Ready, &TEST_FRAMES);
    let (buf0, text0) = draw_app(&mut app);
    assert!(
        text0.contains("WIN_FRAME_0") && text0.contains("Esc: Skip") && text0.contains("You won")
    );

    now += Duration::from_millis(100);
    app.handle(Input::Tick, now);
    assert_eq!(buf0, draw_app(&mut app).0);

    for expected in ["WIN_FRAME_1", "WIN_FRAME_2"] {
        now += Duration::from_millis(200);
        app.handle(Input::Tick, now);
        assert!(draw_app(&mut app).1.contains(expected));
    }
    now += Duration::from_millis(200);
    app.handle(Input::Tick, now);
    let (buf_done, text_done) = draw_app(&mut app);
    assert!(
        text_done.contains("WIN_FRAME_3")
            && !text_done.contains("Esc: Skip")
            && text_done.contains("Esc: Close")
    );

    now += Duration::from_secs(2);
    app.handle(Input::Tick, now);
    assert_eq!(buf_done, draw_app(&mut app).0);
}

#[test]
fn skip_by_esc_and_mouse_stops_animation_and_win_sound_then_second_esc_closes() {
    let (mut app, _, spy, now) = setup_app(Settings::default(), AudioStatus::Ready);
    open_win(&mut app, now, AudioStatus::Ready, &TEST_FRAMES);
    press(&mut app, now, KeyCode::Esc);
    assert!(matches!(app.modal(), Some(Modal::Win { .. })));
    assert_eq!(spy.borrow().stopped, vec![AudioChannel::WinMusic]);
    let text = draw_app(&mut app).1;
    assert!(text.contains("WIN_FRAME_3") && !text.contains("Esc: Skip"));

    press(&mut app, now, KeyCode::Esc);
    assert!(app.modal().is_none());
    assert_eq!(spy.borrow().stopped.len(), 2);

    open_win(&mut app, now, AudioStatus::Ready, &TEST_FRAMES);
    let text = draw_app(&mut app).1;
    let (x, y) = find_in(&text, "Esc: Skip");
    click(&mut app, now, x, y);
    assert!(matches!(app.modal(), Some(Modal::Win { .. })));
    let after = draw_app(&mut app).1;
    assert!(after.contains("WIN_FRAME_3") && !after.contains("Esc: Skip"));
}

#[test]
fn reduced_motion_opens_on_static_frame_and_returns_after_interface_size() {
    let settings = Settings {
        reduced_motion: true,
        ..Settings::default()
    };
    let (mut app, _, spy, now) = setup_app(settings, AudioStatus::Ready);
    open_win(&mut app, now, AudioStatus::Ready, &TEST_FRAMES);
    let text = draw_app(&mut app).1;
    assert!(text.contains("WIN_FRAME_3") && !text.contains("Esc: Skip"));
    assert!(
        spy.borrow()
            .played
            .iter()
            .any(|c| c.channel() == AudioChannel::WinMusic)
    );
    press(&mut app, now, KeyCode::Esc);
    assert!(app.modal().is_none());

    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 100, 30);
    set_locale(Locale::EnUs);
    h.app.apply(Effect::Goto(Screen::Settings));
    let (tab_x, tab_y) = h.find(&t("settings.tab.display")).expect("screen tab");
    h.click(tab_x, tab_y);
    let text = h.text();
    assert_eq!(
        find_in(&text, "Reduced motion").1,
        find_in(&text, "Interface size").1 + 1
    );
    for _ in 0..20 {
        if h.text().contains("► Reduced motion") {
            break;
        }
        h.press(KeyCode::Down);
    }
    assert!(h.text().contains("► Reduced motion"));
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
    open_win(&mut app, now, AudioStatus::Ready, &TEST_FRAMES);
    let initial = app.settings().audio.win_music;

    type_ch(&mut app, now, '-');
    assert_eq!(app.settings().audio.win_music.level, initial.level - 5);
    assert_eq!(
        storage
            .borrow()
            .settings
            .as_ref()
            .map(|s| s.audio.win_music.level),
        Some(initial.level - 5)
    );
    type_ch(&mut app, now, '+');
    assert_eq!(app.settings().audio.win_music.level, initial.level);

    type_ch(&mut app, now, 'X');
    assert!(!app.settings().audio.win_music.enabled);
    assert_eq!(spy.borrow().stopped, vec![AudioChannel::WinMusic]);
    type_ch(&mut app, now, 'X');
    assert!(app.settings().audio.win_music.enabled);

    focus_slider(&mut app, now);
    press(&mut app, now, KeyCode::Left);
    assert_eq!(app.settings().audio.win_music.level, initial.level - 5);
    press(&mut app, now, KeyCode::Home);
    assert_eq!(app.settings().audio.win_music.level, 0);
    press(&mut app, now, KeyCode::End);
    assert_eq!(app.settings().audio.win_music.level, 100);

    let text = draw_app(&mut app).1;
    let (_, row_y) = find_in(&text, "Win music");
    let line = text.lines().nth(usize::from(row_y)).expect("slider line");
    let left = u16::try_from(line[..line.find('[').expect("track")].chars().count()).expect("x");
    click(&mut app, now, left + 1, row_y);
    assert_eq!(app.settings().audio.win_music.level, 0);
    for (kind, col) in [
        (MouseEventKind::Down(MouseButton::Left), left + 2),
        (MouseEventKind::Drag(MouseButton::Left), left + 6),
        (MouseEventKind::Up(MouseButton::Left), left + 6),
    ] {
        mouse(&mut app, now, kind, col, row_y);
    }
    assert_eq!(app.settings().audio.win_music.level, 25);
}

#[test]
fn the_loop_waits_only_until_the_next_picture_of_a_win_that_follows_its_music() {
    const LATE: Duration = Duration::from_millis(50);
    let (mut app, _, _, now) = setup_app(Settings::default(), AudioStatus::Ready);
    assert_eq!(app.wait_for_input(now), INTERFACE_TICK);

    let spec = celebration::spec(CelebrationId::StreetLight);
    open_win(&mut app, now, AudioStatus::Ready, spec.frames);
    assert_eq!(app.wait_for_input(now), INTERFACE_TICK);

    if let Some(Modal::Win(dialog)) = &mut app.overlays.modal {
        dialog.win = dialog.win.clone().at_pace(spec.pace);
    }
    assert_eq!(app.wait_for_input(now), INTERFACE_TICK);
    let Pace::Music { starts, length } = spec.pace else {
        panic!("the win follows its music");
    };
    assert_eq!(app.wait_for_input(now + starts[1] - LATE), LATE);
    app.handle(Input::Tick, now + starts[1]);
    let frame = |app: &App| match &app.overlays.modal {
        Some(Modal::Win(dialog)) => (dialog.win.frame, dialog.win.anim_done),
        _ => panic!("the win is open"),
    };
    assert_eq!(frame(&app), (1, false));
    app.handle(Input::Tick, now + length);
    assert_eq!(frame(&app), (spec.static_index(), true));
    assert_eq!(app.wait_for_input(now + length), INTERFACE_TICK);
}
