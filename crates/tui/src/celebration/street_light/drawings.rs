//! The drawings of the rose, the sill and the window across the street.

use crate::celebration::stage::Drawing;

pub(super) const SILL: Drawing = Drawing {
    column: 0,
    row: 8,
    unicode: &["▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀"],
    ascii: &["========================================="],
};
/// The stem with its two leaves, and the pot.
pub(super) const PLANT: Drawing = Drawing {
    column: 2,
    row: 5,
    unicode: &["▄██▄  █ ▄███▀", " ▀▀█▄▄█▄█▀▀", "   ▀█████▀"],
    ascii: &[" .%%, | ,%%.", r"  '%%\|/%%'", r"   \#####/"],
};

/// The flower on its stem. The petals lie around a heart to the left of the middle, and `▓` is the
/// shadow between two of them.
pub(super) mod flower {
    use super::Drawing;

    const SEPALS: &str = "    ▀▄█▄▀";
    const ASCII_SEPALS: &str = r"    '\|/'";

    const fn flower(unicode: &'static [&'static str], ascii: &'static [&'static str]) -> Drawing {
        Drawing {
            column: 2,
            row: 0,
            unicode,
            ascii,
        }
    }

    pub(in super::super) const BUD: Drawing = flower(
        &["", "", "      ▄", "     ▄█▄", "      █"],
        &["", "", "      .", "     (|)", "      |"],
    );
    pub(in super::super) const TALL_BUD: Drawing = flower(
        &["", "      ▄", "     ▐█▌", "    ▐███▌", "     ▀█▀"],
        &["", "      .", "     (@)", r"     \|/", "      |"],
    );
    pub(in super::super) const CLOSED: Drawing = flower(
        &["      ▄", "    ▄▀█▄", "    █▄▀██", "    ▀█▄█▀", SEPALS],
        &["", "      ,", r"     /@\", "    (@|@)", ASCII_SEPALS],
    );
    pub(in super::super) const CLOSED_GROWN: Drawing = flower(
        &["     ▄█▄", "    █▓▄▀█▄", "   ██▓█▄▀█", "   ▀██▄██▀", SEPALS],
        &[
            "      ,",
            r"     /@\",
            r"    /@/@\",
            r"    \@|@/",
            ASCII_SEPALS,
        ],
    );
    pub(in super::super) const LOOSE: Drawing = flower(
        &[
            "    ▄▄▀▀▄▄",
            "   █▓▄▀▄▄▓█",
            "   █▄▀▀▓█▓█",
            "   ▀██▄██▀▀",
            SEPALS,
        ],
        &[
            "     .@.",
            r"   .@/~\@.",
            "   @@(@ )@",
            "    `@@@'",
            ASCII_SEPALS,
        ],
    );
    pub(in super::super) const LOOSE_GROWN: Drawing = flower(
        &[
            "    ▄▄▀▀▄▄",
            "  ▄▀▓▄▀▀▄▓█▄",
            "  ██▓█▄█▓▄█▀",
            "   ▀█▄▄▄██▀",
            SEPALS,
        ],
        &[
            "     .@@.",
            r"   @@.-.\@",
            "  (@( @ )@)",
            "   `@`-'@'",
            ASCII_SEPALS,
        ],
    );
    pub(in super::super) const CUP: Drawing = flower(
        &[
            "   ▄▄▄▀▀▄▄",
            " ▄█▓▄▓▀▀▄▓██",
            " ██▓▀▄▀▀▓██▀",
            "  ▀▀█▄▄██▀▀",
            SEPALS,
        ],
        &[
            "    .@@@.",
            "  @@'.-.`@,",
            "  @@( @ )@@",
            "  `@@`-'@@'",
            ASCII_SEPALS,
        ],
    );
    pub(in super::super) const SPREADING: Drawing = flower(
        &[
            "  ▄▄▀▀▀▀▄▄",
            " █▓▄▀▀█▓▄▀▄█",
            " █▄▀▄█▄▄▀▄██",
            "  ▀██▄▄█▀█▀",
            SEPALS,
        ],
        &[
            "    .@@@@.",
            " ,@@'.-.'@@",
            " @@( (@ )@@)",
            "  @@`.-'@@@'",
            ASCII_SEPALS,
        ],
    );
    pub(in super::super) const OPEN: Drawing = flower(
        &[
            "  ▄▄▀▀▀▀▄▄ ▄",
            "▄█▓▄▀▀█▓▄▀▓██",
            "▀█▄▀▄█▄▄▀▓██",
            " ▀▀██▓▓█▀█▀",
            SEPALS,
        ],
        &[
            "    .@@@@. ,",
            r" @@'.--.'@@\",
            "(@@( (@ )@(@@",
            " `@@`--'@@@'",
            ASCII_SEPALS,
        ],
    );
}

pub(super) mod window {
    use super::Drawing;

    pub(in super::super) const FRAME: Drawing = Drawing {
        column: 23,
        row: 0,
        unicode: &[
            "┌───────────────┐",
            WALLS,
            WALLS,
            WALLS,
            WALLS,
            WALLS,
            "└───────────────┘",
        ],
        ascii: &[
            "+---------------+",
            ASCII_WALLS,
            ASCII_WALLS,
            ASCII_WALLS,
            ASCII_WALLS,
            ASCII_WALLS,
            "+---------------+",
        ],
    };
    const WALLS: &str = "│               │";
    const ASCII_WALLS: &str = "|               |";

    pub(in super::super) const LEFT: usize = 24;
    pub(in super::super) const RIGHT: usize = 32;

    const fn inside(unicode: &'static [&'static str], ascii: &'static [&'static str]) -> Drawing {
        Drawing {
            column: LEFT,
            row: 1,
            unicode,
            ascii,
        }
    }

    pub(in super::super) const DARK: Drawing = inside(&["░░░░░░░"; 5], &[":::::::"; 5]);
    pub(in super::super) const LIT: Drawing = inside(&["▒▒▒▒▒▒▒"; 5], &[""; 5]);
    pub(in super::super) const BAR: Drawing = inside(&["│"; 5], &["|"; 5]).at(31, 1);
    pub(in super::super) const NO_BAR: Drawing = inside(&["▒"; 5], &[""; 5]).at(31, 1);
    /// Somebody with long hair, who looks to the right.
    pub(in super::super) const LONG_HAIR: Drawing = inside(
        &["▒▒▒▒▒▒▒", "▒▄███▄▒", "▒██▀•", "▒██   ▒", "▄█████▄"],
        &["", " .@@@.", " @@ o>", " @@ -)", r"/#####\"],
    );
    /// Somebody in a hat, who looks to the left.
    pub(in super::super) const HAT: Drawing = inside(
        &["▒▄███▄▒", "▀▀▀▀▀▀▀", "  •▐█▌▒", "▒  ▐█▌▒", "▄█████▄"],
        &[" .###.", "=======", " <o %)", " (- %", r"/#####\"],
    );
}

pub(super) mod petal {
    use super::Drawing;

    pub(in super::super) const TILTED_RIGHT: Drawing = Drawing {
        column: 0,
        row: 0,
        unicode: &["▀▄"],
        ascii: &["',"],
    };
    pub(in super::super) const TILTED_LEFT: Drawing = Drawing {
        column: 0,
        row: 0,
        unicode: &["▄▀"],
        ascii: &[",'"],
    };
    pub(in super::super) const FLAT: Drawing = Drawing {
        column: 0,
        row: 0,
        unicode: &["▄▄"],
        ascii: &["()"],
    };
    pub(in super::super) const TRAIL: Drawing = Drawing {
        column: 0,
        row: 0,
        unicode: &["·"],
        ascii: &["."],
    };
}
