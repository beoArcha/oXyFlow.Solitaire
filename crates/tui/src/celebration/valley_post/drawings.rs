//! The drawings of the letter, the valley and the close picture.

use crate::celebration::stage::Drawing;

pub(super) const VALLEY: Drawing = Drawing {
    column: 0,
    row: 7,
    unicode: &[
        r"▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀\         /▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀",
        r"                \▄▄▄▄▄▄▄/                ",
    ],
    ascii: &[
        r"---------------\         /---------------",
        r"                \_______/                ",
    ],
};
pub(super) const HOUSE: Drawing = Drawing {
    column: 0,
    row: 4,
    unicode: &["  ▄█▄  ", "▄█████▄", " █  ▐█ "],
    ascii: &["  ___  ", r" /___\ ", " |  ]| "],
};
pub(super) const DARK_WINDOW: Drawing = Drawing {
    column: 0,
    row: 0,
    unicode: &["▫"],
    ascii: &["o"],
};
pub(super) const LIT_WINDOW: Drawing = Drawing {
    column: 0,
    row: 0,
    unicode: &["■"],
    ascii: &["#"],
};
pub(super) const NOTE: Drawing = Drawing {
    column: 0,
    row: 0,
    unicode: &["♪"],
    ascii: &["'"],
};
pub(super) const LETTER: Drawing = Drawing {
    column: 0,
    row: 0,
    unicode: &["┌───┐", r"│\•/│", "└───┘"],
    ascii: &["+---+", r"|\o/|", "+---+"],
};
pub(super) const TRAIL: Drawing = Drawing {
    column: 0,
    row: 0,
    unicode: &["·"],
    ascii: &["."],
};
pub(super) const ENVELOPE: Drawing = Drawing {
    column: 3,
    row: 0,
    unicode: &[
        "┌─────────────────────────────────┐",
        "│                                 │",
        "│                                 │",
        "│                                 │",
        "│                                 │",
        "│                                 │",
        "│                                 │",
        "│                                 │",
        "└─────────────────────────────────┘",
    ],
    ascii: &[
        "+---------------------------------+",
        "|                                 |",
        "|                                 |",
        "|                                 |",
        "|                                 |",
        "|                                 |",
        "|                                 |",
        "|                                 |",
        "+---------------------------------+",
    ],
};
pub(super) const ADDRESS: Drawing = Drawing {
    column: 5,
    row: 3,
    unicode: &["▬▬▬▬▬▬▬", "", "▬▬▬▬▬▬▬▬▬", "", "▬▬▬▬▬▬▬▬▬▬▬"],
    ascii: &["_______", "", "_________", "", "___________"],
};
pub(super) const STAMP: Drawing = Drawing {
    column: 27,
    row: 1,
    unicode: &[
        "┌·······┐",
        "·▄█▄ ▄█▄·",
        "·███████·",
        "·▀█████▀·",
        "·  ▀█▀  ·",
        "└·······┘",
    ],
    ascii: &[
        "+.......+",
        ":  _ _  :",
        ": ( V ) :",
        r":  \ /  :",
        ":   V   :",
        "+.......+",
    ],
};
pub(super) const STAMPER_ABOVE: Drawing = Drawing {
    column: 14,
    row: 0,
    unicode: &["  ███  ", "▄█████▄"],
    ascii: &["  | |  ", "[#####]"],
};
pub(super) const STAMPER_NEAR: Drawing = Drawing {
    column: 14,
    row: 0,
    unicode: &["  ███  ", "  ███  ", "▄█████▄"],
    ascii: &["  | |  ", "  | |  ", "[#####]"],
};
pub(super) const POSTMARK: Drawing = Drawing {
    column: 15,
    row: 1,
    unicode: &["▄▀▀▀▄ ≈≈≈≈≈", "█ • █ ≈≈≈≈≈", "▀▄▄▄▀ ≈≈≈≈≈"],
    ascii: &[".---. ~~~~~", "( o ) ~~~~~", "'---' ~~~~~"],
};
