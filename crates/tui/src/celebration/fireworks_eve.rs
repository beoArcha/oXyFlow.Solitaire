//! "Fireworks Eve": the last seconds before midnight on a clock over a town in snow, then rockets left
//! and right of the tower. Only the sky changes from frame to frame; the town below it stays.

mod bursts;

use ratatui::layout::Rect;

use super::CelebrationFrame;
use super::scene::SceneArea;
use crate::theme::Token;

pub(super) use bursts::BURSTS;

/// The clock tower and the snow on the ground stand out against the darker houses; the sky keeps the
/// color of every celebration.
pub(super) const AREAS: [SceneArea; 5] = [
    SceneArea::new(Rect::new(20, 0, 1, 1), Token::Text),
    SceneArea::new(Rect::new(17, 1, 7, 7), Token::Text),
    SceneArea::new(Rect::new(0, 5, 17, 3), Token::TextMuted),
    SceneArea::new(Rect::new(24, 5, 17, 3), Token::TextMuted),
    SceneArea::new(Rect::new(0, 8, 41, 1), Token::Text),
];

const TOWN: [&str; 4] = [
    "  ▄▄▄▄            │   │           ▄▄▄▄   ",
    r" /▀▀▀▀\  /▀▀▀▀\   │ ■ │   /▀▀▀\  /▀▀▀▀\  ",
    " │■  ■│  │ ■■ │   │   │   │■ ■│  │ ■■ │  ",
    "▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄",
];

const TOWN_ASCII: [&str; 4] = [
    "  ____            |   |           ____   ",
    r" /====\  /====\   | # |   /===\  /====\  ",
    " |#  #|  | ## |   |   |   |# #|  | ## |  ",
    "=========================================",
];

const fn picture(sky: [&'static str; 5], town: [&'static str; 4]) -> [&'static str; 9] {
    let [first, second, third, fourth, fifth] = sky;
    let [roofs, walls, windows, ground] = town;
    [
        first, second, third, fourth, fifth, roofs, walls, windows, ground,
    ]
}

const fn unicode(sky: [&'static str; 5]) -> [&'static str; 9] {
    picture(sky, TOWN)
}

const fn ascii(sky: [&'static str; 5]) -> [&'static str; 9] {
    picture(sky, TOWN_ASCII)
}

/// Snow falls while the hand goes from nine to twelve; the bell rings at midnight and the first rocket
/// leaves the ground.
pub(super) const LAST_SECONDS: [CelebrationFrame; 9] = [
    CelebrationFrame {
        unicode: &unicode([
            "  ·                 ▲      ·             ",
            "            ·    ╔═════╗            ·    ",
            "      ·          ║     ║       ·         ",
            "              ·  ║──•  ║  ·            · ",
            "   ·      ·      ╚═════╝          ·      ",
        ]),
        ascii: &ascii([
            "  .                 ^      .             ",
            "            .    +=====+            .    ",
            "      .          |     |       .         ",
            "              .  |--o  |  .            . ",
            "   .      .      +=====+          .      ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "    ·      ·        ▲              ·     ",
            "   ·             ╔═════╗    ·            ",
            "             ·   ║     ║             ·   ",
            "       ·         ║──•  ║        ·        ",
            "               · ╚═════╝   ·            ·",
        ]),
        ascii: &ascii([
            "    .      .        ^              .     ",
            "   .             +=====+    .            ",
            "             .   |     |             .   ",
            "       .         |--o  |        .        ",
            "               . +=====+   .            .",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "              ·     ▲     ·            · ",
            "   ·      ·      ╔═════╗          ·      ",
            "  ·              ║     ║   ·             ",
            "            ·    ║──•  ║            ·    ",
            "      ·          ╚═════╝       ·         ",
        ]),
        ascii: &ascii([
            "              .     ^     .            . ",
            "   .      .      +=====+          .      ",
            "  .              |     |   .             ",
            "            .    |--o  |            .    ",
            "      .          +=====+       .         ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "       ·            ▲           ·        ",
            "               · ╔═════╗   ·            ·",
            r"    ·      ·     ║ \   ║           ·     ",
            "   ·             ║  •  ║    ·            ",
            "             ·   ╚═════╝             ·   ",
        ]),
        ascii: &ascii([
            "       .            ^           .        ",
            "               . +=====+   .            .",
            r"    .      .     | \   |           .     ",
            "   .             |  o  |    .            ",
            "             .   +=====+             .   ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "            ·       ▲               ·    ",
            "      ·          ╔═════╗       ·         ",
            r"              ·  ║ \   ║  ·            · ",
            "   ·      ·      ║  •  ║          ·      ",
            "  ·              ╚═════╝   ·             ",
        ]),
        ascii: &ascii([
            "            .       ^               .    ",
            "      .          +=====+       .         ",
            r"              .  | \   |  .            . ",
            "   .      .      |  o  |          .      ",
            "  .              +=====+   .             ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "   ·                ▲       ·            ",
            "             ·   ╔═════╗             ·   ",
            r"       ·         ║ \   ║        ·        ",
            "               · ║  •  ║   ·            ·",
            "    ·      ·     ╚═════╝           ·     ",
        ]),
        ascii: &ascii([
            "   .                ^       .            ",
            "             .   +=====+             .   ",
            r"       .         | \   |        .        ",
            "               . |  o  |   .            .",
            "    .      .     +=====+           .     ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "   ·      ·         ▲             ·      ",
            "  ·              ╔═════╗   ·             ",
            "            ·  ( ║  │  ║ )          ·    ",
            "      ·        ( ║  •  ║ )     ·         ",
            "              ·  ╚═════╝  ·            · ",
        ]),
        ascii: &ascii([
            "   .      .         ^             .      ",
            "  .              +=====+   .             ",
            "            .  ( |  |  | )          .    ",
            "      .        ( |  o  | )     .         ",
            "              .  +=====+  .            . ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "               ·    ▲      ·            ·",
            "    ·      ·     ╔═════╗           ·     ",
            "   ·             ║  │  ║    ·            ",
            "             ·   ║  •  ║             ·   ",
            "       ·         ╚═════╝        ·        ",
        ]),
        ascii: &ascii([
            "               .    ^      .            .",
            "    .      .     +=====+           .     ",
            "   .             |  |  |    .            ",
            "             .   |  o  |             .   ",
            "       .         +=====+        .        ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "      ·             ▲          ·         ",
            "              ·  ╔═════╗  ·            · ",
            "   ·      ·    ( ║  │  ║ )        ·      ",
            "  ·    ▲       ( ║  •  ║ ) ·             ",
            "       │    ·    ╚═════╝            ·    ",
        ]),
        ascii: &ascii([
            "      .             ^          .         ",
            "              .  +=====+  .            . ",
            "   .      .    ( |  |  | )        .      ",
            "  .    ^       ( |  o  | ) .             ",
            "       |    .    +=====+            .    ",
        ]),
    },
];
