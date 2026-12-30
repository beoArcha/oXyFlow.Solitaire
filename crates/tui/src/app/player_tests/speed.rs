//! Speed slider row in the player window: keyboard, mouse click/drag, 100%-speed clock and
//! length, mid-piece speed changes, seeking/skipping/auto-advance, every way of closing resets to
//! 100%, never saved, unavailable output, and 100x30 fit across all 16 languages with Custom EQ.

use super::*;
use crate::audio::{DEFAULT_PIECE_SPEED, EqualizerPreset, MAX_PIECE_SPEED, MIN_PIECE_SPEED};
use crate::i18n::{Locale, t};
use crate::test_support::PLAIN;

fn speed_row_line(player: &mut Player) -> (usize, String) {
    let label = t("settings.player.speed");
    player
        .h
        .lines()
        .into_iter()
        .enumerate()
        .find(|(_, line)| line.contains(label.as_ref()) && line.contains('%'))
        .expect("speed row drawn")
}

fn speed_track_bounds(player: &mut Player) -> (u16, u16, u16) {
    let (row, line) = speed_row_line(player);
    let open = line.chars().position(|c| c == '[').expect("track open");
    let close = line.chars().position(|c| c == ']').expect("track close");
    (row as u16, open as u16 + 1, close as u16)
}

fn tab_to_speed(player: &mut Player) {
    for _ in 0..4 {
        player.press(KeyCode::Tab);
    }
    let unicode_mark = format!("► {}", t("settings.player.speed"));
    let ascii_mark = format!("> {}", t("settings.player.speed"));
    assert!(
        player.line_of(&unicode_mark).is_some() || player.line_of(&ascii_mark).is_some(),
        "speed row not focused"
    );
}

#[test]
fn speed_row_defaults_to_100_steps_by_key_and_clamps_to_50_and_150() {
    let mut player = Player::open();
    assert_eq!(player.sound.borrow().speed_percent, DEFAULT_PIECE_SPEED);
    assert!(speed_row_line(&mut player).1.contains("100%"));

    tab_to_speed(&mut player);
    assert!(player.has_line(&format!("Left/Right: {}", t("settings.footer.change"))));
    player.press(KeyCode::Left);
    assert_eq!(player.sound.borrow().speed_percent, 95);
    assert!(speed_row_line(&mut player).1.contains("95%"));
    player.press(KeyCode::Right);
    player.press(KeyCode::Right);
    assert_eq!(player.sound.borrow().speed_percent, 105);
    player.press(KeyCode::Home);
    assert_eq!(player.sound.borrow().speed_percent, MIN_PIECE_SPEED);
    player.press(KeyCode::Left);
    assert_eq!(player.sound.borrow().speed_percent, MIN_PIECE_SPEED);
    player.press(KeyCode::End);
    assert_eq!(player.sound.borrow().speed_percent, MAX_PIECE_SPEED);
    player.press(KeyCode::Right);
    assert_eq!(player.sound.borrow().speed_percent, MAX_PIECE_SPEED);
}

#[test]
fn speed_row_works_by_mouse_click_and_drag() {
    let mut player = Player::open();
    let (row, start, end) = speed_track_bounds(&mut player);
    let reached: Vec<u8> = (start..end)
        .map(|col| {
            player.h.click(col, row);
            player.sound.borrow().speed_percent
        })
        .collect();
    let expected: Vec<u8> = (MIN_PIECE_SPEED..=MAX_PIECE_SPEED).step_by(5).collect();
    assert_eq!(reached, expected);

    player.h.send(Input::Mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: start,
        row,
        modifiers: KeyModifiers::NONE,
    }));
    assert_eq!(player.sound.borrow().speed_percent, MIN_PIECE_SPEED);
    player.h.send(Input::Mouse(MouseEvent {
        kind: MouseEventKind::Drag(MouseButton::Left),
        column: end - 1,
        row: row.saturating_add(4),
        modifiers: KeyModifiers::NONE,
    }));
    assert_eq!(player.sound.borrow().speed_percent, MAX_PIECE_SPEED);
    player.h.send(Input::Mouse(MouseEvent {
        kind: MouseEventKind::Up(MouseButton::Left),
        column: end - 1,
        row: row.saturating_add(4),
        modifiers: KeyModifiers::NONE,
    }));
    player.h.send(Input::Mouse(MouseEvent {
        kind: MouseEventKind::Drag(MouseButton::Left),
        column: start,
        row,
        modifiers: KeyModifiers::NONE,
    }));
    assert_eq!(player.sound.borrow().speed_percent, MAX_PIECE_SPEED);
}

#[test]
fn speed_scales_time_keeps_100_percent_length_and_place_on_mid_piece_change() {
    let mut player = Player::open();
    player.press(KeyCode::Enter);
    player.h.advance(0);
    player.h.advance(10);
    assert!(player.has_line("0:10 / 1:36"));

    tab_to_speed(&mut player);
    player.press(KeyCode::Home);
    assert_eq!(player.sound.borrow().speed_percent, MIN_PIECE_SPEED);
    assert!(player.has_line("0:10 / 1:36"));

    player.h.advance(20);
    assert_eq!(player.sound.borrow().position, Duration::from_secs(20));
    assert!(player.has_line("0:20 / 1:36"));

    player.press(KeyCode::End);
    assert_eq!(player.sound.borrow().speed_percent, MAX_PIECE_SPEED);
    assert!(player.has_line("0:20 / 1:36"));
    player.h.advance(10);
    assert_eq!(player.sound.borrow().position, Duration::from_secs(35));
    assert!(player.has_line("0:35 / 1:36"));
}

#[test]
fn seeking_next_previous_and_end_keep_window_speed() {
    let mut player = Player::open();
    player.press(KeyCode::Enter);
    player.h.advance(0);
    tab_to_speed(&mut player);
    player.press(KeyCode::Home);
    assert_eq!(player.sound.borrow().speed_percent, MIN_PIECE_SPEED);

    player.press(KeyCode::BackTab);
    player.press(KeyCode::Right);
    assert_eq!(player.sound.borrow().position, Duration::from_secs(5));
    assert_eq!(player.sound.borrow().speed_percent, MIN_PIECE_SPEED);

    player.press(KeyCode::Down);
    assert_eq!(player.playing().as_deref(), Some(SECOND));
    assert_eq!(player.sound.borrow().speed_percent, MIN_PIECE_SPEED);

    player.press(KeyCode::Up);
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    assert_eq!(player.sound.borrow().speed_percent, MIN_PIECE_SPEED);

    player.h.advance(0);
    player.h.advance(FIRST_SECONDS * 2 - 2);
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    player.h.advance(2);
    assert_eq!(player.playing().as_deref(), Some(SECOND));
    assert_eq!(player.sound.borrow().speed_percent, MIN_PIECE_SPEED);
}

#[test]
fn every_way_of_closing_resets_speed_to_100_and_speed_is_not_saved() {
    enum CloseWay {
        Esc,
        CloseButtonClick,
        CloseButtonEnter,
        ScreenChange,
    }
    for way in [
        CloseWay::Esc,
        CloseWay::CloseButtonClick,
        CloseWay::CloseButtonEnter,
        CloseWay::ScreenChange,
    ] {
        let mut player = Player::open();
        let saved_before = player.h.storage.borrow().settings.clone();
        tab_to_speed(&mut player);
        player.press(KeyCode::End);
        assert_eq!(player.sound.borrow().speed_percent, MAX_PIECE_SPEED);
        assert_eq!(player.h.storage.borrow().settings, saved_before);

        match way {
            CloseWay::Esc => player.press(KeyCode::Esc),
            CloseWay::CloseButtonClick => player.click_text("Esc: Close"),
            CloseWay::CloseButtonEnter => {
                player.press(KeyCode::Tab);
                for _ in 0..4 {
                    player.press(KeyCode::Tab);
                }
                player.press(KeyCode::Enter);
            }
            CloseWay::ScreenChange => {
                player.h.app.close_modal();
                player.h.app.apply(Effect::Goto(Screen::MainMenu));
            }
        }
        assert!(!player.is_open());
        assert_eq!(player.sound.borrow().speed_percent, DEFAULT_PIECE_SPEED);
        assert_eq!(player.h.storage.borrow().settings, saved_before);
    }
}

#[test]
fn speed_row_refuses_changes_without_sound_output_and_keeps_ascii_clean() {
    let mut player = Player::open_with(
        Settings::for_caps(&PLAIN),
        AudioStatus::NoDevice,
        sound_pieces(),
    );
    tab_to_speed(&mut player);
    let (_, line) = speed_row_line(&mut player);
    assert!(line.contains(':'), "{line}");
    assert!(player.h.text().is_ascii());
    player.press(KeyCode::Left);
    assert_eq!(player.sound.borrow().speed_percent, DEFAULT_PIECE_SPEED);
    let (row, start, _) = speed_track_bounds(&mut player);
    player.h.click(start, row);
    assert_eq!(player.sound.borrow().speed_percent, DEFAULT_PIECE_SPEED);
}

#[test]
fn custom_equalizer_and_speed_fit_at_100_by_30_in_all_16_languages() {
    for locale in Locale::ALL {
        for caps in [TRUE_COLOR, PLAIN] {
            let mut settings = Settings {
                locale,
                ..Settings::for_caps(&caps)
            };
            settings.audio.equalizer.preset = EqualizerPreset::Custom;
            let mut player = Player::on_row(settings, caps, AudioStatus::Ready, sound_pieces());
            player.press(KeyCode::Enter);
            let lines = player.h.lines();
            assert_eq!(lines.len(), 30, "{}", locale.id());
            let speed_label = t("settings.player.speed");
            assert!(
                lines.iter().any(|l| l.contains(speed_label.as_ref())),
                "{}: missing speed row",
                locale.id()
            );
            assert!(
                lines.iter().any(|l| l.contains("100 Hz")),
                "{}: missing eq band",
                locale.id()
            );
            assert!(
                lines.iter().any(|l| l.contains("10 kHz")),
                "{}: missing last eq band",
                locale.id()
            );
            assert!(
                lines.iter().any(|l| l.contains("Quiet Foundation")),
                "{}: missing list row",
                locale.id()
            );
        }
    }
    set_locale(Locale::EnUs);
}
