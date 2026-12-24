//! The rockets and bursts of "Fireworks Eve": data only.

use super::{CelebrationFrame, ascii, unicode};

/// From the first rocket in the air to the two large bursts of the frame that stays.
pub(in crate::celebration) const BURSTS: [CelebrationFrame; 10] = [
    CelebrationFrame {
        unicode: &unicode([
            "                    ▲                    ",
            "       ▲         ╔═════╗                 ",
            "       │         ║  │  ║                 ",
            "                 ║  •  ║         ▲       ",
            "                 ╚═════╝         │       ",
        ]),
        ascii: &ascii([
            "                    ^                    ",
            "       ^         +=====+                 ",
            "       |         |  |  |                 ",
            "                 |  o  |         ^       ",
            "                 +=====+         |       ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "                    ▲                    ",
            r"     \ │ /       ╔═════╗         ▲       ",
            "     ─ * ─       ║  │  ║         │       ",
            r"     / │ \       ║  •  ║                 ",
            "                 ╚═════╝                 ",
        ]),
        ascii: &ascii([
            "                    ^                    ",
            r"     \ | /       +=====+         ^       ",
            "     - * -       |  |  |         |       ",
            r"     / | \       |  o  |                 ",
            "                 +=====+                 ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            r" ·  \  │  /  ·      ▲                    ",
            r"  •  \ │ /  •    ╔═════╗       \ │ /     ",
            " · ─── * ─── ·   ║  │  ║       ─ * ─     ",
            r"  •  / │ \  •    ║  •  ║       / │ \     ",
            r" ·  /  ·  \  ·   ╚═════╝                 ",
        ]),
        ascii: &ascii([
            r" .  \  |  /  .      ^                    ",
            r"  o  \ | /  o    +=====+       \ | /     ",
            " . --- * --- .   |  |  |       - * -     ",
            r"  o  / | \  o    |  o  |       / | \     ",
            r" .  /  .  \  .   +=====+                 ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            r"                    ▲      ·  \  │  /  · ",
            r"    · · · ·      ╔═════╗    •  \ │ /  •  ",
            "   •  · ·  •     ║  │  ║   · ─── * ─── · ",
            r"    ·  ·  ·      ║  •  ║    •  / │ \  •  ",
            r"   ·   •   ·     ╚═════╝   ·  /  ·  \  · ",
        ]),
        ascii: &ascii([
            r"                    ^      .  \  |  /  . ",
            r"    . . . .      +=====+    o  \ | /  o  ",
            "   o  . .  o     |  |  |   . --- * --- . ",
            r"    .  .  .      |  o  |    o  / | \  o  ",
            r"   .   o   .     +=====+   .  /  .  \  . ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "                    ▲                    ",
            "                 ╔═════╗      · · · ·    ",
            "            ▲    ║  │  ║     •  · ·  •   ",
            "    ▲       │    ║  •  ║      ·  ·  ·    ",
            "    │            ╚═════╝     ·   •   ·   ",
        ]),
        ascii: &ascii([
            "                    ^                    ",
            "                 +=====+      . . . .    ",
            "            ^    |  |  |     o  . .  o   ",
            "    ^       |    |  o  |      .  .  .    ",
            "    |            +=====+     .   o   .   ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            r"          \ │ /     ▲                    ",
            r"  \ │ /   ─ * ─  ╔═════╗                 ",
            r"  ─ * ─   / │ \  ║  │  ║    ▲            ",
            r"  / │ \          ║  •  ║    │        ▲   ",
            "                 ╚═════╝             │   ",
        ]),
        ascii: &ascii([
            r"          \ | /     ^                    ",
            r"  \ | /   - * -  +=====+                 ",
            r"  - * -   / | \  |  |  |    ^            ",
            r"  / | \          |  o  |    |        ^   ",
            "                 +=====+             |   ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            r"                    ▲     \ │ /          ",
            r"  · · · ·        ╔═════╗  ─ * ─   \ │ /  ",
            r" •  · · ▲•       ║  │  ║  / │ \   ─ * ─  ",
            r"  ·  ·  │        ║  •  ║          / │ \  ",
            " ·   •   ·       ╚═════╝                 ",
        ]),
        ascii: &ascii([
            r"                    ^     \ | /          ",
            r"  . . . .        +=====+  - * -   \ | /  ",
            r" o  . . ^o       |  |  |  / | \   - * -  ",
            r"  .  .  |        |  o  |          / | \  ",
            " .   o   .       +=====+                 ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "                    ▲                    ",
            r"      \ │ /      ╔═════╗      · · · ·    ",
            "      ─ * ─      ║  │  ║     •  ·▲·  •   ",
            r"      / │ \      ║  •  ║      ·  │  ·    ",
            "                 ╚═════╝     ·   •   ·   ",
        ]),
        ascii: &ascii([
            "                    ^                    ",
            r"      \ | /      +=====+      . . . .    ",
            "      - * -      |  |  |     o  .^.  o   ",
            r"      / | \      |  o  |      .  |  .    ",
            "                 +=====+     .   o   .   ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            r" ·  \  │  /  ·      ▲                    ",
            r"  •  \ │ /  •    ╔═════╗       \ │ /     ",
            " · ─── * ─── · ( ║  │  ║ )     ─ * ─     ",
            r"  •  / │ \  •  ( ║  •  ║ )     / │ \     ",
            r" ·  /  ·  \  ·   ╚═════╝                 ",
        ]),
        ascii: &ascii([
            r" .  \  |  /  .      ^                    ",
            r"  o  \ | /  o    +=====+       \ | /     ",
            " . --- * --- . ( |  |  | )     - * -     ",
            r"  o  / | \  o  ( |  o  | )     / | \     ",
            r" .  /  .  \  .   +=====+                 ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            r" ·  \  │  /  ·      ▲      ·  \  │  /  · ",
            r"  •  \ │ /  •    ╔═════╗    •  \ │ /  •  ",
            " · ─── * ─── ·   ║  │  ║   · ─── * ─── · ",
            r"  •  / │ \  •    ║  •  ║    •  / │ \  •  ",
            r" ·  /  ·  \  ·   ╚═════╝   ·  /  ·  \  · ",
        ]),
        ascii: &ascii([
            r" .  \  |  /  .      ^      .  \  |  /  . ",
            r"  o  \ | /  o    +=====+    o  \ | /  o  ",
            " . --- * --- .   |  |  |   . --- * --- . ",
            r"  o  / | \  o    |  o  |    o  / | \  o  ",
            r" .  /  .  \  .   +=====+   .  /  .  \  . ",
        ]),
    },
];
