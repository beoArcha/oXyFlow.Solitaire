use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use super::*;
use crate::audio::{Audio, AudioChannel, AudioSettings, AudioStatus, SoundCue};
use crate::celebration::CelebrationFrame;
use crate::clipboard::NullClipboard;
use crate::dialog::DialogRequest;
use crate::effect::Effect;
use crate::export::NullExporter;
use crate::i18n::{Locale, set_locale, t};
use crate::input::Input;
use crate::settings::Settings;
use crate::solver::NullSolver;
use crate::storage::memory::MemoryStorage;
use crate::test_doubles::{SharedStorage, sound_styles};
use crate::test_support::TRUE_COLOR;
use crate::theme::UserTheme;
use crate::widgets::overlay::WinState;

const STATIC_FRAME: CelebrationFrame = CelebrationFrame {
    unicode: &["WIN"],
    ascii: &["WIN"],
};
static ONE_FRAME: [CelebrationFrame; 1] = [STATIC_FRAME];

struct StatusAudio {
    status: Rc<Cell<AudioStatus>>,
    stopped: Rc<RefCell<Vec<AudioChannel>>>,
}

impl Audio for StatusAudio {
    fn status(&self) -> AudioStatus {
        self.status.get()
    }
    fn configure(&mut self, _: &AudioSettings) {}
    fn play(&mut self, _: SoundCue) {}
    fn stop(&mut self, channel: AudioChannel) {
        self.stopped.borrow_mut().push(channel);
    }
}

type StatusApp = (
    App,
    Rc<RefCell<MemoryStorage>>,
    Rc<Cell<AudioStatus>>,
    Rc<RefCell<Vec<AudioChannel>>>,
    Instant,
);

fn setup(initial: AudioStatus) -> StatusApp {
    set_locale(Locale::EnUs);
    let mut memory = MemoryStorage::new();
    memory.settings = Some(Settings::default());
    let storage = Rc::new(RefCell::new(memory));
    let status = Rc::new(Cell::new(initial));
    let stopped = Rc::new(RefCell::new(Vec::new()));
    let app = App::new(
        Deps {
            storage: Box::new(SharedStorage(Rc::clone(&storage))),
            audio: Box::new(StatusAudio {
                status: Rc::clone(&status),
                stopped: Rc::clone(&stopped),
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
    (app, storage, status, stopped, Instant::now())
}

fn open_win(app: &mut App, now: Instant, status: AudioStatus) {
    app.handle(Input::Resize(100, 30), now);
    app.apply(Effect::Open(DialogRequest::Win));
    let next = WinState::open(&ONE_FRAME, now, app.settings(), status);
    if let Some(Modal::Win(dialog)) = &mut app.overlays.modal {
        dialog.win = next;
    }
}

fn draw_text(app: &mut App) -> String {
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).expect("terminal");
    terminal.draw(|frame| app.draw(frame)).expect("draw");
    let buf = terminal.backend().buffer();
    (0..30)
        .map(|y| (0..100).map(|x| buf[(x, y)].symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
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
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        app.handle(
            Input::Mouse(MouseEvent {
                kind,
                column: x,
                row: y,
                modifiers: KeyModifiers::NONE,
            }),
            now,
        );
    }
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

fn focus_needle(app: &mut App, now: Instant, needle: &str) -> bool {
    for _ in 0..8 {
        if draw_text(app).contains(needle) {
            return true;
        }
        press(app, now, KeyCode::Tab);
    }
    false
}

fn collapsed_text(text: &str) -> String {
    text.replace(['║', '╚', '╝', '╔', '╗'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn device_lost_while_sound_control_focused_moves_focus_to_new_game_and_shows_reason() {
    let (mut app, _, status, _, now) = setup(AudioStatus::Ready);
    open_win(&mut app, now, AudioStatus::Ready);
    assert!(focus_needle(&mut app, now, "► Win music"));

    status.set(AudioStatus::NoDevice);
    app.handle(Input::Tick, now);

    let text = draw_text(&mut app);
    assert!(text.contains("► New game ◄"), "{text}");
    let expected = collapsed_text(&t("settings.audio.no_device"));
    assert!(collapsed_text(&text).contains(&expected), "{text}");
    assert!(!focus_needle(&mut app, now, "► Win music"));
    assert!(!focus_needle(&mut app, now, "► Mute always"));
}

#[test]
fn device_coming_back_restores_slider_and_always_reachability() {
    let (mut app, _, status, _, now) = setup(AudioStatus::NoDevice);
    open_win(&mut app, now, AudioStatus::NoDevice);
    assert!(!focus_needle(&mut app, now, "► Win music"));

    status.set(AudioStatus::Ready);
    app.handle(Input::Tick, now);

    assert!(focus_needle(&mut app, now, "► Win music"));
    assert!(focus_needle(&mut app, now, "► Shift+X: Mute always ◄"));
    assert!(!focus_needle(&mut app, now, "► Mute now"));
    type_ch(&mut app, now, 'X');
    assert!(!app.settings().audio.win_music.enabled);
}

#[test]
fn switching_win_channel_off_on_slider_stops_audio_and_keeps_muted_now_on_re_enable() {
    let (mut app, _, _, stopped, now) = setup(AudioStatus::Ready);
    open_win(&mut app, now, AudioStatus::Ready);
    assert!(focus_needle(&mut app, now, "► Win music"));
    press(&mut app, now, KeyCode::Enter);
    assert!(!app.settings().audio.win_music.enabled);
    assert_eq!(*stopped.borrow(), vec![AudioChannel::WinMusic]);
    press(&mut app, now, KeyCode::Enter);
    assert!(app.settings().audio.win_music.enabled);
    let after = draw_text(&mut app);
    assert!(after.contains("Muted now") && !after.contains("x: Mute now"));

    let (mut app, _, _, stopped, now) = setup(AudioStatus::Ready);
    open_win(&mut app, now, AudioStatus::Ready);
    let (on_x, on_y) = find_in(&draw_text(&mut app), "On");
    click(&mut app, now, on_x, on_y);
    assert!(!app.settings().audio.win_music.enabled);
    assert_eq!(*stopped.borrow(), vec![AudioChannel::WinMusic]);
    click(&mut app, now, on_x, on_y);
    assert!(app.settings().audio.win_music.enabled);
    assert!(draw_text(&mut app).contains("Muted now"));
}

#[test]
fn unavailable_audio_and_mute_now_behave_as_specified() {
    let (mut app, storage, _, stopped, now) = setup(AudioStatus::Ready);
    open_win(&mut app, now, AudioStatus::Ready);
    let before = app.settings().audio.win_music;
    let (x, y) = find_in(&draw_text(&mut app), "x: Mute now");
    click(&mut app, now, x, y);
    assert_eq!(*stopped.borrow(), vec![AudioChannel::WinMusic]);
    assert_eq!(app.settings().audio.win_music, before);
    assert!(
        storage
            .borrow()
            .settings
            .as_ref()
            .is_none_or(|s| s.audio.win_music == before)
    );
    assert!(draw_text(&mut app).contains("Muted now"));

    let (mut app, _, _, _, now) = setup(AudioStatus::NoDevice);
    open_win(&mut app, now, AudioStatus::NoDevice);
    let expected = collapsed_text(&t("settings.audio.no_device"));
    assert!(collapsed_text(&draw_text(&mut app)).contains(&expected));
    type_ch(&mut app, now, 'X');
    type_ch(&mut app, now, '+');
    assert_eq!(app.settings().audio.win_music, before);
}
