//! "Skaters on the Pond": two skaters glide across a frozen pond from opposite banks, leaving
//! skate trails beneath a starry winter sky, meet at the center to spin in a figure-eight, and
//! raise their arms in greeting.

mod glide;
#[cfg(test)]
mod tests;

use ratatui::layout::Rect;

use super::CelebrationFrame;
use super::scene::SceneArea;
use crate::theme::Token;

pub(super) use glide::GLIDE;

/// The sky keeps the accent color for stars and musical notes; the far snowy ridge and the near
/// bank sit muted around the bright pond and skaters.
pub(super) const AREAS: [SceneArea; 3] = [
    SceneArea::new(Rect::new(0, 2, 41, 1), Token::TextMuted),
    SceneArea::new(Rect::new(0, 3, 41, 5), Token::Text),
    SceneArea::new(Rect::new(0, 8, 41, 1), Token::TextMuted),
];

const SHORE: &str = "  ▄▄▄   ▲   ▄▄▄▄▄▄▄▄▄▄▄▄▄   ▲   ▄▄▄   ▲  ";
const SHORE_ASCII: &str = "  ___   ^   _____________   ^   ___   ^  ";
const BANK: &str = "▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄";
const BANK_ASCII: &str = "=========================================";

pub(super) const fn scene(
    sky: [&'static str; 2],
    shore: &'static str,
    pond: [&'static str; 5],
    bank: &'static str,
) -> [&'static str; 9] {
    let [s0, s1] = sky;
    let [p0, p1, p2, p3, p4] = pond;
    [s0, s1, shore, p0, p1, p2, p3, p4, bank]
}

pub(super) const fn unicode(sky: [&'static str; 2], pond: [&'static str; 5]) -> [&'static str; 9] {
    scene(sky, SHORE, pond, BANK)
}

pub(super) const fn ascii(sky: [&'static str; 2], pond: [&'static str; 5]) -> [&'static str; 9] {
    scene(sky, SHORE_ASCII, pond, BANK_ASCII)
}

/// Two skaters enter from the left and right banks and glide toward the center, trailing curved
/// skate marks behind them across the gleaming ice.
pub(super) const APPROACH: [CelebrationFrame; 10] = [
    CelebrationFrame {
        unicode: &unicode(
            [
                "   ·         *        ♪        ·         ",
                "       ·         ·        *         ·    ",
            ],
            [
                " ~○                                   ○~ ",
                " /|─                                 ─|\\ ",
                " / >                                 < \\ ",
                "                                         ",
                "                                         ",
            ],
        ),
        ascii: &ascii(
            [
                "   .         *        '        .         ",
                "       .         .        *         .    ",
            ],
            [
                " ~o                                   o~ ",
                " /|-                                 -|\\ ",
                " / >                                 < \\ ",
                "                                         ",
                "                                         ",
            ],
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "       ·         ·        *         ·    ",
                "   *        ♪         ·        ·     *   ",
            ],
            [
                "   ~○                               ○~   ",
                "   /|─                             ─|\\   ",
                "   / >                             < \\   ",
                " ─                                     ─ ",
                "                                         ",
            ],
        ),
        ascii: &ascii(
            [
                "       .         .        *         .    ",
                "   *        '         .        .     *   ",
            ],
            [
                "   ~o                               o~   ",
                "   /|-                             -|\\   ",
                "   / >                             < \\   ",
                " -                                     - ",
                "                                         ",
            ],
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "   *        ♪         ·        ·     *   ",
                " ·     ·        *          ♪       ·     ",
            ],
            [
                "     ~○                           ○~     ",
                "     /|─                         ─|\\     ",
                "     / >                         < \\     ",
                " ─ ·                                 · ─ ",
                "                                         ",
            ],
        ),
        ascii: &ascii(
            [
                "   *        '         .        .     *   ",
                " .     .        *          '       .     ",
            ],
            [
                "     ~o                           o~     ",
                "     /|-                         -|\\     ",
                "     / >                         < \\     ",
                " - .                                 . - ",
                "                                         ",
            ],
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                " ·     ·        *          ♪       ·     ",
                "    ·      *        ·         ·      *   ",
            ],
            [
                "       ~○                       ○~       ",
                "       /|─                     ─|\\       ",
                "       / >                     < \\       ",
                " ─ · ─                             ─ · ─ ",
                "     ·                             ·     ",
            ],
        ),
        ascii: &ascii(
            [
                " .     .        *          '       .     ",
                "    .      *        .         .      *   ",
            ],
            [
                "       ~o                       o~       ",
                "       /|-                     -|\\       ",
                "       / >                     < \\       ",
                " - . -                             - . - ",
                "     .                             .     ",
            ],
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "    ·      *        ·         ·      *   ",
                "  ♪     ·        ·     *          ·      ",
            ],
            [
                "         ~○                   ○~         ",
                "         /|─                 ─|\\         ",
                "         / >                 < \\         ",
                " ─ · ─ ─                         ─ ─ · ─ ",
                "     · ─                         ─ ·     ",
            ],
        ),
        ascii: &ascii(
            [
                "    .      *        .         .      *   ",
                "  '     .        .     *          .      ",
            ],
            [
                "         ~o                   o~         ",
                "         /|-                 -|\\         ",
                "         / >                 < \\         ",
                " - . - -                         - - . - ",
                "     . -                         - .     ",
            ],
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "  ♪     ·        ·     *          ·      ",
                "     *       ♪        ·     *         ·  ",
            ],
            [
                "           ~○               ○~           ",
                "           /|─             ─|\\           ",
                "           / >             < \\           ",
                " ─ · ─ ─ ─                     ─ ─ ─ · ─ ",
                "     · ─ ─                     ─ ─ ·     ",
            ],
        ),
        ascii: &ascii(
            [
                "  '     .        .     *          .      ",
                "     *       '        .     *         .  ",
            ],
            [
                "           ~o               o~           ",
                "           /|-             -|\\           ",
                "           / >             < \\           ",
                " - . - - -                     - - - . - ",
                "     . - -                     - - .     ",
            ],
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "     *       ♪        ·     *         ·  ",
                "  ·      ·        *       ♪        *     ",
            ],
            [
                "             ~○           ○~             ",
                "             /|─         ─|\\             ",
                "             / >         < \\             ",
                " ─ · ─ ─ ─ ─                 ─ ─ ─ ─ · ─ ",
                "     · ─ ─ ─                 ─ ─ ─ ·     ",
            ],
        ),
        ascii: &ascii(
            [
                "     *       '        .     *         .  ",
                "  .      .        *       '        *     ",
            ],
            [
                "             ~o           o~             ",
                "             /|-         -|\\             ",
                "             / >         < \\             ",
                " - . - - - -                 - - - - . - ",
                "     . - - -                 - - - .     ",
            ],
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "  ·      ·        *       ♪        *     ",
                "    *        ·       ·         ·      ♪  ",
            ],
            [
                "              ~○         ○~              ",
                "              /|─       ─|\\              ",
                "              / >       < \\              ",
                "  ─ · ─ ─ ─ ─ ─           ─ ─ ─ ─ ─ · ─  ",
                "      · ─ ─ ─             ─ ─ ─ ·        ",
            ],
        ),
        ascii: &ascii(
            [
                "  .      .        *       '        *     ",
                "    *        .       .         .      '  ",
            ],
            [
                "              ~o         o~              ",
                "              /|-       -|\\              ",
                "              / >       < \\              ",
                "  - . - - - - -           - - - - - . -  ",
                "      . - - -             - - - .        ",
            ],
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "    *        ·       ·         ·      ♪  ",
                "  ·    ♪         *        ·       *      ",
            ],
            [
                "               ~○       ○~               ",
                "               /|─     ─|\\               ",
                "               / >     < \\               ",
                "   ─ · ─ ─ ─ ─             ─ ─ ─ ─ · ─   ",
                "       · ─ ─ ─             ─ ─ ─ ·       ",
            ],
        ),
        ascii: &ascii(
            [
                "    *        .       .         .      '  ",
                "  .    '         *        .       *      ",
            ],
            [
                "               ~o       o~               ",
                "               /|-     -|\\               ",
                "               / >     < \\               ",
                "   - . - - - -             - - - - . -   ",
                "       . - - -             - - - .       ",
            ],
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "  ·    ♪         *        ·       *      ",
                "     ·     *         ♪        ·       ·  ",
            ],
            [
                "                ~○     ○~                ",
                "                /|─   ─|\\                ",
                "                / >   < \\                ",
                "    ─ · ─ ─ ─               ─ ─ ─ · ─    ",
                "        · ─ ─               ─ ─ ·        ",
            ],
        ),
        ascii: &ascii(
            [
                "  .    '         *        .       *      ",
                "     .     *         '        .       .  ",
            ],
            [
                "                ~o     o~                ",
                "                /|-   -|\\                ",
                "                / >   < \\                ",
                "    - . - - -               - - - . -    ",
                "        . - -               - - .        ",
            ],
        ),
    },
];
