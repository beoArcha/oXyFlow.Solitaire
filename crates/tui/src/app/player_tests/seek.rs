//! Position row and Left/Right seeking in the player window: keyboard, click, drag, nothing
//! playing, key held down, start clamp, end rollover, track alignment, glyph sets and stability.

use super::*;
use crate::i18n::{Locale, t};
use crate::test_support::PLAIN;

fn bar_line(player: &mut Player) -> (usize, String) {
    let label = t("settings.player.position");
    player
        .h
        .lines()
        .into_iter()
        .enumerate()
        .find(|(_, line)| line.contains(label.as_ref()) && line.contains('['))
        .expect("position row drawn")
}

fn bar_bounds(player: &mut Player) -> (u16, u16, u16) {
    let (row, line) = bar_line(player);
    let open = line.chars().position(|c| c == '[').expect("bar open");
    let close = line.chars().position(|c| c == ']').expect("bar close");
    (row as u16, open as u16 + 1, close as u16)
}

#[test]
fn left_and_right_seek_five_seconds_on_the_list_and_the_bar_and_clamp_at_zero() {
    for tabs in [0, 3] {
        let mut player = Player::open();
        player.press(KeyCode::Enter);
        player.h.advance(0);
        for _ in 0..tabs {
            player.press(KeyCode::Tab);
        }
        assert!(player.has_line(&format!("Left/Right: {}", t("settings.player.seek"))));
        player.press(KeyCode::Right);
        assert_eq!(player.sound.borrow().position, Duration::from_secs(5));
        assert!(player.has_line("0:05 / 1:36"));
        player.press(KeyCode::Right);
        assert_eq!(player.sound.borrow().position, Duration::from_secs(10));
        assert!(player.has_line("0:10 / 1:36"));
        player.press(KeyCode::Left);
        assert_eq!(player.sound.borrow().position, Duration::from_secs(5));
        player.press(KeyCode::Left);
        assert_eq!(player.sound.borrow().position, Duration::ZERO);
        player.press(KeyCode::Left);
        assert_eq!(player.sound.borrow().position, Duration::ZERO);
        assert!(player.has_line("0:00 / 1:36"));
    }
}

#[test]
fn holding_right_moves_forward_and_seeking_past_the_end_starts_the_next_piece_once() {
    let mut player = Player::open();
    player.press(KeyCode::Enter);
    player.h.advance(0);
    for _ in 0..19 {
        player.press(KeyCode::Right);
    }
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    assert_eq!(player.sound.borrow().position, Duration::from_secs(95));
    player.press(KeyCode::Right);
    assert_eq!(player.playing().as_deref(), Some(SECOND));
    assert_eq!(player.sound.borrow().position, Duration::ZERO);
    player.h.advance(0);
    player.h.advance(1);
    assert_eq!(player.playing().as_deref(), Some(SECOND));
    assert_eq!(player.sound.borrow().position, Duration::from_secs(1));
}

#[test]
fn nothing_playing_shows_an_empty_dimmed_bar_hides_seek_key_and_refuses_arrows() {
    for (caps, off_char) in [(TRUE_COLOR, '░'), (PLAIN, ':')] {
        let settings = Settings::for_caps(&caps);
        let mut player = Player::on_row(settings, caps, AudioStatus::Ready, sound_pieces());
        player.press(KeyCode::Enter);
        let (_, line) = bar_line(&mut player);
        assert!(line.contains(off_char), "{line}");
        assert!(!player.has_line(&t("settings.player.seek")));
        player.press(KeyCode::Right);
        assert_eq!(player.playing(), None);
        for _ in 0..3 {
            player.press(KeyCode::Tab);
        }
        assert!(!player.has_line(&t("settings.player.seek")));
        player.press(KeyCode::Left);
        assert_eq!(player.playing(), None);
        if !caps.unicode {
            assert!(player.h.text().is_ascii());
        }
    }
}

#[test]
fn clicking_and_dragging_the_bar_seek_and_a_drag_leaving_the_bar_stays_with_it() {
    let mut player = Player::open();
    player.press(KeyCode::Enter);
    player.h.advance(0);
    let (row, start, end) = bar_bounds(&mut player);
    let mid = (start + end - 1) / 2;
    player.h.click(mid, row);
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    assert_eq!(player.sound.borrow().position, Duration::from_secs(48));

    player.h.send(Input::Mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: start,
        row,
        modifiers: KeyModifiers::NONE,
    }));
    assert_eq!(player.sound.borrow().position, Duration::ZERO);
    player.h.send(Input::Mouse(MouseEvent {
        kind: MouseEventKind::Drag(MouseButton::Left),
        column: mid,
        row: row.saturating_sub(5),
        modifiers: KeyModifiers::NONE,
    }));
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    assert_eq!(player.sound.borrow().position, Duration::from_secs(48));
    player.h.send(Input::Mouse(MouseEvent {
        kind: MouseEventKind::Up(MouseButton::Left),
        column: mid,
        row: row.saturating_sub(5),
        modifiers: KeyModifiers::NONE,
    }));
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    player.h.send(Input::Mouse(MouseEvent {
        kind: MouseEventKind::Drag(MouseButton::Left),
        column: start,
        row,
        modifiers: KeyModifiers::NONE,
    }));
    assert_eq!(player.sound.borrow().position, Duration::from_secs(48));
}

#[test]
fn left_and_right_keep_their_present_meaning_on_timbre_sound_and_buttons() {
    let mut player = Player::open();
    player.press(KeyCode::Enter);
    player.h.advance(0);
    player.h.advance(20);
    let before_style = player.h.app.settings().sound_style.clone();
    let before_level = player.h.app.settings().audio.sound().level;
    player.press(KeyCode::Tab);
    player.press(KeyCode::Right);
    assert_ne!(player.h.app.settings().sound_style, before_style);
    assert_eq!(player.sound.borrow().position, Duration::from_secs(20));
    player.press(KeyCode::Tab);
    player.press(KeyCode::Left);
    assert_eq!(
        player.h.app.settings().audio.sound().level,
        before_level - 5
    );
    assert_eq!(player.sound.borrow().position, Duration::from_secs(20));
    player.press(KeyCode::Tab);
    player.press(KeyCode::Tab);
    player.press(KeyCode::Tab);
    player.press(KeyCode::Tab);
    player.press(KeyCode::Right);
    assert_eq!(player.sound.borrow().position, Duration::from_secs(20));
}

#[test]
fn the_box_and_bar_keep_their_places_while_time_runs_and_pieces_change() {
    let mut player = Player::open();
    let stopped_bar = bar_bounds(&mut player);
    let stopped_next = player.h.find("Down: Next");
    player.press(KeyCode::Enter);
    player.h.advance(0);
    assert_eq!(bar_bounds(&mut player), stopped_bar);
    assert_eq!(player.h.find("Down: Next"), stopped_next);
    player.h.advance(45);
    assert_eq!(bar_bounds(&mut player), stopped_bar);
    assert_eq!(player.h.find("Down: Next"), stopped_next);
    player.press(KeyCode::Down);
    assert_eq!(bar_bounds(&mut player), stopped_bar);
    assert_eq!(player.h.find("Down: Next"), stopped_next);
}

#[test]
fn dragging_to_the_end_cancels_the_drag_when_the_next_piece_starts() {
    let mut player = Player::open();
    player.press(KeyCode::Enter);
    player.h.advance(0);
    let (row, start, end) = bar_bounds(&mut player);
    player.h.send(Input::Mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: start,
        row,
        modifiers: KeyModifiers::NONE,
    }));
    player.h.send(Input::Mouse(MouseEvent {
        kind: MouseEventKind::Drag(MouseButton::Left),
        column: end - 1,
        row,
        modifiers: KeyModifiers::NONE,
    }));
    assert_eq!(player.playing().as_deref(), Some(SECOND));
    player.h.send(Input::Mouse(MouseEvent {
        kind: MouseEventKind::Drag(MouseButton::Left),
        column: (start + end - 1) / 2,
        row,
        modifiers: KeyModifiers::NONE,
    }));
    assert_eq!(player.sound.borrow().position, Duration::ZERO);
}

#[test]
fn position_track_aligns_directly_under_volume_track_in_every_language() {
    for locale in Locale::ALL {
        for caps in [TRUE_COLOR, PLAIN] {
            let settings = Settings {
                locale,
                ..Settings::for_caps(&caps)
            };
            let mut player = Player::on_row(settings, caps, AudioStatus::Ready, sound_pieces());
            player.press(KeyCode::Enter);
            player.press(KeyCode::Enter);
            let master = t("settings.row.master");
            let position = t("settings.player.position");
            let lines = player.h.lines();
            let sound_row = lines
                .iter()
                .position(|line| line.contains(master.as_ref()) && line.contains('%'))
                .expect("sound row drawn");
            let pos_row = lines
                .iter()
                .position(|line| line.contains(position.as_ref()) && line.contains('['))
                .expect("position row drawn");
            assert_eq!(pos_row, sound_row + 1, "{}", locale.id());
            let open_col = |line: &str| {
                let (prefix, _) = line.split_once('[').expect("bracket");
                crate::text::width(prefix)
            };
            let close_col = |line: &str| {
                let (prefix, _) = line.split_once(']').expect("bracket");
                crate::text::width(prefix)
            };
            assert_eq!(
                open_col(&lines[pos_row]),
                open_col(&lines[sound_row]),
                "{} open",
                locale.id()
            );
            assert_eq!(
                close_col(&lines[pos_row]),
                close_col(&lines[sound_row]),
                "{} close",
                locale.id()
            );
        }
    }
    set_locale(Locale::EnUs);
}
