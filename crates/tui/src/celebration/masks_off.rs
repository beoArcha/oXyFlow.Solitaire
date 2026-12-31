//! "Masks Off": a great mask winks as the clock strikes twelve, then it flies up and four guests of a
//! ball take off their own masks and throw them into the air.

mod unmasking;

use ratatui::layout::Rect;

use super::scene::SceneArea;
use super::{CelebrationFrame, opening_then};
use crate::theme::Token;

use unmasking::UNMASKING;

/// From the first stroke of midnight to the last thrown mask.
pub(super) const FRAMES: [CelebrationFrame; MIDNIGHT.len() + UNMASKING.len()] =
    opening_then(&MIDNIGHT, &UNMASKING);

const LAST_FRAME: usize = FRAMES.len() - 1;

/// The candles and the floor stay behind the guests; the masks and the confetti keep the accent color.
pub(super) const AREAS: [SceneArea; 17] = [
    SceneArea::new(Rect::new(0, 4, 5, 4), Token::TextMuted),
    SceneArea::new(Rect::new(36, 4, 5, 4), Token::TextMuted),
    SceneArea::new(Rect::new(0, 8, 41, 1), Token::TextMuted),
    SceneArea::new(Rect::new(8, 3, 3, 1), Token::Text).during(10, LAST_FRAME),
    SceneArea::new(Rect::new(30, 3, 3, 1), Token::Text).during(10, LAST_FRAME),
    SceneArea::new(Rect::new(7, 4, 11, 2), Token::Text).during(10, LAST_FRAME),
    SceneArea::new(Rect::new(23, 4, 11, 2), Token::Text).during(10, LAST_FRAME),
    SceneArea::new(Rect::new(7, 6, 5, 2), Token::Text).during(10, LAST_FRAME),
    SceneArea::new(Rect::new(29, 6, 5, 2), Token::Text).during(10, LAST_FRAME),
    SceneArea::new(Rect::new(9, 4, 1, 1), Token::Accent).during(10, 13),
    SceneArea::new(Rect::new(15, 4, 1, 1), Token::Accent).during(10, 13),
    SceneArea::new(Rect::new(25, 4, 1, 1), Token::Accent).during(10, 13),
    SceneArea::new(Rect::new(31, 4, 1, 1), Token::Accent).during(10, 13),
    SceneArea::new(Rect::new(7, 5, 1, 1), Token::Accent).during(14, 15),
    SceneArea::new(Rect::new(17, 5, 1, 1), Token::Accent).during(14, 15),
    SceneArea::new(Rect::new(23, 5, 1, 1), Token::Accent).during(14, 15),
    SceneArea::new(Rect::new(33, 5, 1, 1), Token::Accent).during(14, 15),
];

const FLOOR: &str = "▒ ▒ ▒ ▒ ▒ ▒ ▒ ▒ ▒ ▒ ▒ ▒ ▒ ▒ ▒ ▒ ▒ ▒ ▒ ▒ ▒";
const FLOOR_ASCII: &str = ": : : : : : : : : : : : : : : : : : : : :";

/// The hall above its tiled floor.
pub(super) const fn unicode(rows: [&'static str; 8]) -> [&'static str; 9] {
    let [r0, r1, r2, r3, r4, r5, r6, r7] = rows;
    [r0, r1, r2, r3, r4, r5, r6, r7, FLOOR]
}

/// The same picture in plain ASCII.
pub(super) const fn ascii(rows: [&'static str; 8]) -> [&'static str; 9] {
    let [r0, r1, r2, r3, r4, r5, r6, r7] = rows;
    [r0, r1, r2, r3, r4, r5, r6, r7, FLOOR_ASCII]
}

/// The clock counts to twelve, the great mask winks and then rises.
const MIDNIGHT: [CelebrationFrame; 10] = [
    CelebrationFrame {
        unicode: &unicode([
            r"                 \  │  /                 ",
            r"              ▀▄  \ │ /  ▄▀              ",
            r"       ███▄    ▄▄▄ \│/ ▄▄▄    ▄███       ",
            "☼ ☼ ☼  ██████▄██████▄██████▄██████  ☼ ☼ ☼",
            "│ │ │   ███▀    ▀███████▀    ▀███   │ │ │",
            "└─┼─┘   ▀███▄▄   ▄█████▄   ▄▄███▀   └─┼─┘",
            "  │      ▀██████████▀██████████▀      │  ",
            " ─┴─       ▀████▀▀     ▀▀████▀       ─┴─ ",
        ]),
        ascii: &ascii([
            r"                 \  |  /                 ",
            "              \"_  \\ | /  _\"              ",
            r"       ###_    ___ \|/ ___    _###       ",
            "* * *  ######_######_######_######  * * *",
            "| | |   ###\"    \"#######\"    \"###   | | |",
            "'-+-'   \"###__   _#####_   __###\"   '-+-'",
            "  |      \"##########\"##########\"      |  ",
            " -+-       \"####\"\"     \"\"####\"       -+- ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            r"     X           \  │  /                 ",
            r"              ▀▄  \ │ /  ▄▀              ",
            r"       ███▄    ▄▄▄ \│/ ▄▄▄    ▄███       ",
            "* ☼ *  ██████▄██████▄██████▄██████  * ☼ *",
            "│ │ │   ███▀    ▀███████▀    ▀███   │ │ │",
            "└─┼─┘   ▀███▄▄   ▄█████▄   ▄▄███▀   └─┼─┘",
            "  │      ▀██████████▀██████████▀      │  ",
            " ─┴─       ▀████▀▀     ▀▀████▀       ─┴─ ",
        ]),
        ascii: &ascii([
            r"     X           \  |  /                 ",
            "              \"_  \\ | /  _\"              ",
            r"       ###_    ___ \|/ ___    _###       ",
            "* * *  ######_######_######_######  * * *",
            "| | |   ###\"    \"#######\"    \"###   | | |",
            "'-+-'   \"###__   _#####_   __###\"   '-+-'",
            "  |      \"##########\"##########\"      |  ",
            " -+-       \"####\"\"     \"\"####\"       -+- ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            r"     XI          \  │  /                 ",
            r"              ▀▄  \ │ /  ▄▀              ",
            r"       ███▄    ▄▄▄ \│/ ▄▄▄    ▄███       ",
            "☼ ☼ ☼  ██████▄██████▄██████▄██████  ☼ ☼ ☼",
            "│ │ │   ███▀    ▀███████▀    ▀███   │ │ │",
            "└─┼─┘   ▀███▄▄   ▄█████▄   ▄▄███▀   └─┼─┘",
            "  │      ▀██████████▀██████████▀      │  ",
            " ─┴─       ▀████▀▀     ▀▀████▀       ─┴─ ",
        ]),
        ascii: &ascii([
            r"     XI          \  |  /                 ",
            "              \"_  \\ | /  _\"              ",
            r"       ###_    ___ \|/ ___    _###       ",
            "* * *  ######_######_######_######  * * *",
            "| | |   ###\"    \"#######\"    \"###   | | |",
            "'-+-'   \"###__   _#####_   __###\"   '-+-'",
            "  |      \"##########\"##########\"      |  ",
            " -+-       \"####\"\"     \"\"####\"       -+- ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            r"   ♪ XII ♪       \  │  /                 ",
            r"              ▀▄  \ │ /  ▄▀              ",
            r"       ███▄    ▄▄▄ \│/ ▄▄▄    ▄███       ",
            "* ☼ *  ██████▄██████▄██████▄██████  * ☼ *",
            "│ │ │   ███▀    ▀███████▀    ▀███   │ │ │",
            "└─┼─┘   ▀███▄▄   ▄█████▄   ▄▄███▀   └─┼─┘",
            "  │      ▀██████████▀██████████▀      │  ",
            " ─┴─       ▀████▀▀     ▀▀████▀       ─┴─ ",
        ]),
        ascii: &ascii([
            r"   ' XII '       \  |  /                 ",
            "              \"_  \\ | /  _\"              ",
            r"       ###_    ___ \|/ ___    _###       ",
            "* * *  ######_######_######_######  * * *",
            "| | |   ###\"    \"#######\"    \"###   | | |",
            "'-+-'   \"###__   _#####_   __###\"   '-+-'",
            "  |      \"##########\"##########\"      |  ",
            " -+-       \"####\"\"     \"\"####\"       -+- ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            r"  ♪  XII  ♪      \  │  /                 ",
            r"              ▀▄  \ │ /  ▄▀              ",
            r"       ███▄    ▄▄▄ \│/ ▄▄▄    ▄███       ",
            "☼ ☼ ☼  ██████▄██████▄██████▄██████  ☼ ☼ ☼",
            "│ │ │   ███▀    ▀█████████████▀██   │ │ │",
            "└─┼─┘   ▀███▄▄   ▄█████▄▄▄▄▄▄▄██▀   └─┼─┘",
            "  │      ▀██████████▀██████████▀      │  ",
            " ─┴─       ▀████▀▀     ▀▀████▀       ─┴─ ",
        ]),
        ascii: &ascii([
            r"  '  XII  '      \  |  /                 ",
            "              \"_  \\ | /  _\"              ",
            r"       ###_    ___ \|/ ___    _###       ",
            "* * *  ######_######_######_######  * * *",
            "| | |   ###\"    \"#############\"##   | | |",
            "'-+-'   \"###__   _#####_______##\"   '-+-'",
            "  |      \"##########\"##########\"      |  ",
            " -+-       \"####\"\"     \"\"####\"       -+- ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            r"   ♪ XII ♪       \  │  /                 ",
            r"              ▀▄  \ │ /  ▄▀              ",
            r"       ███▄    ▄▄▄ \│/ ▄▄▄    ▄███       ",
            "* ☼ *  ██████▄██████▄██████▄██████  * ☼ *",
            "│ │ │   ███▀    ▀█████████████▀██   │ │ │",
            "└─┼─┘   ▀███▄▄   ▄█████▄▄▄▄▄▄▄██▀   └─┼─┘",
            "  │      ▀██████████▀██████████▀      │  ",
            " ─┴─       ▀████▀▀     ▀▀████▀       ─┴─ ",
        ]),
        ascii: &ascii([
            r"   ' XII '       \  |  /                 ",
            "              \"_  \\ | /  _\"              ",
            r"       ###_    ___ \|/ ___    _###       ",
            "* * *  ######_######_######_######  * * *",
            "| | |   ###\"    \"#############\"##   | | |",
            "'-+-'   \"###__   _#####_______##\"   '-+-'",
            "  |      \"##########\"##########\"      |  ",
            " -+-       \"####\"\"     \"\"####\"       -+- ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            r"  ♪  XII  ♪      \  │  /                 ",
            r"              ▀▄  \ │ /  ▄▀              ",
            r"       ███▄    ▄▄▄ \│/ ▄▄▄    ▄███       ",
            "☼ ☼ ☼  ██████▄██████▄██████▄██████  ☼ ☼ ☼",
            "│ │ │   ███▀    ▀███████▀    ▀███   │ │ │",
            "└─┼─┘   ▀███▄▄   ▄█████▄   ▄▄███▀   └─┼─┘",
            "  │      ▀██████████▀██████████▀      │  ",
            " ─┴─       ▀████▀▀     ▀▀████▀       ─┴─ ",
        ]),
        ascii: &ascii([
            r"  '  XII  '      \  |  /                 ",
            "              \"_  \\ | /  _\"              ",
            r"       ###_    ___ \|/ ___    _###       ",
            "* * *  ######_######_######_######  * * *",
            "| | |   ###\"    \"#######\"    \"###   | | |",
            "'-+-'   \"###__   _#####_   __###\"   '-+-'",
            "  |      \"##########\"##########\"      |  ",
            " -+-       \"####\"\"     \"\"####\"       -+- ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            r"   ♪ XII ♪       \  │  /                 ",
            r"              ▀▄  \ │ /  ▄▀              ",
            r"       ███▄    ▄▄▄ \│/ ▄▄▄    ▄███       ",
            "* ☼ *  ██████▄██████▄██████▄██████  * ☼ *",
            "│ │ │   ███▀    ▀███████▀    ▀███   │ │ │",
            "└─┼─┘   ▀███▄▄   ▄█████▄   ▄▄███▀   └─┼─┘",
            "  │      ▀██████████▀██████████▀      │  ",
            " ─┴─       ▀████▀▀     ▀▀████▀       ─┴─ ",
        ]),
        ascii: &ascii([
            r"   ' XII '       \  |  /                 ",
            "              \"_  \\ | /  _\"              ",
            r"       ###_    ___ \|/ ___    _###       ",
            "* * *  ######_######_######_######  * * *",
            "| | |   ###\"    \"#######\"    \"###   | | |",
            "'-+-'   \"###__   _#####_   __###\"   '-+-'",
            "  |      \"##########\"##########\"      |  ",
            " -+-       \"####\"\"     \"\"####\"       -+- ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "                                         ",
            "                                         ",
            "              ██▄▄ ▄▄▄ ▄▄██              ",
            "☼ ☼ ☼         ██▀▀▀███▀▀▀██         ☼ ☼ ☼",
            "│ │ │          ▀█▄▄███▄▄█▀          │ │ │",
            "└─┼─┘            ▀▀   ▀▀            └─┼─┘",
            "  │                                   │  ",
            " ─┴─                                 ─┴─ ",
        ]),
        ascii: &ascii([
            "                                         ",
            "                                         ",
            "              ##__ ___ __##              ",
            "* * *         ##\"\"\"###\"\"\"##         * * *",
            "| | |          \"#__###__#\"          | | |",
            "'-+-'            \"\"   \"\"            '-+-'",
            "  |                                   |  ",
            " -+-                                 -+- ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "                                         ",
            "              ██▄▄ ▄▄▄ ▄▄██              ",
            "              ██▀▀▀███▀▀▀██              ",
            "* ☼ *          ▀█▄▄███▄▄█▀          * ☼ *",
            "│ │ │            ▀▀   ▀▀            │ │ │",
            "└─┼─┘                               └─┼─┘",
            "  │                                   │  ",
            " ─┴─                                 ─┴─ ",
        ]),
        ascii: &ascii([
            "                                         ",
            "              ##__ ___ __##              ",
            "              ##\"\"\"###\"\"\"##              ",
            "* * *          \"#__###__#\"          * * *",
            "| | |            \"\"   \"\"            | | |",
            "'-+-'                               '-+-'",
            "  |                                   |  ",
            " -+-                                 -+- ",
        ]),
    },
];
