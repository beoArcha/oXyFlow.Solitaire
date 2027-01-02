//! The drawings of the rose, the sill and the window across the street.

use crate::celebration::stage::Drawing;

pub(super) const SILL: Drawing = Drawing {
    column: 0,
    row: 8,
    unicode: &["▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀"],
    ascii: &["========================================="],
};
pub(super) const POT: Drawing = Drawing {
    column: 7,
    row: 6,
    unicode: &["█████", " ███ "],
    ascii: &["[___]", r" \_/ "],
};

pub(super) mod flower {
    use super::Drawing;

    pub(in super::super) const BUD: Drawing = Drawing {
        column: 9,
        row: 3,
        unicode: &["▄", "█"],
        ascii: &["_", "@"],
    };
    pub(in super::super) const TALL_BUD: Drawing = Drawing {
        column: 9,
        row: 2,
        unicode: &["▄", "█", "│"],
        ascii: &["_", "@", "|"],
    };
    pub(in super::super) const ONE_RING: Drawing = Drawing {
        column: 8,
        row: 3,
        unicode: &["▄█▄", "▀█▀"],
        ascii: &["(@)", " | "],
    };
    pub(in super::super) const ONE_RING_GROWN: Drawing = Drawing {
        column: 8,
        row: 2,
        unicode: &[" ▄ ", "███", "▀█▀"],
        ascii: &[" _ ", "(@)", " ' "],
    };
    pub(in super::super) const TWO_RINGS: Drawing = Drawing {
        column: 8,
        row: 2,
        unicode: &["▄▄▄", "█▀█", "▀█▀"],
        ascii: &[".-.", "(@)", "'-'"],
    };
    pub(in super::super) const TWO_RINGS_GROWN: Drawing = Drawing {
        column: 8,
        row: 2,
        unicode: &["▄▄▄", "█▀█▌", "▀█▀"],
        ascii: &[".-.", "(@ )", "'-'"],
    };
    pub(in super::super) const THREE_RINGS: Drawing = Drawing {
        column: 7,
        row: 2,
        unicode: &[" ▄▄▄ ", "▐█▀█▌", " ▀█▀ "],
        ascii: &[" .-. ", "( @ )", " '-' "],
    };
    pub(in super::super) const SPREADING: Drawing = Drawing {
        column: 5,
        row: 1,
        unicode: &["  ▄███▄  ", "▐█▀▄▄▄▀█▌", "▐█▄▀█▀▄█▌", "  ▀███▀  "],
        ascii: &["  .---.  ", r" / .-. \ ", r" \ '@' / ", "  '---'  "],
    };
    pub(in super::super) const OPEN: Drawing = Drawing {
        column: 4,
        row: 0,
        unicode: &[
            "  ▄▄███▄▄  ",
            "▄██▀▄▄▄▀██▄",
            "███ █▀█ ███",
            "▀██▄▀▀▀▄██▀",
            "  ▀▀███▀▀  ",
        ],
        ascii: &[
            "  .-'''-.  ",
            " .' .-. '. ",
            "(  ( @ )  )",
            " '. '-' .' ",
            "   '---'   ",
        ],
    };
}

pub(super) mod leaves {
    use super::Drawing;

    pub(in super::super) const ONE: Drawing = Drawing {
        column: 9,
        row: 5,
        unicode: &["│/"],
        ascii: &["|/"],
    };
    pub(in super::super) const TWO: Drawing = Drawing {
        column: 8,
        row: 5,
        unicode: &[r"\│/"],
        ascii: &[r"\|/"],
    };
}

pub(super) mod window {
    use super::Drawing;

    pub(in super::super) const DARK: Drawing = Drawing {
        column: 27,
        row: 1,
        unicode: &[
            "┌─────────┐",
            "│░░░░│░░░░│",
            "│░░░░│░░░░│",
            "│░░░░│░░░░│",
            "└─────────┘",
        ],
        ascii: &[
            "+---------+",
            "|::::|::::|",
            "|::::|::::|",
            "|::::|::::|",
            "+---------+",
        ],
    };
    pub(in super::super) const ONE_PANE_LIT: Drawing = Drawing {
        column: 27,
        row: 1,
        unicode: &[
            "┌─────────┐",
            "│░░░░│▒▒▒▒│",
            "│░░░░│▒▒▒▒│",
            "│░░░░│▒▒▒▒│",
            "└─────────┘",
        ],
        ascii: &[
            "+---------+",
            "|::::|    |",
            "|::::|    |",
            "|::::|    |",
            "+---------+",
        ],
    };
    pub(in super::super) const BOTH_PANES_LIT: Drawing = Drawing {
        column: 27,
        row: 1,
        unicode: &[
            "┌─────────┐",
            "│▒▒▒▒│▒▒▒▒│",
            "│▒▒▒▒│▒▒▒▒│",
            "│▒▒▒▒│▒▒▒▒│",
            "└─────────┘",
        ],
        ascii: &[
            "+---------+",
            "|    |    |",
            "|    |    |",
            "|    |    |",
            "+---------+",
        ],
    };
    pub(in super::super) const OPEN: Drawing = Drawing {
        column: 27,
        row: 1,
        unicode: &[
            "┌─────────┐",
            "│▒▒▒▒▒▒▒▒▒│",
            "│▒▒▒▒▒▒▒▒▒│",
            "│▒▒▒▒▒▒▒▒▒│",
            "└─────────┘",
        ],
        ascii: &[
            "+---------+",
            "|         |",
            "|         |",
            "|         |",
            "+---------+",
        ],
    };
    pub(in super::super) const ONE_GUEST: Drawing = Drawing {
        column: 27,
        row: 1,
        unicode: &[
            "┌─────────┐",
            "│▒▒▒▒▒▒▒▒▒│",
            "│▒▒▒▒▒ ● ▒│",
            "│▒▒▒▒▒▄█▄▒│",
            "└─────────┘",
        ],
        ascii: &[
            "+---------+",
            "|         |",
            "|      o  |",
            r"|     /|\ |",
            "+---------+",
        ],
    };
    pub(in super::super) const TWO_GUESTS: Drawing = Drawing {
        column: 27,
        row: 1,
        unicode: &[
            "┌─────────┐",
            "│▒▒▒▒▒▒▒▒▒│",
            "│▒ ● ▒ ● ▒│",
            "│▒▄█▄▒▄█▄▒│",
            "└─────────┘",
        ],
        ascii: &[
            "+---------+",
            "|         |",
            "|  o   o  |",
            r"| /|\ /|\ |",
            "+---------+",
        ],
    };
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
