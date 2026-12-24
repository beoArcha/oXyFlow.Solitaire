//! "Eve of Yule": a fire burns under three stockings, two presents wait below the window, and behind
//! its panes snow falls until the rockets go up. Only the panes and the fire change.

mod fireworks;

use ratatui::layout::Rect;

use super::CelebrationFrame;
use super::scene::SceneArea;
use crate::theme::Token;

pub(super) use fireworks::FIREWORKS;

/// The room is dark but for what is alight, the panes and the fire; the stockings and the log stand
/// out before it.
pub(super) const AREAS: [SceneArea; 6] = [
    SceneArea::new(Rect::new(0, 0, 41, 9), Token::TextMuted),
    SceneArea::new(Rect::new(1, 1, 9, 4), Token::Accent),
    SceneArea::new(Rect::new(11, 1, 9, 4), Token::Accent),
    SceneArea::new(Rect::new(26, 5, 12, 3), Token::Accent),
    SceneArea::new(Rect::new(27, 2, 11, 2), Token::Text),
    SceneArea::new(Rect::new(27, 8, 10, 1), Token::Text),
];

const WINDOW_TOP: &str = "╔═════════╤═════════╗                    ";
const HEARTH: &str = "   └─┼─┘    └─┼──┘     ▄▄▄ (▄▄▄▄▄▄▄▄) ▄▄▄";
const WINDOW_TOP_ASCII: &str = "+=========+=========+                    ";
const HEARTH_ASCII: &str = "   +-+-+    +-+--+     ___ (========) ___";

/// The three shapes of the flames, two frames each in turn.
const FIRE: [[&str; 3]; 3] = [
    [
        "╚═════════╧═════════╝   ▓▓      (     ▓▓ ",
        "    •│•      •│•        ▓▓    ( ▲ )   ▓▓ ",
        "   ┌─┼─┐    ┌─┼──┐      ▓▓   ( ▲▲▲ )  ▓▓ ",
    ],
    [
        "╚═════════╧═════════╝   ▓▓     ▲ )    ▓▓ ",
        "    •│•      •│•        ▓▓    ) ▲▲ (  ▓▓ ",
        "   ┌─┼─┐    ┌─┼──┐      ▓▓   ( ▲▲▲▲ ) ▓▓ ",
    ],
    [
        "╚═════════╧═════════╝   ▓▓    )  ▲    ▓▓ ",
        "    •│•      •│•        ▓▓   ( ▲▲ (   ▓▓ ",
        "   ┌─┼─┐    ┌─┼──┐      ▓▓  ) ▲▲▲▲ )  ▓▓ ",
    ],
];

const FIRE_ASCII: [[&str; 3]; 3] = [
    [
        "+=========+=========+   ##      (     ## ",
        "    o|o      o|o        ##    ( ^ )   ## ",
        "   +-+-+    +-+--+      ##   ( ^^^ )  ## ",
    ],
    [
        "+=========+=========+   ##     ^ )    ## ",
        "    o|o      o|o        ##    ) ^^ (  ## ",
        "   +-+-+    +-+--+      ##   ( ^^^^ ) ## ",
    ],
    [
        "+=========+=========+   ##    )  ^    ## ",
        "    o|o      o|o        ##   ( ^^ (   ## ",
        "   +-+-+    +-+--+      ##  ) ^^^^ )  ## ",
    ],
];

const fn picture(
    top: &'static str,
    window: [&'static str; 4],
    fire: [&'static str; 3],
    hearth: &'static str,
) -> [&'static str; 9] {
    let [first, second, third, fourth] = window;
    let [tips, flames, embers] = fire;
    [
        top, first, second, third, fourth, tips, flames, embers, hearth,
    ]
}

const fn unicode(fire: usize, window: [&'static str; 4]) -> [&'static str; 9] {
    picture(WINDOW_TOP, window, FIRE[fire], HEARTH)
}

const fn ascii(fire: usize, window: [&'static str; 4]) -> [&'static str; 9] {
    picture(WINDOW_TOP_ASCII, window, FIRE_ASCII[fire], HEARTH_ASCII)
}

/// Snow falls behind both panes; the first rocket climbs in the last two frames.
pub(super) const SNOWFALL: [CelebrationFrame; 9] = [
    CelebrationFrame {
        unicode: &unicode(
            0,
            [
                "║ ·       │ ·       ║  ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄",
                "║       · │       · ║   ▓▓ █   █   █  ▓▓ ",
                "║     ·   │      ·  ║   ▓▓ █▄  █▄  █▄ ▓▓ ",
                "║   ·     │    ·    ║   ▓▓▀▀▀▀▀▀▀▀▀▀▀▀▓▓ ",
            ],
        ),
        ascii: &ascii(
            0,
            [
                "| .       | .       |  ==================",
                "|       . |       . |   ## H   H   H  ## ",
                "|     .   |      .  |   ## L_  L_  L_ ## ",
                "|   .     |    .    |   ##------------## ",
            ],
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            0,
            [
                "║    ·    │     ·   ║  ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄",
                "║  ·      │  ·      ║   ▓▓ █   █   █  ▓▓ ",
                "║        ·│        ·║   ▓▓ █▄  █▄  █▄ ▓▓ ",
                "║      ·  │       · ║   ▓▓▀▀▀▀▀▀▀▀▀▀▀▀▓▓ ",
            ],
        ),
        ascii: &ascii(
            0,
            [
                "|    .    |     .   |  ==================",
                "|  .      |  .      |   ## H   H   H  ## ",
                "|        .|        .|   ## L_  L_  L_ ## ",
                "|      .  |       . |   ##------------## ",
            ],
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            1,
            [
                "║     ·   │      ·  ║  ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄",
                "║   ·     │    ·    ║   ▓▓ █   █   █  ▓▓ ",
                "║ ·       │ ·       ║   ▓▓ █▄  █▄  █▄ ▓▓ ",
                "║       · │       · ║   ▓▓▀▀▀▀▀▀▀▀▀▀▀▀▓▓ ",
            ],
        ),
        ascii: &ascii(
            1,
            [
                "|     .   |      .  |  ==================",
                "|   .     |    .    |   ## H   H   H  ## ",
                "| .       | .       |   ## L_  L_  L_ ## ",
                "|       . |       . |   ##------------## ",
            ],
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            1,
            [
                "║        ·│        ·║  ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄",
                "║      ·  │       · ║   ▓▓ █   █   █  ▓▓ ",
                "║    ·    │     ·   ║   ▓▓ █▄  █▄  █▄ ▓▓ ",
                "║  ·      │  ·      ║   ▓▓▀▀▀▀▀▀▀▀▀▀▀▀▓▓ ",
            ],
        ),
        ascii: &ascii(
            1,
            [
                "|        .|        .|  ==================",
                "|      .  |       . |   ## H   H   H  ## ",
                "|    .    |     .   |   ## L_  L_  L_ ## ",
                "|  .      |  .      |   ##------------## ",
            ],
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            2,
            [
                "║ ·       │ ·       ║  ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄",
                "║       · │       · ║   ▓▓ █   █   █  ▓▓ ",
                "║     ·   │      ·  ║   ▓▓ █▄  █▄  █▄ ▓▓ ",
                "║   ·     │    ·    ║   ▓▓▀▀▀▀▀▀▀▀▀▀▀▀▓▓ ",
            ],
        ),
        ascii: &ascii(
            2,
            [
                "| .       | .       |  ==================",
                "|       . |       . |   ## H   H   H  ## ",
                "|     .   |      .  |   ## L_  L_  L_ ## ",
                "|   .     |    .    |   ##------------## ",
            ],
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            2,
            [
                "║    ·    │     ·   ║  ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄",
                "║  ·      │  ·      ║   ▓▓ █   █   █  ▓▓ ",
                "║        ·│        ·║   ▓▓ █▄  █▄  █▄ ▓▓ ",
                "║      ·  │       · ║   ▓▓▀▀▀▀▀▀▀▀▀▀▀▀▓▓ ",
            ],
        ),
        ascii: &ascii(
            2,
            [
                "|    .    |     .   |  ==================",
                "|  .      |  .      |   ## H   H   H  ## ",
                "|        .|        .|   ## L_  L_  L_ ## ",
                "|      .  |       . |   ##------------## ",
            ],
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            0,
            [
                "║     ·   │      ·  ║  ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄",
                "║   ·     │    ·    ║   ▓▓ █   █   █  ▓▓ ",
                "║ ·       │ ·       ║   ▓▓ █▄  █▄  █▄ ▓▓ ",
                "║       · │       · ║   ▓▓▀▀▀▀▀▀▀▀▀▀▀▀▓▓ ",
            ],
        ),
        ascii: &ascii(
            0,
            [
                "|     .   |      .  |  ==================",
                "|   .     |    .    |   ## H   H   H  ## ",
                "| .       | .       |   ## L_  L_  L_ ## ",
                "|       . |       . |   ##------------## ",
            ],
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            0,
            [
                "║        ·│        ·║  ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄",
                "║      ·  │       · ║   ▓▓ █   █   █  ▓▓ ",
                "║    ·    │     ·   ║   ▓▓ █▄  █▄  █▄ ▓▓ ",
                "║  · ▲    │  ·      ║   ▓▓▀▀▀▀▀▀▀▀▀▀▀▀▓▓ ",
            ],
        ),
        ascii: &ascii(
            0,
            [
                "|        .|        .|  ==================",
                "|      .  |       . |   ## H   H   H  ## ",
                "|    .    |     .   |   ## L_  L_  L_ ## ",
                "|  . ^    |  .      |   ##------------## ",
            ],
        ),
    },
    CelebrationFrame {
        unicode: &unicode(
            1,
            [
                "║ ·       │ ·       ║  ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄",
                "║    ▲  · │       · ║   ▓▓ █   █   █  ▓▓ ",
                "║    │·   │      ·  ║   ▓▓ █▄  █▄  █▄ ▓▓ ",
                "║   ·     │    ·    ║   ▓▓▀▀▀▀▀▀▀▀▀▀▀▀▓▓ ",
            ],
        ),
        ascii: &ascii(
            1,
            [
                "| .       | .       |  ==================",
                "|    ^  . |       . |   ## H   H   H  ## ",
                "|    |.   |      .  |   ## L_  L_  L_ ## ",
                "|   .     |    .    |   ##------------## ",
            ],
        ),
    },
];
