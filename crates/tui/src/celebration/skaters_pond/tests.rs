use super::super::dialog_tests::{low_vision, show};
use super::super::{CelebrationId, spec};
use crate::audio::AudioStatus;
use crate::i18n::{self, Locale};
use crate::settings::Settings;
use crate::test_support::TRUE_COLOR;
use crate::theme::{Theme, Token};

const JOINED: usize = 10;
const SPIN: usize = 13;

fn snapshot(index: usize, unicode: bool) -> String {
    i18n::set_locale(Locale::EnUs);
    let frames = spec(CelebrationId::SkatersPond).frames;
    let shown = show(
        CelebrationId::SkatersPond,
        frames,
        index,
        &Settings::default(),
        unicode,
        AudioStatus::Ready,
    );
    format!("\n{}\n", shown.rows().join("\n"))
}

fn assert_colors(map: [&str; 9]) {
    i18n::set_locale(Locale::EnUs);
    let frames = spec(CelebrationId::SkatersPond).frames;
    let last = spec(CelebrationId::SkatersPond).static_index();
    for settings in [Settings::default(), low_vision()] {
        let shown = show(
            CelebrationId::SkatersPond,
            frames,
            last,
            &settings,
            true,
            AudioStatus::Ready,
        );
        let theme = Theme::for_settings(settings.theme, None, settings.color_depth(&TRUE_COLOR))
            .with_low_vision(settings.low_vision);
        let (left, top) = shown.place_of(frames[last].unicode[0]);
        for (row, (line, letters)) in frames[last].unicode.iter().zip(map).enumerate() {
            for (column, (mark, letter)) in line.chars().zip(letters.chars()).enumerate() {
                let token = match letter {
                    'A' => Token::Accent,
                    'T' => Token::Text,
                    'M' => Token::TextMuted,
                    _ => {
                        assert_eq!(mark, ' ', "row {row}, column {column}");
                        continue;
                    }
                };
                let color = shown.color_at(left + column, top + row);
                assert_eq!(color, theme.color(token), "row {row}, column {column}");
            }
        }
    }
}

#[test]
fn the_skaters_enter_join_hands_spin_and_raise_their_arms() {
    let frames = spec(CelebrationId::SkatersPond).frames;
    assert!(frames[0].unicode[3].contains("~○"));
    assert!(frames[0].unicode[3].contains("○~"));
    assert!(frames[JOINED].unicode[4].contains("|─────|"));
    assert!(frames[SPIN].unicode[3].contains("○○"));
    let last = spec(CelebrationId::SkatersPond).static_frame();
    assert!(last.unicode[3].contains("\\○     ○/"));
    assert!(last.unicode[7].contains("(────)   (────)"));
}

#[test]
fn skaters_pond_colors_the_sky_banks_and_pond_apart() {
    assert_colors([
        "   A    A    A     A     A    A    A     ",
        " A    A        A   A   A        A    A   ",
        "  MMM   M   MMMMMMMMMMMMM   M   MMM   M  ",
        "                TT     TT                ",
        "            TT   TTTTTTT   TT            ",
        "                T T   T T                ",
        "           TTTTTTTT T TTTTTTTT           ",
        "        T T  TTTTTT   TTTTTT  T T        ",
        "MMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMM",
    ]);
}

#[test]
fn spin_frame_of_skaters_pond_at_100_by_30() {
    assert_eq!(
        snapshot(SPIN, true),
        r"
╔ You won ══════════════════════════════════════════════════════════╗
║                        The game is solved.                        ║
║                 ·    *       ·       ♪        ·                   ║
║               *    ·     ♪       *       ·     *                  ║
║               ▄▄▄   ▲   ▄▄▄▄▄▄▄▄▄▄▄▄▄   ▲   ▄▄▄   ▲               ║
║                                ○○                                 ║
║                          ~·   /|─|\   ·~                          ║
║                         · *   / │ \   * ·                         ║
║                        (─────       ─────)                        ║
║                     ─ ─   (───)   (───)   ─ ─                     ║
║             ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄             ║
║               Skaters glide across the frozen pond                ║
║                            Time: 1:15                             ║
║                             Moves: 0                              ║
║                  Best time for Klondike, Draw 1!                  ║
║                Fewest moves for Klondike, Draw 1!                 ║
║                                                                   ║
║   Win music  On   [▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬] 100%                    ║
║             [ x: Mute now ]  [ Shift+X: Mute always ]             ║
║                           [ Esc: Skip ]                           ║
║        Left/Right: Choose   Enter: New game   +/-: Volume         ║
║                                                                   ║
║               ► New game ◄  [ Same seed ]  [ Menu ]               ║
╚═══════════════════════════════════════════════════════════════════╝
"
    );
}

#[test]
fn last_frame_of_skaters_pond_at_100_by_30() {
    let last = spec(CelebrationId::SkatersPond).static_index();
    assert_eq!(
        snapshot(last, true),
        r"
╔ You won ══════════════════════════════════════════════════════════╗
║                        The game is solved.                        ║
║                *    ♪    ·     *     ·    ♪    *                  ║
║              ·    *        *   ·   *        *    ·                ║
║               ▄▄▄   ▲   ▄▄▄▄▄▄▄▄▄▄▄▄▄   ▲   ▄▄▄   ▲               ║
║                             \○     ○/                             ║
║                         ~·   |─────|   ·~                         ║
║                             / \   / \                             ║
║                        (─────── * ───────)                        ║
║                     ─ ─  (────)   (────)  ─ ─                     ║
║             ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄             ║
║               Skaters glide across the frozen pond                ║
║                            Time: 1:15                             ║
║                             Moves: 0                              ║
║                  Best time for Klondike, Draw 1!                  ║
║                Fewest moves for Klondike, Draw 1!                 ║
║                                                                   ║
║   Win music  On   [▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬] 100%                    ║
║             [ x: Mute now ]  [ Shift+X: Mute always ]             ║
║                                                                   ║
║  Left/Right: Choose   Enter: New game   +/-: Volume   Esc: Close  ║
║                                                                   ║
║               ► New game ◄  [ Same seed ]  [ Menu ]               ║
╚═══════════════════════════════════════════════════════════════════╝
"
    );
}

#[test]
fn last_ascii_frame_of_skaters_pond_at_100_by_30() {
    let last = spec(CelebrationId::SkatersPond).static_index();
    assert_eq!(
        snapshot(last, false),
        r"
+ You won ----------------------------------------------------------+
|                        The game is solved.                        |
|                *    '    .     *     .    '    *                  |
|              .    *        *   .   *        *    .                |
|               ___   ^   _____________   ^   ___   ^               |
|                             \o     o/                             |
|                         ~.   |-----|   .~                         |
|                             / \   / \                             |
|                        (------- * -------)                        |
|                     - -  (----)   (----)  - -                     |
|             =========================================             |
|               Skaters glide across the frozen pond                |
|                            Time: 1:15                             |
|                             Moves: 0                              |
|                  Best time for Klondike, Draw 1!                  |
|                Fewest moves for Klondike, Draw 1!                 |
|                                                                   |
|   Win music  On   [#####################] 100%                    |
|             [ x: Mute now ]  [ Shift+X: Mute always ]             |
|                                                                   |
|  Left/Right: Choose   Enter: New game   +/-: Volume   Esc: Close  |
|                                                                   |
|               > New game <  [ Same seed ]  [ Menu ]               |
+-------------------------------------------------------------------+
"
    );
}
