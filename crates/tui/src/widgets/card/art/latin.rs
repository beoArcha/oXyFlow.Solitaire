//! The Latin suit shapes: baton, coin, cup and sword. The baton leans and the sword never does, so
//! the two long shapes stay apart. The two lower scales lay the sword down, because an upright one
//! of two or three rows looks like the French spade.

use super::{Pictures, Set};

/// Batons, coins, cups and swords, on the clubs, diamonds, hearts and spades of the game.
pub(super) const LATIN: Set = Set {
    unicode: Pictures {
        large: [
            &["    ▄██", " ▀▄███▀", " ▄██▀▄ ", "██▀    "],
            &[" ▄███▄ ", "██ ▄ ██", "██ ▀ ██", " ▀███▀ "],
            &["███████", " ▀███▀ ", "   █   ", " ▄███▄ "],
            &["  ▐█▌  ", "  ▐█▌  ", "▀▀▀█▀▀▀", "  ▄█▄  "],
        ],
        medium: [
            &["  ▄██", "▀▄██▀", "▄█▀  "],
            &["▄███▄", "██ ██", "▀███▀"],
            &["█████", " ▀█▀ ", " ▄█▄ "],
            &[" █   ", "▀█▀▀▀", " ▀   "],
        ],
        small: [
            &["  ▄██", "▄█▀  "],
            &["▄█▀█▄", "▀█▄█▀"],
            &["▀███▀", " ▄█▄ "],
            &["▄█▄▄▄", " ▀   "],
        ],
    },
    ascii: Pictures {
        large: [
            &["    /##", " \\/###/", " /##/\\ ", "##/    "],
            &[" /###\\ ", "##/ \\##", "##\\ /##", " \\###/ "],
            &["#######", " \\###/ ", "   #   ", " /###\\ "],
            &["   ^   ", "  |#|  ", "==|#|==", "   #   "],
        ],
        medium: [
            &["  /##", " /#/ ", "##/  "],
            &["/###\\", "## ##", "\\###/"],
            &["#####", " \\#/ ", " /#\\ "],
            &[" #   ", "=#==>", " #   "],
        ],
        small: [
            &["  /##", "##/  "],
            &["/# #\\", "\\# #/"],
            &["\\###/", " /#\\ "],
            &["=#==>", " #   "],
        ],
    },
};
