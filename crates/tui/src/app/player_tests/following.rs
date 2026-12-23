//! What starts when a piece ends: the next one once, and nothing after Stop, the last piece, a
//! piece that cannot be heard or a closed window.

use super::*;

fn play_to_the_end(player: &mut Player, seconds: u64) {
    player.h.advance(0);
    player.h.advance(seconds);
}

#[test]
fn the_next_piece_of_the_list_starts_once_when_one_ends() {
    let mut player = Player::open();
    player.press(KeyCode::Enter);
    play_to_the_end(&mut player, FIRST_SECONDS);
    assert_eq!(player.playing().as_deref(), Some(SECOND));
    player.h.advance(0);
    player.h.advance(1);
    player.press(KeyCode::Down);
    assert_eq!(player.playing().as_deref(), Some(SECOND));
    assert_eq!(player.sound.borrow().position, Duration::from_secs(1));
    assert!(player.has_line("Playing: Lifting Mist (Calm)   0:01 / 1:44"));
}

#[test]
fn the_choice_follows_the_piece_only_when_it_stood_on_it() {
    let mut player = Player::open();
    player.press(KeyCode::Enter);
    play_to_the_end(&mut player, FIRST_SECONDS);
    player.press(KeyCode::Enter);
    assert_eq!(player.playing().as_deref(), Some(SECOND));

    player.press(KeyCode::End);
    play_to_the_end(&mut player, 104);
    assert_eq!(player.playing().as_deref(), Some("calm_3"));
    player.press(KeyCode::Enter);
    assert_eq!(player.playing().as_deref(), Some(LAST));
}

#[test]
fn a_long_list_scrolls_with_the_piece_that_starts_by_itself() {
    let mut player = Player::open_with(Settings::default(), AudioStatus::Ready, many_pieces());
    player.press(KeyCode::Enter);
    for _ in 0..30 {
        play_to_the_end(&mut player, 60);
    }
    assert_eq!(player.playing().as_deref(), Some("piece_30"));
    assert!(player.line_of("Piece 30").is_some());
}

#[test]
fn nothing_starts_after_the_last_piece() {
    let mut player = Player::open();
    player.press(KeyCode::End);
    player.press(KeyCode::Enter);
    play_to_the_end(&mut player, 18);
    assert_eq!(player.playing(), None);
    play_to_the_end(&mut player, 60);
    assert_eq!(player.playing(), None);
    assert!(player.has_line("Nothing is playing."));
}

#[test]
fn nothing_starts_after_stop_by_key_or_by_button() {
    for by_button in [false, true] {
        let mut player = Player::open();
        player.press(KeyCode::Enter);
        player.h.advance(0);
        if by_button {
            player.click_text("Stop [");
        } else {
            player.press(KeyCode::Char('p'));
        }
        play_to_the_end(&mut player, 2 * FIRST_SECONDS);
        assert_eq!(player.playing(), None);
    }
}

#[test]
fn nothing_starts_after_the_window_closes() {
    let mut player = Player::open();
    player.press(KeyCode::Enter);
    player.h.advance(0);
    player.press(KeyCode::Esc);
    play_to_the_end(&mut player, 2 * FIRST_SECONDS);
    assert_eq!(player.playing(), None);
}

#[test]
fn a_next_piece_that_cannot_be_heard_ends_the_playing() {
    let mut settings = Settings::default();
    settings.audio.win.level = 0;
    let mut player = Player::open_with(settings, AudioStatus::Ready, sound_pieces());
    player.click_text("Windows Down");
    play_to_the_end(&mut player, 101);
    assert_eq!(player.playing(), None);
    play_to_the_end(&mut player, 60);
    assert_eq!(player.playing(), None);
}

#[test]
fn a_piece_muted_in_the_window_goes_on_and_nothing_follows_it() {
    let mut player = Player::open();
    player.press(KeyCode::Enter);
    player.h.advance(0);
    player.press(KeyCode::Tab);
    player.press(KeyCode::Tab);
    player.press(KeyCode::Enter);
    assert!(!player.h.app.settings().audio.enabled);
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    player.h.advance(FIRST_SECONDS);
    assert_eq!(player.playing(), None);
    assert!(player.has_line(&crate::i18n::t("settings.audio.off")));
}

#[test]
fn a_style_that_fails_is_no_end_of_the_piece() {
    let mut player = Player::open();
    player.press(KeyCode::Enter);
    player.h.advance(0);
    player.sound.borrow_mut().status = AudioStatus::StyleFailed;
    player.h.advance(1);
    player.sound.borrow_mut().status = AudioStatus::Ready;
    player.h.advance(1);
    assert_eq!(player.playing(), None);
}
