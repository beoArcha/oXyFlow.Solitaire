//! "Make Room": the ribbon across the avenue tears, a float with a dancer rolls in under the bunting,
//! and the feathers of the dancer open.

mod float_in;

use ratatui::layout::Rect;

use super::scene::SceneArea;
use super::{CelebrationFrame, opening_then};
use crate::theme::Token;

use float_in::FLOAT_IN;

/// From the ribbon to the open feathers.
pub(super) const FRAMES: [CelebrationFrame; RIBBON.len() + FLOAT_IN.len()] =
    opening_then(&RIBBON, &FLOAT_IN);

const LAST_FRAME: usize = FRAMES.len() - 1;

/// The crowd and the ground stay behind the float; the feathers and the bunting keep the accent color.
pub(super) const AREAS: [SceneArea; 13] = [
    SceneArea::new(Rect::new(0, 6, 4, 2), Token::TextMuted),
    SceneArea::new(Rect::new(37, 6, 4, 2), Token::TextMuted),
    SceneArea::new(Rect::new(0, 8, 41, 1), Token::TextMuted),
    SceneArea::new(Rect::new(0, 5, 3, 3), Token::Text).during(4, 4),
    SceneArea::new(Rect::new(0, 5, 7, 3), Token::Text).during(5, 5),
    SceneArea::new(Rect::new(0, 5, 10, 3), Token::Text).during(6, 6),
    SceneArea::new(Rect::new(0, 5, 13, 3), Token::Text).during(7, 7),
    SceneArea::new(Rect::new(0, 5, 16, 3), Token::Text).during(8, 8),
    SceneArea::new(Rect::new(0, 5, 19, 3), Token::Text).during(9, 9),
    SceneArea::new(Rect::new(4, 5, 17, 3), Token::Text).during(10, 10),
    SceneArea::new(Rect::new(6, 5, 19, 3), Token::Text).during(11, 11),
    SceneArea::new(Rect::new(9, 5, 19, 3), Token::Text).during(12, 12),
    SceneArea::new(Rect::new(11, 5, 19, 3), Token::Text).during(13, LAST_FRAME),
];

const BUNTING: &str = "▼ ▼ ▼ ▼ ▼ ▼ ▼ ▼ ▼ ▼ ▼ ▼ ▼ ▼ ▼ ▼ ▼ ▼ ▼ ▼ ▼";
const BUNTING_ASCII: &str = "V V V V V V V V V V V V V V V V V V V V V";
const GROUND: &str = "▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀";
const GROUND_ASCII: &str = "=========================================";

/// The avenue between the bunting and the ground.
pub(super) const fn unicode(rows: [&'static str; 7]) -> [&'static str; 9] {
    let [r1, r2, r3, r4, r5, r6, r7] = rows;
    [BUNTING, r1, r2, r3, r4, r5, r6, r7, GROUND]
}

/// The same picture in plain ASCII.
pub(super) const fn ascii(rows: [&'static str; 7]) -> [&'static str; 9] {
    let [r1, r2, r3, r4, r5, r6, r7] = rows;
    [BUNTING_ASCII, r1, r2, r3, r4, r5, r6, r7, GROUND_ASCII]
}

/// The ribbon tears from the middle and the float comes in from the left.
const RIBBON: [CelebrationFrame; 10] = [
    CelebrationFrame {
        unicode: &unicode([
            "                                         ",
            "                                         ",
            "                                         ",
            "                                         ",
            "     │                             │     ",
            " ☺ ☺ │≈≈∞≈≈∞≈≈∞≈≈∞≈≈∞≈≈∞≈≈∞≈≈∞≈≈∞≈≈│ ☺ ☺ ",
            " ▒▒▒ │                             │ ▒▒▒ ",
        ]),
        ascii: &ascii([
            "                                         ",
            "                                         ",
            "                                         ",
            "                                         ",
            "     |                             |     ",
            " o o |~~8~~8~~8~~8~~8~~8~~8~~8~~8~~| o o ",
            " ::: |                             | ::: ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "                                         ",
            "                                         ",
            "                                         ",
            "                                         ",
            "     │                             │     ",
            " ☺ ☺ │≈≈∞≈≈∞≈≈∞≈≈∞   ∞≈≈∞≈≈∞≈≈∞≈≈│   ☺ ☺ ",
            " ▒▒▒ │            ≈   ≈            │ ▒▒▒ ",
        ]),
        ascii: &ascii([
            "                                         ",
            "                                         ",
            "                                         ",
            "                                         ",
            "     |                             |     ",
            " o o |~~8~~8~~8~~8   8~~8~~8~~8~~|   o o ",
            " ::: |            ~   ~            | ::: ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "                                         ",
            "                                         ",
            "                                         ",
            "                                         ",
            "     │                             │     ",
            " ☺ ☺ │≈≈∞≈≈∞               ∞≈≈∞≈≈│   ☺ ☺ ",
            " ▒▒▒ │       ≈∞≈         ≈∞≈       │ ▒▒▒ ",
        ]),
        ascii: &ascii([
            "                                         ",
            "                                         ",
            "                                         ",
            "                                         ",
            "     |                             |     ",
            " o o |~~8~~8               8~~8~~|   o o ",
            " ::: |       ~8~         ~8~       | ::: ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "                                         ",
            "                                         ",
            "                                         ",
            "                                         ",
            "     │                             │     ",
            " ☺ ☺ │≈                           ≈│ ☺ ☺ ",
            " ▒▒▒ │∞≈≈                       ≈≈∞│ ▒▒▒ ",
        ]),
        ascii: &ascii([
            "                                         ",
            "                                         ",
            "                                         ",
            "                                         ",
            "     |                             |     ",
            " o o |~                           ~| o o ",
            " ::: |8~~                       ~~8| ::: ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "                    ▪                    ",
            "               ·            ·            ",
            "                                  ▪      ",
            "                                         ",
            "▄▄                                       ",
            " ◊█☺                                 ☺ ☺ ",
            "O)▀▒                                 ▒▒▒ ",
        ]),
        ascii: &ascii([
            "                    +                    ",
            "               .            .            ",
            "                                  +      ",
            "                                         ",
            "__                                       ",
            " *#o                                 o o ",
            "O)\":                                 ::: ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "        ·                                ",
            "                     ▪                   ",
            "               ·            ·            ",
            "                                 ▪       ",
            "▄▄▄▄▄                                    ",
            "◊☺◊☺◊█                               ☺ ☺ ",
            "▀▀(O)▀                               ▒▒▒ ",
        ]),
        ascii: &ascii([
            "        .                                ",
            "                     +                   ",
            "               .            .            ",
            "                                 +       ",
            "_____                                    ",
            "*o*o*#                               o o ",
            "\"\"(O)\"                               ::: ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "                                         ",
            "▲        ·                               ",
            "|/                   ▪                   ",
            "☻             ·            ·             ",
            r"█\▄▄▄▄▄▄                                 ",
            " ◊ ◊ ◊ ◊█                            ☺ ☺ ",
            "▀▀▀▀▀(O)▀                            ▒▒▒ ",
        ]),
        ascii: &ascii([
            "                                         ",
            "^        .                               ",
            "|/                   +                   ",
            "@             .            .             ",
            r"#\______                                 ",
            " * * * *#                            o o ",
            "\"\"\"\"\"(O)\"                            ::: ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "                                  ▪      ",
            "   ▲                                     ",
            r"  \|/    ·                               ",
            "   ☻                ▪                    ",
            r"▄▄/█\▄▄▄▄▄▄                              ",
            "◊☺◊☺◊ ◊ ◊ ◊█                         ☺ ☺ ",
            "▀▀▀▀▀▀▀▀(O)▀                         ▒▒▒ ",
        ]),
        ascii: &ascii([
            "                                  +      ",
            "   ^                                     ",
            r"  \|/    .                               ",
            "   @                +                    ",
            r"__/#\______                              ",
            "*o*o* * * *#                         o o ",
            "\"\"\"\"\"\"\"\"(O)\"                         ::: ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "               ·            ·            ",
            "      ▲                           ▪      ",
            r"     \|/                                 ",
            "      ☻ ·                                ",
            r"▄▄▄▄▄/█\▄▄▄▄▄▄                           ",
            " ◊ ◊ ◊ ◊ ◊ ◊ ◊█                      ☺ ☺ ",
            "(O)▀▀▀▀▀▀▀▀(O)▀                      ▒▒▒ ",
        ]),
        ascii: &ascii([
            "               .            .            ",
            "      ^                           +      ",
            r"     \|/                                 ",
            "      @ .                                ",
            r"_____/#\______                           ",
            " * * * * * * *#                      o o ",
            "(O)\"\"\"\"\"\"\"\"(O)\"                      ::: ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "                     ▪                   ",
            "         ▲     ·            ·            ",
            r"        \|/                      ▪       ",
            "         ☻                               ",
            r"  ▄▄▄▄▄▄/█\▄▄▄▄▄▄                        ",
            " █◊☺◊ ◊ ◊ ◊ ◊ ◊ ◊█                   ☺ ☺ ",
            " ▀▀(O)▀▀▀▀▀▀▀▀(O)▀                   ▒▒▒ ",
        ]),
        ascii: &ascii([
            "                     +                   ",
            "         ^     .            .            ",
            r"        \|/                      +       ",
            "         @                               ",
            r"  ______/#\______                        ",
            " #*o* * * * * * *#                   o o ",
            " \"\"(O)\"\"\"\"\"\"\"\"(O)\"                   ::: ",
        ]),
    },
];
