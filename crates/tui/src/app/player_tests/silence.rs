//! What the settings and the output device change: a piece that is off plays, and a silent sound
//! says why.

use super::*;
use crate::action::SettingsCommand;
use crate::i18n::t;
use crate::input::primary_key;
use crate::settings::{CelebrationChoice, CelebrationFamily};
use crate::test_doubles::winter_win_pieces;

fn music_on() -> Settings {
    let mut settings = Settings::default();
    settings.audio.game_music.enabled = true;
    settings
}

#[test]
fn a_piece_whose_genre_is_off_says_so_and_plays_to_its_end() {
    let mut settings = music_on();
    settings.audio.genres.calm = false;
    let mut player = Player::open_with(settings.clone(), AudioStatus::Ready, sound_pieces());
    let calm = player.line_of("Quiet Foundation").expect("drawn");
    let jazz = player.line_of("Blue Tableau").expect("drawn");
    assert!(calm.contains(" Off "), "{calm}");
    assert!(jazz.contains(" On "), "{jazz}");
    player.press(KeyCode::Enter);
    player.h.advance(0);
    player.h.advance(FIRST_SECONDS - 1);
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    assert_eq!(*player.h.app.settings(), settings);
}

#[test]
fn a_win_piece_is_allowed_by_its_family_and_the_win_switch() {
    let mut settings = music_on();
    settings.celebrations = CelebrationChoice::Trumpets.to_families();
    assert!(!settings.celebrations.contains(CelebrationFamily::DrumRoll));
    let mut player = Player::open_with(settings.clone(), AudioStatus::Ready, sound_pieces());
    assert!(
        player
            .line_of("Full Table")
            .expect("drawn")
            .contains(" Off ")
    );
    assert!(
        player
            .line_of("Royal Finish")
            .expect("drawn")
            .contains(" On ")
    );
    settings.audio.win_music.enabled = false;
    let mut player = Player::open_with(settings, AudioStatus::Ready, sound_pieces());
    assert!(
        player
            .line_of("Royal Finish")
            .expect("drawn")
            .contains(" Off ")
    );
    player.click_text("Royal Finish");
    assert_eq!(player.playing().as_deref(), Some(LAST));
}

#[test]
fn a_silent_sound_plays_nothing_by_any_way_and_shows_the_reason() {
    let mut off = music_on();
    off.audio.enabled = false;
    let mut no_level = music_on();
    no_level.audio.master = 0;
    let mut no_music_level = music_on();
    no_music_level.audio.game_music.level = 0;
    for (settings, status, reason) in [
        (off, AudioStatus::Ready, "settings.audio.off"),
        (no_level, AudioStatus::Ready, "settings.audio.level_zero"),
        (
            no_music_level,
            AudioStatus::Ready,
            "settings.audio.level_zero",
        ),
        (
            music_on(),
            AudioStatus::NoDevice,
            "settings.audio.no_device",
        ),
        (
            music_on(),
            AudioStatus::RemoteSession,
            "settings.audio.remote",
        ),
    ] {
        let mut player = Player::open_with(settings, status, sound_pieces());
        assert!(player.has_line(&t(reason)), "{reason}");
        player.press(KeyCode::Enter);
        player.press(KeyCode::Char('p'));
        player.click_text("Two Sugars");
        player.click_text("Down: Next");
        assert_eq!(player.playing(), None, "{reason}");
        assert!(player.has_line(&t(reason)), "{reason}");
        assert!(player.is_open());
    }
}

#[test]
fn a_build_without_sound_has_an_empty_list_and_the_reason() {
    let mut player = Player::open_with(music_on(), AudioStatus::NotBuilt, Vec::new());
    for key in [
        KeyCode::Down,
        KeyCode::End,
        KeyCode::PageDown,
        KeyCode::Enter,
    ] {
        player.press(key);
    }
    player.click_text("Up: Previous");
    player.click_text("Down: Next");
    assert!(player.has_line(&t("settings.audio.not_built")));
    player.press(KeyCode::Esc);
    assert!(!player.is_open());
}

#[test]
fn a_lost_device_ends_the_piece_and_the_reason_stands_in_its_place() {
    let mut player = Player::open_with(music_on(), AudioStatus::Ready, sound_pieces());
    player.press(KeyCode::Enter);
    player.h.advance(0);
    assert!(player.has_line("Playing: Quiet Foundation"));
    player.sound.borrow_mut().status = AudioStatus::NoDevice;
    player.h.advance(1);
    assert!(player.has_line(&t("settings.audio.no_device")));
    assert!(!player.has_line("Playing:"));
    player.sound.borrow_mut().status = AudioStatus::Ready;
    player.h.advance(1);
    assert_eq!(player.playing(), None, "the piece does not start again");
    assert!(player.has_line(&t("settings.player.stopped")));
    player.press(KeyCode::Enter);
    assert_eq!(player.playing().as_deref(), Some(FIRST));
}

#[test]
fn the_row_shows_no_listen_button() {
    let mut player = Player::on_row(music_on(), TRUE_COLOR, AudioStatus::Ready, sound_pieces());
    let listen = format!(
        "{} {}",
        primary_key(SettingsCommand::Listen).unwrap_or_default(),
        t("settings.footer.listen")
    );
    assert!(!player.has_line(&listen));
    assert!(player.has_line(&t("settings.desc.player")));
}

#[test]
fn winter_and_classic_win_pieces_are_allowed_when_the_celebration_may_take_them() {
    let random = music_on();
    let mut with_genre = random.clone();
    with_genre.audio.genres.holiday = true;
    let mut chosen = random.clone();
    chosen.celebrations = CelebrationChoice::WinterHolidays.to_families();
    let mut drums = with_genre.clone();
    drums.celebrations = CelebrationChoice::DrumRoll.to_families();
    let pieces: Vec<PieceInfo> = sound_pieces()
        .into_iter()
        .filter(|piece| piece.id.starts_with("trumpets"))
        .chain(winter_win_pieces())
        .collect();
    for (settings, trumpets, winter) in [
        (random, " On ", " Off "),
        (with_genre, " On ", " On "),
        (chosen, " Off ", " On "),
        (drums, " Off ", " Off "),
    ] {
        let mut player = Player::open_with(settings, AudioStatus::Ready, pieces.clone());
        for (title, group, allowed) in [
            ("Kings in Order", "Trumpets", trumpets),
            ("Royal Finish", "Trumpets", trumpets),
            ("The Old Year Goes", "Winter holidays", winter),
            ("Stockings by the Fire", "Winter holidays", winter),
        ] {
            let row = player.line_of(title).expect("drawn");
            assert!(row.contains(group) && row.contains(allowed), "{row}");
        }
    }
}
