use super::super::dialog_tests::{low_vision, show};
use super::super::{CelebrationId, spec};
use crate::audio::AudioStatus;
use crate::i18n::{self, Locale};
use crate::settings::Settings;
use crate::test_support::TRUE_COLOR;
use crate::theme::{Theme, Token};

const HAT_LANDED: usize = 10;
const DEEP_BOW: usize = 14;

fn snapshot(index: usize, unicode: bool) -> String {
    i18n::set_locale(Locale::EnUs);
    let frames = spec(CelebrationId::SnowmanBow).frames;
    let shown = show(
        CelebrationId::SnowmanBow,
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
    let frames = spec(CelebrationId::SnowmanBow).frames;
    let last = spec(CelebrationId::SnowmanBow).static_index();
    for settings in [Settings::default(), low_vision()] {
        let shown = show(
            CelebrationId::SnowmanBow,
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
fn the_snowman_is_built_from_the_bottom_up_and_hat_sits_flush_before_the_bow() {
    let frames = spec(CelebrationId::SnowmanBow).frames;
    assert!(!frames[4].unicode[4].contains('═'));
    assert!(!frames[4].unicode[5].contains(r"\ ("));
    assert!(frames[HAT_LANDED].unicode[2].contains("▄▄███▄▄"));
    assert!(frames[HAT_LANDED].unicode[3].contains("( •>• )"));
    assert!(frames[DEEP_BOW].unicode[4].contains("( •>• )  ▄▄███▄▄"));
    let last = spec(CelebrationId::SnowmanBow).static_frame();
    assert!(last.unicode[2].contains("▄▄███▄▄"));
    assert!(last.unicode[3].contains("( •>• )  /"));
}

#[test]
fn snowman_bow_colors_the_snowman_trees_scarf_and_hat_apart() {
    assert_colors([
        "      A            A             A       ",
        "   A        A              AAA       A   ",
        "        A                AAAAAAA   A     ",
        "  A              TTTTTTT  T           A  ",
        "     M     A     AAAAAAA T         M     ",
        "    MMM        T TTTTTTTT         MMM    ",
        "   MMMMM        TTTTTTTTT        MMMMM   ",
        "     M         T         T         M     ",
        "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    ]);
}

#[test]
fn the_colors_of_the_scarf_the_hat_and_the_head_follow_them_in_every_frame() {
    i18n::set_locale(Locale::EnUs);
    let settings = Settings::default();
    let theme = Theme::for_settings(settings.theme, None, settings.color_depth(&TRUE_COLOR));
    let spec = spec(CelebrationId::SnowmanBow);
    for (index, picture) in spec.frames.iter().enumerate() {
        let shown = show(
            CelebrationId::SnowmanBow,
            spec.frames,
            index,
            &settings,
            true,
            AudioStatus::Ready,
        );
        let (left, top) = shown.place_of(picture.unicode[0]);
        for (part, token) in [
            ("══════╗", Token::Accent),
            ("▄▄███▄▄", Token::Accent),
            ("( •>• )", Token::Text),
            ("(     )", Token::Text),
            ("─────", Token::Text),
        ] {
            for (row, line) in picture.unicode.iter().enumerate() {
                let Some(byte) = line.find(part) else {
                    continue;
                };
                let first = left + line[..byte].chars().count();
                for column in first..first + part.chars().count() {
                    assert_eq!(
                        shown.color_at(column, top + row),
                        theme.color(token),
                        "frame {index}, {part}, column {column}"
                    );
                }
            }
        }
    }
}

#[test]
fn deep_bow_frame_of_snowman_bow_at_100_by_30() {
    assert_eq!(
        snapshot(DEEP_BOW, true),
        r"
╔ You won ══════════════════════════════════════════════════════════╗
║                        The game is solved.                        ║
║               ·            ·         ·           ·                ║
║                   ·                      ·                        ║
║                ·        ·               ·        ·                ║
║                     ·                  ███   ·                    ║
║                  ▲          ( •>• )  ▄▄███▄▄   ▲                  ║
║                 /▲\        \ ══════╗ /        /▲\                 ║
║                /▲▲▲\        (   •   )        /▲▲▲\                ║
║                  │         (         )         │                  ║
║             ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄             ║
║                 The snowman bows and tips his hat                 ║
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
fn last_frame_of_snowman_bow_at_100_by_30() {
    let last = spec(CelebrationId::SnowmanBow).static_index();
    assert_eq!(
        snapshot(last, true),
        r"
╔ You won ══════════════════════════════════════════════════════════╗
║                        The game is solved.                        ║
║                   ·            ·             ·                    ║
║                ·        *              ███       ·                ║
║                     ·                ▄▄███▄▄   *                  ║
║               ·              ( •>• )  /           ·               ║
║                  ▲     ·     ══════╗ /         ▲                  ║
║                 /▲\        \ (  •  )/         /▲\                 ║
║                /▲▲▲\        (   •   )        /▲▲▲\                ║
║                  │         (         )         │                  ║
║             ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄             ║
║                 The snowman bows and tips his hat                 ║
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
fn last_ascii_frame_of_snowman_bow_at_100_by_30() {
    let last = spec(CelebrationId::SnowmanBow).static_index();
    assert_eq!(
        snapshot(last, false),
        r"
+ You won ----------------------------------------------------------+
|                        The game is solved.                        |
|                   .            .             .                    |
|                .        *              ###       .                |
|                     .                __###__   *                  |
|               .              ( o>o )  /           .               |
|                  ^     .     ======+ /         ^                  |
|                 /^\        \ (  o  )/         /^\                 |
|                /^^^\        (   o   )        /^^^\                |
|                  |         (         )         |                  |
|             =========================================             |
|                 The snowman bows and tips his hat                 |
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
