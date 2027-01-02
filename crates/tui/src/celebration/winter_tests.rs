use super::dialog_tests::{low_vision, show};
use super::{CelebrationId, FRAME_STEP, frame_at, spec};
use crate::audio::AudioStatus;
use crate::i18n::{self, Locale};
use crate::settings::Settings;
use crate::test_support::TRUE_COLOR;
use crate::theme::{Theme, Token};

/// The bell of the clock rings.
const MIDNIGHT: usize = 6;

fn snapshot(id: CelebrationId, index: usize, settings: &Settings, unicode: bool) -> String {
    i18n::set_locale(Locale::EnUs);
    let frames = spec(id).frames;
    let shown = show(id, frames, index, settings, unicode, AudioStatus::Ready);
    format!("\n{}\n", shown.rows().join("\n"))
}

/// Compares the color of every mark in the last frame with `map`: `A` is the accent color, `T` the
/// text color and `M` the muted one.
pub(super) fn assert_colors(id: CelebrationId, map: [&str; 9]) {
    i18n::set_locale(Locale::EnUs);
    let frames = spec(id).frames;
    let last = spec(id).static_index();
    for settings in [Settings::default(), low_vision()] {
        let shown = show(id, frames, last, &settings, true, AudioStatus::Ready);
        let theme = Theme::for_settings(settings.theme, None, settings.color_depth(&TRUE_COLOR))
            .with_low_vision(settings.low_vision);
        let (left, top) = shown.place_of(frames[last].unicode[0]);
        for (row, (line, letters)) in frames[last].unicode.iter().zip(map).enumerate() {
            for (column, (mark, letter)) in line.chars().zip(letters.chars()).enumerate() {
                let token = match letter {
                    'A' => Token::Accent,
                    'T' => Token::Text,
                    'M' => Token::TextMuted,
                    'S' => Token::Success,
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
fn the_clock_strikes_after_twelve_tenths_of_a_second() {
    let frames = spec(CelebrationId::FireworksEve).frames;
    let hand_up = |index: usize| frames[index].unicode[2].contains("║  │  ║");
    assert_eq!(
        (0..frames.len()).find(|index| hand_up(*index)),
        Some(MIDNIGHT)
    );
    assert!((MIDNIGHT..frames.len()).all(hand_up));
    let strike = FRAME_STEP * 6;
    assert_eq!(strike.as_millis(), 1_200);
    assert_eq!(frame_at(frames.len(), strike, false), (MIDNIGHT, false));
}

#[test]
fn only_the_sky_of_fireworks_eve_changes() {
    let frames = spec(CelebrationId::FireworksEve).frames;
    for frame in frames {
        assert_eq!(frame.unicode[5..], frames[0].unicode[5..]);
        assert_eq!(frame.ascii[5..], frames[0].ascii[5..]);
    }
}

#[test]
fn fireworks_eve_colors_the_sky_the_tower_and_the_houses_apart() {
    assert_colors(
        CelebrationId::FireworksEve,
        [
            " A  A  A  A  A      T      A  A  A  A  A ",
            "  A  A A A  A    TTTTTTT    A  A A A  A  ",
            " A AAA A AAA A   T  T  T   A AAA A AAA A ",
            "  A  A A A  A    T  T  T    A  A A A  A  ",
            " A  A  A  A  A   TTTTTTT   A  A  A  A  A ",
            "  MMMM            T   T           MMMM   ",
            " MMMMMM  MMMMMM   T T T   MMMMM  MMMMMM  ",
            " MM  MM  M MM M   T   T   MM MM  M MM M  ",
            "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
        ],
    );
}

#[test]
fn midnight_at_100_by_30() {
    assert_eq!(
        snapshot(
            CelebrationId::FireworksEve,
            MIDNIGHT,
            &Settings::default(),
            true
        ),
        r"
╔ You won ══════════════════════════════════════════════════════════╗
║                        The game is solved.                        ║
║                ·      ·         ▲             ·                   ║
║               ·              ╔═════╗   ·                          ║
║                         ·  ( ║  │  ║ )          ·                 ║
║                   ·        ( ║  •  ║ )     ·                      ║
║                           ·  ╚═════╝  ·            ·              ║
║               ▄▄▄▄            │   │           ▄▄▄▄                ║
║              /▀▀▀▀\  /▀▀▀▀\   │ ■ │   /▀▀▀\  /▀▀▀▀\               ║
║              │■  ■│  │ ■■ │   │   │   │■ ■│  │ ■■ │               ║
║             ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄             ║
║                   Midnight over the snowy town                    ║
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
fn last_frame_of_fireworks_eve_at_100_by_30() {
    let last = spec(CelebrationId::FireworksEve).static_index();
    assert_eq!(
        snapshot(
            CelebrationId::FireworksEve,
            last,
            &Settings::default(),
            true
        ),
        r"
╔ You won ══════════════════════════════════════════════════════════╗
║                        The game is solved.                        ║
║              ·  \  │  /  ·      ▲      ·  \  │  /  ·              ║
║               •  \ │ /  •    ╔═════╗    •  \ │ /  •               ║
║              · ─── * ─── ·   ║  │  ║   · ─── * ─── ·              ║
║               •  / │ \  •    ║  •  ║    •  / │ \  •               ║
║              ·  /  ·  \  ·   ╚═════╝   ·  /  ·  \  ·              ║
║               ▄▄▄▄            │   │           ▄▄▄▄                ║
║              /▀▀▀▀\  /▀▀▀▀\   │ ■ │   /▀▀▀\  /▀▀▀▀\               ║
║              │■  ■│  │ ■■ │   │   │   │■ ■│  │ ■■ │               ║
║             ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄             ║
║                   Midnight over the snowy town                    ║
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
fn last_ascii_frame_of_fireworks_eve_at_100_by_30() {
    let last = spec(CelebrationId::FireworksEve).static_index();
    assert_eq!(
        snapshot(
            CelebrationId::FireworksEve,
            last,
            &Settings::default(),
            false
        ),
        r"
+ You won ----------------------------------------------------------+
|                        The game is solved.                        |
|              .  \  |  /  .      ^      .  \  |  /  .              |
|               o  \ | /  o    +=====+    o  \ | /  o               |
|              . --- * --- .   |  |  |   . --- * --- .              |
|               o  / | \  o    |  o  |    o  / | \  o               |
|              .  /  .  \  .   +=====+   .  /  .  \  .              |
|               ____            |   |           ____                |
|              /====\  /====\   | # |   /===\  /====\               |
|              |#  #|  | ## |   |   |   |# #|  | ## |               |
|             =========================================             |
|                   Midnight over the snowy town                    |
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

#[test]
fn only_the_panes_and_the_fire_of_eve_of_yule_change() {
    let frames = spec(CelebrationId::EveOfYule).frames;
    let resting = |row: usize, column: usize| match row {
        1..=4 => !(1..=9).contains(&column) && !(11..=19).contains(&column),
        5..=7 => !(26..=37).contains(&column),
        _ => true,
    };
    let room = |lines: &[&str]| -> String {
        let cells = lines.iter().enumerate().flat_map(|(row, line)| {
            let marks = line.chars().enumerate();
            marks.filter_map(move |(column, mark)| resting(row, column).then_some(mark))
        });
        cells.collect()
    };
    for frame in frames {
        assert_eq!(room(frame.unicode), room(frames[0].unicode));
        assert_eq!(room(frame.ascii), room(frames[0].ascii));
    }
}

#[test]
fn eve_of_yule_colors_the_panes_the_fire_and_the_stockings_apart_from_the_room() {
    assert_colors(
        CelebrationId::EveOfYule,
        [
            "MMMMMMMMMMMMMMMMMMMMM                    ",
            "MA A A A AMA A A A AM  MMMMMMMMMMMMMMMMMM",
            "MAAA A AAAMAAA A AAAM   MM T   T   T  MM ",
            "MA A A A AMA A A A AM   MM TT  TT  TT MM ",
            "M A  A  A M A  A  A M   MMMMMMMMMMMMMMMM ",
            "MMMMMMMMMMMMMMMMMMMMM   MM    A  A    MM ",
            "    MMM      MMM        MM   A AA A   MM ",
            "   MMMMM    MMMMMM      MM  A AAAA A  MM ",
            "   MMMMM    MMMMMM     MMM TTTTTTTTTT MMM",
        ],
    );
}

#[test]
fn snow_behind_the_window_of_eve_of_yule_at_100_by_30() {
    assert_eq!(
        snapshot(CelebrationId::EveOfYule, 0, &Settings::default(), true),
        r"
╔ You won ══════════════════════════════════════════════════════════╗
║                        The game is solved.                        ║
║             ╔═════════╤═════════╗                                 ║
║             ║ ·       │ ·       ║  ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄             ║
║             ║       · │       · ║   ▓▓ █   █   █  ▓▓              ║
║             ║     ·   │      ·  ║   ▓▓ █▄  █▄  █▄ ▓▓              ║
║             ║   ·     │    ·    ║   ▓▓▀▀▀▀▀▀▀▀▀▀▀▀▓▓              ║
║             ╚═════════╧═════════╝   ▓▓      (     ▓▓              ║
║                 •│•      •│•        ▓▓    ( ▲ )   ▓▓              ║
║                ┌─┼─┐    ┌─┼──┐      ▓▓   ( ▲▲▲ )  ▓▓              ║
║                └─┼─┘    └─┼──┘     ▄▄▄ (▄▄▄▄▄▄▄▄) ▄▄▄             ║
║                  By the fire on the Eve of Yule                   ║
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
fn last_frame_of_eve_of_yule_at_100_by_30() {
    let last = spec(CelebrationId::EveOfYule).static_index();
    assert_eq!(
        snapshot(CelebrationId::EveOfYule, last, &Settings::default(), true),
        r"
╔ You won ══════════════════════════════════════════════════════════╗
║                        The game is solved.                        ║
║             ╔═════════╤═════════╗                                 ║
║             ║· \ │ / ·│· \ │ / ·║  ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄             ║
║             ║•── * ──•│•── * ──•║   ▓▓ █   █   █  ▓▓              ║
║             ║· / │ \ ·│· / │ \ ·║   ▓▓ █▄  █▄  █▄ ▓▓              ║
║             ║ •  ·  • │ •  ·  • ║   ▓▓▀▀▀▀▀▀▀▀▀▀▀▀▓▓              ║
║             ╚═════════╧═════════╝   ▓▓    )  ▲    ▓▓              ║
║                 •│•      •│•        ▓▓   ( ▲▲ (   ▓▓              ║
║                ┌─┼─┐    ┌─┼──┐      ▓▓  ) ▲▲▲▲ )  ▓▓              ║
║                └─┼─┘    └─┼──┘     ▄▄▄ (▄▄▄▄▄▄▄▄) ▄▄▄             ║
║                  By the fire on the Eve of Yule                   ║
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
fn last_ascii_frame_of_eve_of_yule_at_100_by_30() {
    let last = spec(CelebrationId::EveOfYule).static_index();
    assert_eq!(
        snapshot(CelebrationId::EveOfYule, last, &Settings::default(), false),
        r"
+ You won ----------------------------------------------------------+
|                        The game is solved.                        |
|             +=========+=========+                                 |
|             |. \ | / .|. \ | / .|  ==================             |
|             |o-- * --o|o-- * --o|   ## H   H   H  ##              |
|             |. / | \ .|. / | \ .|   ## L_  L_  L_ ##              |
|             | o  .  o | o  .  o |   ##------------##              |
|             +=========+=========+   ##    )  ^    ##              |
|                 o|o      o|o        ##   ( ^^ (   ##              |
|                +-+-+    +-+--+      ##  ) ^^^^ )  ##              |
|                +-+-+    +-+--+     ___ (========) ___             |
|                  By the fire on the Eve of Yule                   |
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
