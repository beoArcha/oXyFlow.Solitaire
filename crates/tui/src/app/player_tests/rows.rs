//! The rows Timbre and Sound: by key and by mouse, saved, and heard without a restart.

use super::*;
use crate::audio::ChannelSettings;
use crate::i18n::t;

const TIMBRE_DEFAULT: &str = "default";
const TIMBRE_RETRO: &str = "retro";

impl Player {
    fn saved(&self) -> Settings {
        let storage = self.h.storage.borrow();
        storage.settings.clone().expect("saved settings")
    }

    fn sound_value(&self) -> ChannelSettings {
        let settings = self.saved();
        assert_eq!(settings.audio, self.h.app.settings().audio);
        settings.audio.sound()
    }

    fn timbre(&self) -> String {
        let style = self.saved().sound_style;
        assert_eq!(style, self.h.app.settings().sound_style);
        style
    }

    fn line_index(&mut self, text: &str) -> usize {
        let lines = self.h.lines();
        lines
            .iter()
            .position(|line| line.contains(text))
            .expect("the line is drawn")
    }

    /// The line of the Maximum volume row; `settings.row.master` distinguishes it from the tab.
    fn sound_line(&mut self) -> usize {
        let label = t("settings.row.master");
        let lines = self.h.lines();
        lines
            .iter()
            .position(|line| line.contains(&*label) && line.contains('%'))
            .expect("the row is drawn")
    }

    /// Where the sign `glyph` stands on the line of the row Sound.
    fn on_sound_line(&mut self, glyph: char) -> (u16, u16) {
        let row = self.sound_line();
        let line = self.h.lines().swap_remove(row);
        let column = line.chars().position(|c| c == glyph).expect("drawn");
        (column as u16, row as u16)
    }
}

#[test]
fn the_rows_stand_between_the_list_and_the_line_of_what_plays() {
    let mut player = Player::open();
    let last_shown = player.line_index("Blue Tableau");
    let timbre = player.line_index(&format!("t: {}", t("settings.row.sound_style")));
    let sound = player.sound_line();
    let status = player.line_index("Nothing is playing.");
    assert!(last_shown < timbre && timbre + 1 == sound && sound < status);
}

#[test]
fn tab_reaches_both_rows_and_their_keys_change_and_save_the_settings() {
    let mut player = Player::open();
    player.press(KeyCode::Tab);
    assert!(player.line_of("► t: Sound style").is_some());
    player.press(KeyCode::Right);
    assert_eq!(player.timbre(), TIMBRE_RETRO);
    assert!(player.line_of("Retro").is_some());
    player.press(KeyCode::Left);
    assert_eq!(player.timbre(), TIMBRE_DEFAULT);
    player.press(KeyCode::Enter);
    assert_eq!(player.timbre(), TIMBRE_RETRO);

    player.press(KeyCode::Tab);
    assert!(player.line_of("► Maximum volume").is_some());
    let full = player.h.app.settings().audio.sound().level;
    player.press(KeyCode::Left);
    assert_eq!(player.sound_value().level, full - 5);
    player.press(KeyCode::Right);
    assert_eq!(player.sound_value().level, full);
    player.press(KeyCode::Home);
    assert_eq!(player.sound_value().level, 0);
    player.press(KeyCode::End);
    assert_eq!(player.sound_value().level, 100);
    player.press(KeyCode::Enter);
    assert!(!player.sound_value().enabled);
    assert_eq!(player.playing(), None, "no row key plays");
}

#[test]
fn up_and_down_act_from_the_rows_and_the_buttons_without_moving_the_focus() {
    let mut player = Player::open();
    player.press(KeyCode::Enter);
    player.press(KeyCode::Tab);
    assert!(player.line_of("► t: Sound style").is_some());
    player.press(KeyCode::Down);
    assert_eq!(player.playing().as_deref(), Some(SECOND));
    assert!(player.line_of("► t: Sound style").is_some());
    player.press(KeyCode::Tab);
    assert!(player.line_of("► Maximum volume").is_some());
    player.press(KeyCode::Up);
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    assert!(player.line_of("► Maximum volume").is_some());
    player.press(KeyCode::Tab);
    player.press(KeyCode::Tab);
    player.press(KeyCode::Tab);
    player.press(KeyCode::Tab);
    assert!(player.line_of("► Up: Previous").is_some());
    player.press(KeyCode::Down);
    assert_eq!(player.playing().as_deref(), Some(SECOND));
    assert!(player.line_of("► Up: Previous").is_some());
}

#[test]
fn a_change_of_timbre_or_level_does_not_start_the_piece_again() {
    let mut player = Player::open();
    player.press(KeyCode::Enter);
    player.h.advance(0);
    player.h.advance(10);
    player.press(KeyCode::Tab);
    player.press(KeyCode::Right);
    player.press(KeyCode::Tab);
    player.press(KeyCode::Left);
    player.h.advance(1);
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    assert_eq!(player.sound.borrow().position, Duration::from_secs(11));
    assert_eq!(player.timbre(), TIMBRE_RETRO);
}

#[test]
fn both_rows_work_by_mouse() {
    let mut player = Player::open();
    player.press(KeyCode::Enter);
    player.h.advance(0);
    player.click_text("t: Sound style");
    assert_eq!(player.timbre(), TIMBRE_RETRO);
    player.click_text("t: Sound style");
    assert_eq!(player.timbre(), TIMBRE_DEFAULT);

    let switch = player.on_sound_line('[');
    player.h.click(switch.0 - 3, switch.1);
    assert!(!player.sound_value().enabled);
    player.h.click(switch.0 - 3, switch.1);
    assert!(player.sound_value().enabled);
    player.h.click(switch.0 + 1, switch.1);
    assert_eq!(player.sound_value().level, 0);
    let end = player.on_sound_line(']');
    player.h.send(Input::Mouse(MouseEvent {
        kind: MouseEventKind::Drag(MouseButton::Left),
        column: end.0,
        row: end.1,
        modifiers: KeyModifiers::NONE,
    }));
    assert_eq!(player.sound_value().level, 100);
    assert!(player.line_of("► Maximum volume").is_some());
    assert_eq!(player.playing().as_deref(), Some(FIRST));
}

#[test]
fn without_an_output_the_rows_change_nothing() {
    let mut player = Player::open_with(Settings::default(), AudioStatus::NoDevice, sound_pieces());
    player.press(KeyCode::Tab);
    player.press(KeyCode::Right);
    player.click_text("t: Sound style");
    player.press(KeyCode::Tab);
    player.press(KeyCode::Left);
    player.press(KeyCode::Enter);
    let switch = player.on_sound_line('[');
    player.h.click(switch.0 - 3, switch.1);
    player.h.click(switch.0 + 1, switch.1);
    assert_eq!(*player.h.app.settings(), Settings::default());
    assert!(player.is_open());
}
