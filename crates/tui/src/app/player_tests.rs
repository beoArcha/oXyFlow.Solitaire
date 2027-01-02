//! The player window: every action by key and by mouse, what plays, and every way a piece ends.

mod drawing;
mod following;
mod keys;
mod rows;
mod seek;
mod silence;
mod speed;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use super::{Modal, Screen};
use crate::audio::simulated::{SimulatedAudio, SimulatedSound};
use crate::audio::{AudioStatus, PieceInfo};
use crate::caps::TerminalCaps;
use crate::effect::Effect;
use crate::i18n::set_locale;
use crate::input::Input;
use crate::screens::settings::options::{Field, SoundField};
use crate::screens::settings::tabs::{Tab, tab_keys};
use crate::settings::Settings;
use crate::storage::memory::MemoryStorage;
use crate::test_doubles::sound_pieces;
use crate::test_support::{Harness, TRUE_COLOR, wheel};

const PLAYER: Field = Field::Sound(SoundField::Player);
/// The first and the second piece of the list and its last one.
const FIRST: &str = "calm_001";
const SECOND: &str = "calm_002";
const LAST: &str = "trumpets_2";
const SECOND_TITLE: &str = "Lifting Mist";
const LAST_TITLE: &str = "Royal Finish";
const FIRST_SECONDS: u64 = 96;

struct Player {
    h: Harness,
    sound: Rc<RefCell<SimulatedSound>>,
}

impl Player {
    fn open() -> Self {
        Self::open_with(Settings::default(), AudioStatus::Ready, sound_pieces())
    }

    fn open_with(settings: Settings, status: AudioStatus, pieces: Vec<PieceInfo>) -> Self {
        let mut player = Self::on_row(settings, TRUE_COLOR, status, pieces);
        player.h.press(KeyCode::Enter);
        assert!(player.is_open());
        player
    }

    /// The Sound tab with the focus on the row Player.
    fn on_row(
        settings: Settings,
        caps: TerminalCaps,
        status: AudioStatus,
        pieces: Vec<PieceInfo>,
    ) -> Self {
        set_locale(settings.locale);
        let storage = MemoryStorage {
            settings: Some(settings),
            ..MemoryStorage::new()
        };
        let mut h = Harness::with(storage, caps, 100, 30);
        let audio = SimulatedAudio::new(status, pieces);
        let sound = audio.sound();
        h.app.services.audio = Box::new(audio);
        h.app.apply(Effect::Goto(Screen::Settings));
        for _ in tab_keys(Tab::default().index(), Tab::Sound.index()) {
            h.press(KeyCode::Tab);
        }
        h.press(KeyCode::Up);
        let mut player = Self { h, sound };
        assert!(player.on_player_row());
        player.h.lines();
        player
    }

    fn is_open(&self) -> bool {
        matches!(self.h.app.overlays.modal, Some(Modal::Player(_)))
    }

    fn on_player_row(&mut self) -> bool {
        let place = Tab::Sound.fields().iter().position(|row| *row == PLAYER);
        Some(self.h.app.screens.settings.focus_place().1) == place
    }

    fn playing(&self) -> Option<String> {
        self.sound.borrow().playing.clone()
    }

    fn press(&mut self, code: KeyCode) {
        self.h.press(code);
    }

    fn back_tab(&mut self) {
        self.h.send(Input::Key(KeyEvent::new(
            KeyCode::BackTab,
            KeyModifiers::SHIFT,
        )));
    }

    fn click_text(&mut self, text: &str) {
        let (column, row) = self.h.find(text).expect("the text is drawn");
        self.h.click(column, row);
    }

    /// The drawn line of the piece with `title`.
    fn line_of(&mut self, title: &str) -> Option<String> {
        let lines = self.h.lines();
        lines.into_iter().find(|line| line.contains(title))
    }

    fn has_line(&mut self, text: &str) -> bool {
        self.h.text().contains(text)
    }
}

#[test]
fn the_row_player_is_the_last_of_the_sound_tab_and_only_it_opens_the_window() {
    assert_eq!(Tab::Sound.fields().last(), Some(&PLAYER));
    let mut settings = Settings::default();
    settings.audio.game_music.enabled = true;
    for downs in 1..Tab::Sound.fields().len() {
        let mut player = Player::on_row(
            settings.clone(),
            TRUE_COLOR,
            AudioStatus::Ready,
            sound_pieces(),
        );
        for _ in 0..downs {
            player.press(KeyCode::Down);
        }
        assert!(!player.on_player_row());
        player.press(KeyCode::Enter);
        assert!(!player.is_open());
    }
}

#[test]
fn a_click_on_the_row_opens_the_window_and_escape_returns_to_the_same_row() {
    let mut player = Player::on_row(
        Settings::default(),
        TRUE_COLOR,
        AudioStatus::Ready,
        sound_pieces(),
    );
    player.click_text("Open...");
    assert!(player.is_open());
    player.press(KeyCode::Esc);
    assert!(!player.is_open());
    assert_eq!(player.h.app.screen(), Screen::Settings);
    assert!(player.on_player_row());
}

#[test]
fn enter_plays_the_chosen_piece_and_up_and_down_play_the_neighbour_when_one_plays() {
    let mut player = Player::open();
    assert_eq!(player.playing(), None);
    player.press(KeyCode::Down);
    assert_eq!(player.playing(), None);
    assert!(
        player
            .line_of(SECOND_TITLE)
            .is_some_and(|line| line.contains('►'))
    );
    player.press(KeyCode::Enter);
    assert_eq!(player.playing().as_deref(), Some(SECOND));
    player.press(KeyCode::Up);
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    player.press(KeyCode::Enter);
    assert_eq!(player.playing().as_deref(), Some(FIRST));
}

#[test]
fn enter_on_the_piece_that_plays_starts_it_again() {
    let mut player = Player::open();
    player.press(KeyCode::Enter);
    player.h.advance(0);
    player.h.advance(30);
    assert!(player.has_line("0:30 / 1:36"));
    player.press(KeyCode::Enter);
    assert!(player.has_line("0:00 / 1:36"));
}

#[test]
fn home_end_and_the_page_keys_choose_and_stop_at_the_ends() {
    for (keys, piece, title) in [
        (&[KeyCode::End][..], LAST, LAST_TITLE),
        (&[KeyCode::Down], SECOND, SECOND_TITLE),
        (&[KeyCode::PageUp], FIRST, "Quiet Foundation"),
        (&[KeyCode::PageDown], LAST, LAST_TITLE),
        (&[KeyCode::Home, KeyCode::Up], FIRST, "Quiet Foundation"),
    ] {
        let mut player = Player::open();
        for key in keys {
            player.press(*key);
            assert_eq!(player.playing(), None, "{keys:?}");
        }
        assert!(
            player.line_of(title).is_some_and(|line| line.contains('►')),
            "{keys:?}: {title}"
        );
        player.press(KeyCode::Enter);
        assert_eq!(player.playing().as_deref(), Some(piece), "{keys:?}");
    }
}

#[test]
fn p_plays_the_chosen_piece_and_stops_whichever_plays() {
    let mut player = Player::open();
    player.press(KeyCode::Char('p'));
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    player.press(KeyCode::Down);
    player.press(KeyCode::Char('p'));
    assert_eq!(player.playing(), None);
    player.press(KeyCode::Char('p'));
    assert_eq!(player.playing().as_deref(), Some(SECOND));
}

#[test]
fn tab_walks_from_the_list_over_every_button_and_enter_presses_it() {
    let mut player = Player::open();
    player.press(KeyCode::Down);
    for _ in 0..6 {
        player.press(KeyCode::Tab);
    }
    player.press(KeyCode::Enter);
    assert_eq!(
        player.playing(),
        None,
        "Previous only moves the silent choice"
    );
    assert!(
        player
            .line_of("Quiet Foundation")
            .is_some_and(|line| line.contains('►'))
    );
    player.press(KeyCode::Tab);
    player.press(KeyCode::Enter);
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    player.press(KeyCode::Enter);
    assert_eq!(player.playing(), None);
    player.press(KeyCode::Enter);
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    player.press(KeyCode::Tab);
    player.press(KeyCode::Enter);
    assert_eq!(player.playing().as_deref(), Some(SECOND));
    player.press(KeyCode::Tab);
    player.press(KeyCode::Enter);
    assert!(!player.is_open());
}

#[test]
fn only_tab_and_shift_tab_move_the_focus() {
    let mut player = Player::open();
    player.press(KeyCode::Tab);
    assert!(player.line_of("► t: Sound style").is_some());
    for key in [
        KeyCode::Up,
        KeyCode::Down,
        KeyCode::Left,
        KeyCode::Right,
        KeyCode::Home,
        KeyCode::End,
        KeyCode::PageUp,
        KeyCode::PageDown,
    ] {
        player.press(key);
        assert!(player.line_of("► t: Sound style").is_some(), "{key:?}");
    }
    player.press(KeyCode::Tab);
    player.press(KeyCode::Tab);
    player.press(KeyCode::Tab);
    player.press(KeyCode::Tab);
    player.press(KeyCode::Tab);
    for key in [KeyCode::Left, KeyCode::Right, KeyCode::Up, KeyCode::Down] {
        player.press(key);
        assert!(player.line_of("► Up: Previous").is_some(), "{key:?}");
    }
    player.press(KeyCode::BackTab);
    player.press(KeyCode::BackTab);
    player.press(KeyCode::BackTab);
    player.press(KeyCode::BackTab);
    assert!(player.line_of("► Maximum volume").is_some());
}

#[test]
fn every_button_works_by_mouse() {
    let mut player = Player::open();
    player.click_text("p: Play");
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    player.click_text("Down: Next");
    assert_eq!(player.playing().as_deref(), Some(SECOND));
    player.click_text("Up: Previous");
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    player.click_text("p: Stop");
    assert_eq!(player.playing(), None);
    player.click_text("Down: Next");
    assert_eq!(player.playing(), None, "Next only moves the silent choice");
    assert!(
        player
            .line_of(SECOND_TITLE)
            .is_some_and(|line| line.contains('►'))
    );
    player.click_text("p: Play");
    assert_eq!(player.playing().as_deref(), Some(SECOND));
    player.click_text("Esc: Close");
    assert!(!player.is_open());
}

#[test]
fn previous_and_next_stop_at_the_ends_and_leave_what_plays() {
    let mut player = Player::open();
    player.press(KeyCode::Enter);
    player.click_text("Up: Previous");
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    let mut at_end = Player::open();
    at_end.press(KeyCode::End);
    at_end.press(KeyCode::Enter);
    assert_eq!(at_end.playing().as_deref(), Some(LAST));
    at_end.click_text("Down: Next");
    assert_eq!(at_end.playing().as_deref(), Some(LAST));
}

#[test]
fn a_click_on_a_piece_plays_it_and_one_beside_the_list_does_not() {
    let mut player = Player::open();
    player.click_text("Blue Tableau");
    assert_eq!(player.playing().as_deref(), Some("jazz_001"));
    player.click_text("Where it plays");
    player.click_text("Playing:");
    assert_eq!(player.playing().as_deref(), Some("jazz_001"));
    assert!(player.is_open());
}

#[test]
fn the_wheel_scrolls_a_long_list_without_choosing() {
    let mut player = Player::open_with(Settings::default(), AudioStatus::Ready, many_pieces());
    assert!(player.line_of("Piece 00").is_some());
    let (column, row) = player.h.find("Piece 05").expect("drawn");
    wheel(&mut player.h, MouseEventKind::ScrollDown, column, row);
    assert_eq!(player.line_of("Piece 00"), None);
    player.h.click(column, row);
    assert_eq!(player.playing().as_deref(), Some("piece_08"));
    wheel(&mut player.h, MouseEventKind::ScrollUp, column, row);
    wheel(&mut player.h, MouseEventKind::ScrollUp, column, row);
    assert!(player.line_of("Piece 00").is_some());
    assert_eq!(player.playing().as_deref(), Some("piece_08"));
}

#[test]
fn the_keys_scroll_a_long_list_to_the_chosen_piece() {
    let mut player = Player::open_with(Settings::default(), AudioStatus::Ready, many_pieces());
    assert_eq!(player.line_of("Piece 39"), None);
    player.press(KeyCode::End);
    assert!(player.line_of("Piece 39").is_some());
    assert_eq!(player.line_of("Piece 00"), None);
    player.h.resize(100, 31);
    player.press(KeyCode::End);
    player.h.resize(100, 30);
    assert!(player.line_of("Piece 39").is_some());
    player.press(KeyCode::Home);
    assert!(player.line_of("Piece 00").is_some());
}

#[test]
fn a_piece_plays_to_its_end_and_the_window_stays_open() {
    let mut player = Player::open();
    player.press(KeyCode::Enter);
    player.h.advance(0);
    player.h.advance(FIRST_SECONDS - 1);
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    assert!(player.has_line("Playing: Quiet Foundation (Calm)   1:35 / 1:36"));
    player.h.advance(1);
    assert_eq!(player.playing().as_deref(), Some(SECOND));
    assert!(player.is_open());
}

#[test]
fn closing_stops_the_piece_and_gives_the_music_back() {
    for close in [KeyCode::Esc, KeyCode::Enter] {
        let mut player = Player::open();
        assert!(player.sound.borrow().music_held);
        player.press(KeyCode::Enter);
        assert!(player.playing().is_some());
        player.press(KeyCode::Char('p'));
        assert!(player.sound.borrow().music_held, "Stop means silence");
        player.press(KeyCode::Char('p'));
        if close == KeyCode::Enter {
            player.back_tab();
        }
        player.press(close);
        assert!(!player.is_open());
        assert_eq!(player.playing(), None);
        assert!(!player.sound.borrow().music_held);
    }
}

fn many_pieces() -> Vec<PieceInfo> {
    (0..40)
        .map(|index| PieceInfo {
            id: format!("piece_{index:02}"),
            title: format!("Piece {index:02}"),
            tags: ["music", "in-game", "jazz"].map(str::to_owned).to_vec(),
            length: Duration::from_secs(60),
        })
        .collect()
}
