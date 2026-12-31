//! "Paper Lanterns": a gondola with two guests comes from under a bridge, the lanterns above it light
//! one after another, and the guests take off their masks.

mod masks_up;

use ratatui::layout::Rect;

use super::scene::SceneArea;
use super::{CelebrationFrame, opening_then};
use crate::theme::Token;

use masks_up::MASKS_UP;

/// The whole ride.
pub(super) const FRAMES: [CelebrationFrame; UNDER_THE_BRIDGE.len() + MASKS_UP.len()] =
    opening_then(&UNDER_THE_BRIDGE, &MASKS_UP);

const LAST_FRAME: usize = FRAMES.len() - 1;

/// The bridge and the water stay dark behind the gondola, also the water in front of its hull; the lanterns and the moon keep the accent color.
pub(super) const AREAS: [SceneArea; 47] = [
    SceneArea::new(Rect::new(0, 2, 41, 5), Token::TextMuted),
    SceneArea::new(Rect::new(0, 7, 41, 2), Token::TextMuted),
    SceneArea::new(Rect::new(26, 6, 10, 2), Token::Text).during(0, 0),
    SceneArea::new(Rect::new(24, 6, 12, 2), Token::Text).during(1, 1),
    SceneArea::new(Rect::new(23, 6, 13, 2), Token::Text).during(2, 2),
    SceneArea::new(Rect::new(21, 6, 15, 2), Token::Text).during(3, 3),
    SceneArea::new(Rect::new(20, 6, 16, 2), Token::Text).during(4, 4),
    SceneArea::new(Rect::new(18, 6, 18, 2), Token::Text).during(5, 5),
    SceneArea::new(Rect::new(17, 6, 19, 2), Token::Text).during(6, 6),
    SceneArea::new(Rect::new(15, 6, 20, 2), Token::Text).during(7, 7),
    SceneArea::new(Rect::new(14, 6, 20, 2), Token::Text).during(8, 8),
    SceneArea::new(Rect::new(12, 6, 20, 2), Token::Text).during(9, 9),
    SceneArea::new(Rect::new(11, 6, 20, 2), Token::Text).during(10, LAST_FRAME),
    SceneArea::new(Rect::new(24, 7, 1, 1), Token::TextMuted).during(1, 1),
    SceneArea::new(Rect::new(21, 7, 1, 1), Token::TextMuted).during(3, 3),
    SceneArea::new(Rect::new(20, 7, 1, 1), Token::TextMuted).during(4, 4),
    SceneArea::new(Rect::new(18, 7, 1, 1), Token::TextMuted).during(5, 5),
    SceneArea::new(Rect::new(14, 7, 1, 1), Token::TextMuted).during(8, 8),
    SceneArea::new(Rect::new(11, 7, 1, 1), Token::TextMuted).during(10, LAST_FRAME),
    SceneArea::new(Rect::new(30, 5, 4, 1), Token::Text).during(0, 0),
    SceneArea::new(Rect::new(28, 5, 6, 1), Token::Text).during(1, 1),
    SceneArea::new(Rect::new(27, 5, 7, 1), Token::Text).during(2, 2),
    SceneArea::new(Rect::new(25, 5, 9, 1), Token::Text).during(3, 3),
    SceneArea::new(Rect::new(24, 5, 10, 1), Token::Text).during(4, 4),
    SceneArea::new(Rect::new(22, 5, 12, 1), Token::Text).during(5, 5),
    SceneArea::new(Rect::new(21, 5, 13, 1), Token::Text).during(6, 6),
    SceneArea::new(Rect::new(19, 5, 15, 1), Token::Text).during(7, 7),
    SceneArea::new(Rect::new(18, 5, 15, 1), Token::Text).during(8, 8),
    SceneArea::new(Rect::new(16, 5, 15, 1), Token::Text).during(9, 9),
    SceneArea::new(Rect::new(15, 5, 15, 1), Token::Text).during(10, LAST_FRAME),
    SceneArea::new(Rect::new(29, 4, 2, 1), Token::Text).during(7, 7),
    SceneArea::new(Rect::new(28, 4, 3, 1), Token::Text).during(8, 8),
    SceneArea::new(Rect::new(26, 4, 4, 1), Token::Text).during(9, 9),
    SceneArea::new(Rect::new(25, 4, 4, 1), Token::Text).during(10, LAST_FRAME),
    SceneArea::new(Rect::new(27, 5, 1, 1), Token::Accent).during(0, 0),
    SceneArea::new(Rect::new(25, 5, 1, 1), Token::Accent).during(1, 1),
    SceneArea::new(Rect::new(24, 5, 1, 1), Token::Accent).during(2, 2),
    SceneArea::new(Rect::new(6, 2, 1, 1), Token::Accent).during(2, LAST_FRAME),
    SceneArea::new(Rect::new(22, 5, 1, 1), Token::Accent).during(3, 3),
    SceneArea::new(Rect::new(21, 5, 1, 1), Token::Accent).during(4, 4),
    SceneArea::new(Rect::new(19, 5, 1, 1), Token::Accent).during(5, 5),
    SceneArea::new(Rect::new(18, 5, 1, 1), Token::Accent).during(6, 6),
    SceneArea::new(Rect::new(16, 5, 1, 1), Token::Accent).during(7, 7),
    SceneArea::new(Rect::new(15, 5, 1, 1), Token::Accent).during(8, 8),
    SceneArea::new(Rect::new(13, 5, 1, 1), Token::Accent).during(9, 9),
    SceneArea::new(Rect::new(12, 5, 1, 1), Token::Accent).during(10, LAST_FRAME),
    SceneArea::new(Rect::new(34, 2, 1, 1), Token::Accent).during(10, LAST_FRAME),
];

const ARCH: &str = "    ▄▄▄██████▀▀▀▀       ▀▀▀▀██████▄▄▄    ";
const ARCH_ASCII: &str = "    ___######\"\"\"\"       \"\"\"\"######___    ";

/// The sky and the lanterns above the arch of the bridge, the canal below it.
pub(super) const fn unicode(rows: [&'static str; 8]) -> [&'static str; 9] {
    let [r0, r1, r2, r4, r5, r6, r7, r8] = rows;
    [r0, r1, r2, ARCH, r4, r5, r6, r7, r8]
}

/// The same picture in plain ASCII.
pub(super) const fn ascii(rows: [&'static str; 8]) -> [&'static str; 9] {
    let [r0, r1, r2, r4, r5, r6, r7, r8] = rows;
    [r0, r1, r2, ARCH_ASCII, r4, r5, r6, r7, r8]
}

/// The gondola moves left while a lantern lights every second frame.
const UNDER_THE_BRIDGE: [CelebrationFrame; 11] = [
    CelebrationFrame {
        unicode: &unicode([
            "    ·               *       ·      ●     ",
            "            *                            ",
            "          ▄▄▄▄█████████████▄▄▄▄          ",
            "▄▄██████▀▀                     ▀▀██████▄▄",
            "██████▀                    ¤   ☻  ▀██████",
            "█████                     └┐▄▄▄█▄▄█▄█████",
            "█≈█≈ ≈≈  ≈≈≈  ≈≈  ≈≈≈≈  ≈≈ ▀████████≈█≈█ ",
            "  ≈≈≈   ≈≈≈≈   ≈≈≈   ≈≈≈   ≈≈≈≈   ≈≈≈    ",
        ]),
        ascii: &ascii([
            "    .               *       .      o     ",
            "            *                            ",
            "          ____#############____          ",
            "__######\"\"                     \"\"######__",
            "######\"                    *   @  \"######",
            "#####                     '.___#__#_#####",
            "#~#~ ~~  ~~~  ~~  ~~~~  ~~ \"########~#~# ",
            "  ~~~   ~~~~   ~~~   ~~~   ~~~~   ~~~    ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "    ·               *       ·      ●     ",
            "            *                            ",
            "          ▄▄▄▄█████████████▄▄▄▄          ",
            "▄▄██████▀▀                     ▀▀██████▄▄",
            "██████▀                  ¤   ☻  ☻ ▀██████",
            "█████                   └┐▄▄▄█▄▄█▄▄▄█████",
            "█≈█≈≈≈  ≈≈≈  ≈≈  ≈≈≈≈  ≈≈▀██████████ █≈█ ",
            "  ≈≈   ≈≈≈≈   ≈≈≈   ≈≈≈   ≈≈≈≈   ≈≈≈≈    ",
        ]),
        ascii: &ascii([
            "    .               *       .      o     ",
            "            *                            ",
            "          ____#############____          ",
            "__######\"\"                     \"\"######__",
            "######\"                  *   @  @ \"######",
            "#####                   '.___#__#___#####",
            "#~#~~~  ~~~  ~~  ~~~~  ~~\"########## #~# ",
            "  ~~   ~~~~   ~~~   ~~~   ~~~~   ~~~~    ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "    *               *       ·      ●     ",
            "            ·                            ",
            "      ¤   ▄▄▄▄█████████████▄▄▄▄          ",
            "▄▄██████▀▀                     ▀▀██████▄▄",
            "██████▀                 ¤   ☻  ☻  ▀██████",
            "█████                  └┐▄▄▄█▄▄█▄▄▄▄█████",
            "█≈█≈ ≈≈  ≈≈≈  ≈≈  ≈≈≈≈  ▀███████████≈█≈█ ",
            "  ≈≈≈   ≈≈≈≈   ≈≈≈   ≈≈≈   ≈≈≈≈   ≈≈≈    ",
        ]),
        ascii: &ascii([
            "    *               *       .      o     ",
            "            .                            ",
            "      *   ____#############____          ",
            "__######\"\"                     \"\"######__",
            "######\"                 *   @  @  \"######",
            "#####                  '.___#__#____#####",
            "#~#~ ~~  ~~~  ~~  ~~~~  \"###########~#~# ",
            "  ~~~   ~~~~   ~~~   ~~~   ~~~~   ~~~    ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "    *               ·       ·      ●     ",
            "            ·                            ",
            "      ¤   ▄▄▄▄█████████████▄▄▄▄          ",
            "▄▄██████▀▀                     ▀▀██████▄▄",
            "██████▀               ¤   ☻  ☻    ▀██████",
            "█████                └┐▄▄▄█▄▄█▄▄▄▄▄▄█████",
            "█≈█≈≈≈  ≈≈≈  ≈≈  ≈≈≈≈≈▀█████████████ █≈█ ",
            "  ≈≈   ≈≈≈≈   ≈≈≈   ≈≈≈   ≈≈≈≈   ≈≈≈≈    ",
        ]),
        ascii: &ascii([
            "    *               .       .      o     ",
            "            .                            ",
            "      *   ____#############____          ",
            "__######\"\"                     \"\"######__",
            "######\"               *   @  @    \"######",
            "#####                '.___#__#______#####",
            "#~#~~~  ~~~  ~~  ~~~~~\"############# #~# ",
            "  ~~   ~~~~   ~~~   ~~~   ~~~~   ~~~~    ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "    ·               ·       ·      ●     ",
            "             ¤                           ",
            "      ¤   ▄▄▄▄█████████████▄▄▄▄          ",
            "▄▄██████▀▀                     ▀▀██████▄▄",
            "██████▀              ¤   ☻  ☻     ▀██████",
            "█████               └┐▄▄▄█▄▄█▄▄▄▄▄▄██████",
            "█≈█≈ ≈≈  ≈≈≈  ≈≈  ≈≈≈▀██████████████≈█≈█ ",
            "  ≈≈≈   ≈≈≈≈   ≈≈≈   ≈≈≈   ≈≈≈≈   ≈≈≈    ",
        ]),
        ascii: &ascii([
            "    .               .       .      o     ",
            "             *                           ",
            "      *   ____#############____          ",
            "__######\"\"                     \"\"######__",
            "######\"              *   @  @     \"######",
            "#####               '.___#__#______######",
            "#~#~ ~~  ~~~  ~~  ~~~\"##############~#~# ",
            "  ~~~   ~~~~   ~~~   ~~~   ~~~~   ~~~    ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "    ·               ·       ·      ●     ",
            "             ¤                           ",
            "      ¤   ▄▄▄▄█████████████▄▄▄▄          ",
            "▄▄██████▀▀                     ▀▀██████▄▄",
            "██████▀            ¤   ☻  ☻     /█▀██████",
            "█████             └┐▄▄▄█▄▄█▄▄▄▄▄▄█▄▄█████",
            "█≈█≈≈≈  ≈≈≈  ≈≈  ≈≈▀████████████████ █≈█ ",
            "  ≈≈   ≈≈≈≈   ≈≈≈   ≈≈≈   ≈≈≈≈   ≈≈≈≈    ",
        ]),
        ascii: &ascii([
            "    .               .       .      o     ",
            "             *                           ",
            "      *   ____#############____          ",
            "__######\"\"                     \"\"######__",
            "######\"            *   @  @     /#\"######",
            "#####             '.___#__#______#__#####",
            "#~#~~~  ~~~  ~~  ~~\"################ #~# ",
            "  ~~   ~~~~   ~~~   ~~~   ~~~~   ~~~~    ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "    ·               *       ·      ●     ",
            "             ¤      ¤                    ",
            "      ¤   ▄▄▄▄█████████████▄▄▄▄          ",
            "▄▄██████▀▀                     ▀▀██████▄▄",
            r"██████▀           ¤   ☻  ☻     /█\▀██████",
            "█████            └┐▄▄▄█▄▄█▄▄▄▄▄▄█▄▄┌█████",
            "█≈█≈ ≈≈  ≈≈≈  ≈≈  ▀█████████████████≈█≈█ ",
            "  ≈≈≈   ≈≈≈≈   ≈≈≈   ≈≈≈   ≈≈≈≈   ≈≈≈    ",
        ]),
        ascii: &ascii([
            "    .               *       .      o     ",
            "             *      *                    ",
            "      *   ____#############____          ",
            "__######\"\"                     \"\"######__",
            "######\"           *   @  @     /#\\\"######",
            "#####            '.___#__#______#__.#####",
            "#~#~ ~~  ~~~  ~~  \"#################~#~# ",
            "  ~~~   ~~~~   ~~~   ~~~   ~~~~   ~~~    ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "    ·               *       ·      ●     ",
            "             ¤      ¤                    ",
            "      ¤   ▄▄▄▄█████████████▄▄▄▄          ",
            "▄▄██████▀▀                    ☻▀▀██████▄▄",
            r"██████▀         ¤   ☻  ☻     /█\  ▀██████",
            "█████          └┐▄▄▄█▄▄█▄▄▄▄▄▄█▄▄┌┘ █████",
            "█≈█≈≈≈  ≈≈≈  ≈≈ ▀██████████████████≈ █≈█ ",
            "  ≈≈   ≈≈≈≈   ≈≈≈   ≈≈≈   ≈≈≈≈   ≈≈≈≈    ",
        ]),
        ascii: &ascii([
            "    .               *       .      o     ",
            "             *      *                    ",
            "      *   ____#############____          ",
            "__######\"\"                    @\"\"######__",
            "######\"         *   @  @     /#\\  \"######",
            "#####          '.___#__#______#__.' #####",
            "#~#~~~  ~~~  ~~ \"##################~ #~# ",
            "  ~~   ~~~~   ~~~   ~~~   ~~~~   ~~~~    ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "    ·               *       ·      ●     ",
            "             ¤      ¤      ¤             ",
            "      ¤   ▄▄▄▄█████████████▄▄▄▄          ",
            "▄▄██████▀▀                   ☻ ▀▀██████▄▄",
            r"██████▀        ¤   ☻  ☻     /█\   ▀██████",
            "█████         └┐▄▄▄█▄▄█▄▄▄▄▄▄█▄▄┌┘  █████",
            "█≈█≈ ≈≈  ≈≈≈  ≈▀██████████████████≈ ≈█≈█ ",
            "  ≈≈≈   ≈≈≈≈   ≈≈≈   ≈≈≈   ≈≈≈≈   ≈≈≈    ",
        ]),
        ascii: &ascii([
            "    .               *       .      o     ",
            "             *      *      *             ",
            "      *   ____#############____          ",
            "__######\"\"                   @ \"\"######__",
            "######\"        *   @  @     /#\\   \"######",
            "#####         '.___#__#______#__.'  #####",
            "#~#~ ~~  ~~~  ~\"##################~ ~#~# ",
            "  ~~~   ~~~~   ~~~   ~~~   ~~~~   ~~~    ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "    ·               ·       ·      ●     ",
            "             ¤      ¤      ¤             ",
            "      ¤   ▄▄▄▄█████████████▄▄▄▄          ",
            "▄▄██████▀▀                 ☻   ▀▀██████▄▄",
            r"██████▀      ¤   ☻  ☻     /█\     ▀██████",
            "█████       └┐▄▄▄█▄▄█▄▄▄▄▄▄█▄▄┌┘    █████",
            "█≈█≈≈≈  ≈≈≈  ▀██████████████████≈≈ ≈ █≈█ ",
            "  ≈≈   ≈≈≈≈   ≈≈≈   ≈≈≈   ≈≈≈≈   ≈≈≈≈    ",
        ]),
        ascii: &ascii([
            "    .               .       .      o     ",
            "             *      *      *             ",
            "      *   ____#############____          ",
            "__######\"\"                 @   \"\"######__",
            "######\"      *   @  @     /#\\     \"######",
            "#####       '.___#__#______#__.'    #####",
            "#~#~~~  ~~~  \"##################~~ ~ #~# ",
            "  ~~   ~~~~   ~~~   ~~~   ~~~~   ~~~~    ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "    ·               ·       ·      ●     ",
            "             ¤      ¤      ¤             ",
            "      ¤   ▄▄▄▄█████████████▄▄▄▄   ¤      ",
            "▄▄██████▀▀                ☻    ▀▀██████▄▄",
            r"██████▀     ¤   ☻  ☻     /█\      ▀██████",
            "█████      └┐▄▄▄█▄▄█▄▄▄▄▄▄█▄▄┌┘     █████",
            "█≈█≈ ≈≈  ≈≈≈▀██████████████████  ≈≈ ≈█≈█ ",
            "  ≈≈≈   ≈≈≈≈   ≈≈≈   ≈≈≈   ≈≈≈≈   ≈≈≈    ",
        ]),
        ascii: &ascii([
            "    .               .       .      o     ",
            "             *      *      *             ",
            "      *   ____#############____   *      ",
            "__######\"\"                @    \"\"######__",
            "######\"     *   @  @     /#\\      \"######",
            "#####      '.___#__#______#__.'     #####",
            "#~#~ ~~  ~~~\"##################  ~~ ~#~# ",
            "  ~~~   ~~~~   ~~~   ~~~   ~~~~   ~~~    ",
        ]),
    },
];
