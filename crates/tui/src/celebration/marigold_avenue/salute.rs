//! The last bars of the parade: all sticks up between two rockets.

use super::drummers::{ALL_UP, ALL_UP_ASCII};
use super::{CelebrationFrame, ascii, unicode};

/// All sticks stay up while a rocket leaves on the left and then on the right.
pub(super) const SALUTE: [CelebrationFrame; 5] = [
    CelebrationFrame {
        unicode: &unicode(
            [
                "                                         ",
                "        ▪       ▄▄▄           ·          ",
                "   │           █████   ▄▄▄               ",
            ],
            ALL_UP,
        ),
        ascii: &ascii(
            [
                "                                         ",
                "        +       ___           .          ",
                "   |           #####   ___               ",
            ],
            ALL_UP_ASCII,
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "                                         ",
                "   ·            ▄▄▄                      ",
                "         ▪     █████   ▄▄▄     ·     │   ",
            ],
            ALL_UP,
        ),
        ascii: &ascii(
            [
                "                                         ",
                "   .            ___                      ",
                "         +     #####   ___     .     |   ",
            ],
            ALL_UP_ASCII,
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                "   ·                                     ",
                "  ·*·           ▄▄▄                  ·   ",
                "   ·           █████   ▄▄▄               ",
            ],
            ALL_UP,
        ),
        ascii: &ascii(
            [
                "   .                                     ",
                "  .*.           ___                  .   ",
                "   .           #####   ___               ",
            ],
            ALL_UP_ASCII,
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                " · * ·  ▪                     ·      ·   ",
                " * ☼ *          ▄▄▄                 ·*·  ",
                " · * ·         █████   ▄▄▄           ·   ",
            ],
            ALL_UP,
        ),
        ascii: &ascii(
            [
                " . * .  +                     .      .   ",
                " * * *          ___                 .*.  ",
                " . * .         #####   ___           .   ",
            ],
            ALL_UP_ASCII,
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            [
                " · * ·        ·           ·        · * · ",
                " * ☼ *  ▪       ▄▄▄             ▪  * ☼ * ",
                " · * ·   ·     █████   ▄▄▄     ·   · * · ",
            ],
            ALL_UP,
        ),
        ascii: &ascii(
            [
                " . * .        .           .        . * . ",
                " * * *  +       ___             +  * * * ",
                " . * .   .     #####   ___     .   . * . ",
            ],
            ALL_UP_ASCII,
        ),
    },
];
