//! "Marigold Avenue": one drummer, then three, then five play their way down the sambadrome in front of
//! the round hills; at the end they all raise their sticks while rockets burst at both ends.

mod drummers;
mod salute;

use ratatui::layout::Rect;

use super::scene::SceneArea;
use super::{CelebrationFrame, opening_then};
use crate::theme::Token;

use drummers::{
    FIVE_FIRST_BEAT, FIVE_FIRST_BEAT_ASCII, FIVE_SECOND_BEAT, FIVE_SECOND_BEAT_ASCII,
    ONE_FIRST_BEAT, ONE_FIRST_BEAT_ASCII, ONE_SECOND_BEAT, ONE_SECOND_BEAT_ASCII, THREE_FIRST_BEAT,
    THREE_FIRST_BEAT_ASCII, THREE_SECOND_BEAT, THREE_SECOND_BEAT_ASCII,
};
use salute::SALUTE;

/// The whole parade.
pub(super) const FRAMES: [CelebrationFrame; PARADE.len() + SALUTE.len()] =
    opening_then(&PARADE, &SALUTE);

/// The hills and the ground stay behind the dancers; the drums and the confetti keep the accent color.
pub(super) const AREAS: [SceneArea; 4] = [
    SceneArea::new(Rect::new(14, 1, 15, 2), Token::TextMuted),
    SceneArea::new(Rect::new(0, 3, 41, 1), Token::TextMuted),
    SceneArea::new(Rect::new(0, 4, 41, 2), Token::Text),
    SceneArea::new(Rect::new(0, 8, 41, 1), Token::TextMuted),
];

const HILLS: &str = "▄▄▄▄▄▄▄▄▄▄▄▄▄▄███████▄█████▄▄▄▄▄▄▄▄▄▄▄▄▄▄";
const HILLS_ASCII: &str = "______________#######_#####______________";
const GROUND: &str = "▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀";
const GROUND_ASCII: &str = "=========================================";

/// The sky above the hills and the line of drummers below them.
const fn scene(
    sky: [&'static str; 3],
    hills: &'static str,
    line: [&'static str; 4],
    ground: &'static str,
) -> [&'static str; 9] {
    let [s0, s1, s2] = sky;
    let [l0, l1, l2, l3] = line;
    [s0, s1, s2, hills, l0, l1, l2, l3, ground]
}

pub(super) const fn unicode(sky: [&'static str; 3], line: [&'static str; 4]) -> [&'static str; 9] {
    scene(sky, HILLS, line, GROUND)
}

pub(super) const fn ascii(sky: [&'static str; 3], line: [&'static str; 4]) -> [&'static str; 9] {
    scene(sky, HILLS_ASCII, line, GROUND_ASCII)
}

/// The drummers come in and raise their sticks in turns, half of them on each beat.
const PARADE: [CelebrationFrame; 15] = [
    CelebrationFrame {
        unicode: &unicode(
            [
                "   ·                                     ",
                "                ▄▄▄                      ",
                "               █████   ▄▄▄               ",
            ],
            ONE_FIRST_BEAT,
        ),
        ascii: &ascii(
            [
                "   .                                     ",
                "                ___                      ",
                "               #####   ___               ",
            ],
            ONE_FIRST_BEAT_ASCII,
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "                                         ",
                "   ·            ▄▄▄                      ",
                "               █████   ▄▄▄               ",
            ],
            ONE_SECOND_BEAT,
        ),
        ascii: &ascii(
            [
                "                                         ",
                "   .            ___                      ",
                "               #####   ___               ",
            ],
            ONE_SECOND_BEAT_ASCII,
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "                                         ",
                "                ▄▄▄                      ",
                "    ·          █████   ▄▄▄               ",
            ],
            ONE_FIRST_BEAT,
        ),
        ascii: &ascii(
            [
                "                                         ",
                "                ___                      ",
                "    .          #####   ___               ",
            ],
            ONE_FIRST_BEAT_ASCII,
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "                                         ",
                "        ▪       ▄▄▄                      ",
                "               █████   ▄▄▄               ",
            ],
            ONE_SECOND_BEAT,
        ),
        ascii: &ascii(
            [
                "                                         ",
                "        +       ___                      ",
                "               #####   ___               ",
            ],
            ONE_SECOND_BEAT_ASCII,
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "   ·                                     ",
                "                ▄▄▄                      ",
                "         ▪     █████   ▄▄▄               ",
            ],
            THREE_FIRST_BEAT,
        ),
        ascii: &ascii(
            [
                "   .                                     ",
                "                ___                      ",
                "         +     #####   ___               ",
            ],
            THREE_FIRST_BEAT_ASCII,
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "                                         ",
                "   ·        ♪   ▄▄▄                      ",
                "               █████   ▄▄▄               ",
            ],
            THREE_SECOND_BEAT,
        ),
        ascii: &ascii(
            [
                "                                         ",
                "   .        '   ___                      ",
                "               #####   ___               ",
            ],
            THREE_SECOND_BEAT_ASCII,
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "        ▪                                ",
                "                ▄▄▄                      ",
                "    ·          █████   ▄▄▄               ",
            ],
            THREE_FIRST_BEAT,
        ),
        ascii: &ascii(
            [
                "        +                                ",
                "                ___                      ",
                "    .          #####   ___               ",
            ],
            THREE_FIRST_BEAT_ASCII,
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "                                 ·       ",
                "        ▪   ♪   ▄▄▄                      ",
                "               █████   ▄▄▄               ",
            ],
            THREE_SECOND_BEAT,
        ),
        ascii: &ascii(
            [
                "                                 .       ",
                "        +   '   ___                      ",
                "               #####   ___               ",
            ],
            THREE_SECOND_BEAT_ASCII,
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "   ·                           ♫         ",
                "                ▄▄▄              ·       ",
                "         ▪     █████   ▄▄▄               ",
            ],
            THREE_FIRST_BEAT,
        ),
        ascii: &ascii(
            [
                "   .                           \"         ",
                "                ___              .       ",
                "         +     #####   ___               ",
            ],
            THREE_FIRST_BEAT_ASCII,
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "                                     ▪   ",
                "   ·        ♪   ▄▄▄                      ",
                "               █████   ▄▄▄        ·      ",
            ],
            FIVE_FIRST_BEAT,
        ),
        ascii: &ascii(
            [
                "                                     +   ",
                "   .        '   ___                      ",
                "               #####   ___        .      ",
            ],
            FIVE_FIRST_BEAT_ASCII,
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "        ▪                      ♫         ",
                "                ▄▄▄                  ▪   ",
                "    ·          █████   ▄▄▄               ",
            ],
            FIVE_SECOND_BEAT,
        ),
        ascii: &ascii(
            [
                "        +                      \"         ",
                "                ___                  +   ",
                "    .          #####   ___               ",
            ],
            FIVE_SECOND_BEAT_ASCII,
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "                                 ·       ",
                "      ♪ ▪   ♪   ▄▄▄                      ",
                "               █████   ▄▄▄            ▪  ",
            ],
            FIVE_FIRST_BEAT,
        ),
        ascii: &ascii(
            [
                "                                 .       ",
                "      ' +   '   ___                      ",
                "               #####   ___            +  ",
            ],
            FIVE_FIRST_BEAT_ASCII,
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "   ·                           ♫         ",
                "                ▄▄▄              ·       ",
                "         ▪     █████   ▄▄▄     ·         ",
            ],
            FIVE_SECOND_BEAT,
        ),
        ascii: &ascii(
            [
                "   .                           \"         ",
                "                ___              .       ",
                "         +     #####   ___     .         ",
            ],
            FIVE_SECOND_BEAT_ASCII,
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "                                     ▪   ",
                "   ·  ♪     ♪   ▄▄▄                      ",
                "               █████   ▄▄▄        ·      ",
            ],
            FIVE_FIRST_BEAT,
        ),
        ascii: &ascii(
            [
                "                                     +   ",
                "   .  '     '   ___                      ",
                "               #####   ___        .      ",
            ],
            FIVE_FIRST_BEAT_ASCII,
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "        ▪                     ·♫         ",
                "                ▄▄▄                  ▪   ",
                "    ·          █████   ▄▄▄         ♪     ",
            ],
            FIVE_SECOND_BEAT,
        ),
        ascii: &ascii(
            [
                "        +                     .\"         ",
                "                ___                  +   ",
                "    .          #####   ___         '     ",
            ],
            FIVE_SECOND_BEAT_ASCII,
        ),
    },
];
