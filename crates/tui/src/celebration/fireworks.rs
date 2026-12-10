//! Firework frames shown on every win: data only.

use super::CelebrationFrame;

/// The frame that stays on the screen after playback and is the only one under reduced motion.
pub(super) const FULL_BURST: CelebrationFrame = CelebrationFrame {
    unicode: &[
        r"     \ │ /   ·  \   │   /  ·   \ │ /     ",
        r"   ─── * ───  •   \ │ /   •  ─── * ───   ",
        r"     / │ \  ·  ──── * ────  ·  / │ \     ",
        r"   •   ·   •  •   / │ \   •  •   ·   •   ",
        r"    ·     ·  ·  /   │   \  ·  ·     ·    ",
    ],
    ascii: &[
        r"     \ | /   .  \   |   /  .   \ | /     ",
        r"   --- * ---  o   \ | /   o  --- * ---   ",
        r"     / | \  .  ---- * ----  .  / | \     ",
        r"   o   .   o  o   / | \   o  o   .   o   ",
        r"    .     .  .  /   |   \  .  .     .    ",
    ],
};

/// Two rockets burst and fall one after the other, then three burst together and end on [`FULL_BURST`].
pub(super) const FIREWORKS: [CelebrationFrame; 12] = [
    CelebrationFrame {
        unicode: &[
            "                                         ",
            "                                         ",
            "                                         ",
            "       ▲                                 ",
            "       │                                 ",
        ],
        ascii: &[
            "                                         ",
            "                                         ",
            "                                         ",
            "       ^                                 ",
            "       |                                 ",
        ],
    },
    CelebrationFrame {
        unicode: &[
            "                                         ",
            "                                         ",
            "       ▲                                 ",
            "       │                                 ",
            "       ·                                 ",
        ],
        ascii: &[
            "                                         ",
            "                                         ",
            "       ^                                 ",
            "       |                                 ",
            "       .                                 ",
        ],
    },
    CelebrationFrame {
        unicode: &[
            "                                         ",
            r"     \ │ /                               ",
            "    ── * ──                              ",
            r"     / │ \                               ",
            "                                         ",
        ],
        ascii: &[
            "                                         ",
            r"     \ | /                               ",
            "    -- * --                              ",
            r"     / | \                               ",
            "                                         ",
        ],
    },
    CelebrationFrame {
        unicode: &[
            r" ·  \  │  /  ·                           ",
            r"  •  \ │ /  •                            ",
            " · ─── * ─── ·                           ",
            r"  •  / │ \  •                    ▲       ",
            r" ·  /  │  \  ·                   │       ",
        ],
        ascii: &[
            r" .  \  |  /  .                           ",
            r"  o  \ | /  o                            ",
            " . --- * --- .                           ",
            r"  o  / | \  o                    ^       ",
            r" .  /  |  \  .                   |       ",
        ],
    },
    CelebrationFrame {
        unicode: &[
            "                                         ",
            "  ·  ·   ·  ·                            ",
            " •  •  ·  •  •                   ▲       ",
            "  •  ·   ·  •                    │       ",
            " ·     •     ·                   ·       ",
        ],
        ascii: &[
            "                                         ",
            "  .  .   .  .                            ",
            " o  o  .  o  o                   ^       ",
            "  o  .   .  o                    |       ",
            " .     o     .                   .       ",
        ],
    },
    CelebrationFrame {
        unicode: &[
            "                                         ",
            r"                               \ │ /     ",
            "  ·         ·                 ── * ──    ",
            r" ·  ·  ·  ·  ·                 / │ \     ",
            "  •  ·   ·  •                            ",
        ],
        ascii: &[
            "                                         ",
            r"                               \ | /     ",
            "  .         .                 -- * --    ",
            r" .  .  .  .  .                 / | \     ",
            "  o  .   .  o                            ",
        ],
    },
    CelebrationFrame {
        unicode: &[
            r"                           ·  \  │  /  · ",
            r"                            •  \ │ /  •  ",
            "                           · ─── * ─── · ",
            r"                            •  / │ \  •  ",
            r" ·  ·     ·  ·             ·  /  │  \  · ",
        ],
        ascii: &[
            r"                           .  \  |  /  . ",
            r"                            o  \ | /  o  ",
            "                           . --- * --- . ",
            r"                            o  / | \  o  ",
            r" .  .     .  .             .  /  |  \  . ",
        ],
    },
    CelebrationFrame {
        unicode: &[
            "                                         ",
            "                            ·  ·   ·  ·  ",
            "                           •  •  ·  •  • ",
            "                    ▲       •  ·   ·  •  ",
            "                    │      ·     •     · ",
        ],
        ascii: &[
            "                                         ",
            "                            .  .   .  .  ",
            "                           o  o  .  o  o ",
            "                    ^       o  .   .  o  ",
            "                    |      .     o     . ",
        ],
    },
    CelebrationFrame {
        unicode: &[
            "                                         ",
            "                                         ",
            "                    ▲       ·         ·  ",
            "                    │      ·  ·  ·  ·  · ",
            "                    ·       •  ·   ·  •  ",
        ],
        ascii: &[
            "                                         ",
            "                                         ",
            "                    ^       .         .  ",
            "                    |      .  .  .  .  . ",
            "                    .       o  .   .  o  ",
        ],
    },
    CelebrationFrame {
        unicode: &[
            "                                         ",
            r"                  \ │ /                  ",
            "       ▲         ── * ──         ▲       ",
            r"       │          / │ \          │       ",
            "       ·                   ·  ·  ·  ·  · ",
        ],
        ascii: &[
            "                                         ",
            r"                  \ | /                  ",
            "       ^         -- * --         ^       ",
            r"       |          / | \          |       ",
            "       .                   .  .  .  .  . ",
        ],
    },
    CelebrationFrame {
        unicode: &[
            r"       │      ·  \  │  /  ·      │       ",
            r"     ─ * ─     •  \ │ /  •     ─ * ─     ",
            "       │      · ─── * ─── ·      │       ",
            r"               •  / │ \  •               ",
            r"              ·  /  │  \  ·              ",
        ],
        ascii: &[
            r"       |      .  \  |  /  .      |       ",
            r"     - * -     o  \ | /  o     - * -     ",
            "       |      . --- * --- .      |       ",
            r"               o  / | \  o               ",
            r"              .  /  |  \  .              ",
        ],
    },
    FULL_BURST,
];
