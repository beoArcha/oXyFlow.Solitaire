//! "The Snowman's Bow": a snowman is built from the bottom up between two evergreens, a top hat
//! drops onto his head, and he lifts it to bow and greet the winner.

mod bow;
#[cfg(test)]
mod tests;

use ratatui::layout::Rect;

use super::CelebrationFrame;
use super::scene::SceneArea;
use crate::theme::Token;

pub(super) use bow::BOW;

/// The sky snow, top hat and scarf take the accent color; the snowman and the snowbank stand out
/// in text color between the muted evergreens. The scarf and the hat have an area for each place
/// they take: the hat leaves the head and comes down beside it during the bow.
pub(super) const AREAS: [SceneArea; 9] = [
    SceneArea::new(Rect::new(2, 4, 7, 4), Token::TextMuted),
    SceneArea::new(Rect::new(32, 4, 7, 4), Token::TextMuted),
    SceneArea::new(Rect::new(14, 3, 13, 5), Token::Text),
    SceneArea::new(UPRIGHT_SCARF, Token::Accent).during(SCARF_ON, BOW_STARTS - 1),
    SceneArea::new(UPRIGHT_SCARF, Token::Accent).during(BOW_ENDS + 1, usize::MAX),
    SceneArea::new(Rect::new(17, 5, 7, 1), Token::Accent).during(BOW_STARTS, BOW_ENDS),
    SceneArea::new(Rect::new(25, 3, 7, 1), Token::Accent).during(BOW_STARTS, BOW_STARTS),
    SceneArea::new(Rect::new(25, 4, 7, 1), Token::Accent).during(BOW_STARTS + 1, BOW_ENDS),
    SceneArea::new(Rect::new(0, 8, 41, 1), Token::Text),
];

const UPRIGHT_SCARF: Rect = Rect::new(17, 4, 7, 1);
/// The first frame with the scarf.
const SCARF_ON: usize = 7;
/// The first and the last frame with the head bowed.
const BOW_STARTS: usize = 13;
const BOW_ENDS: usize = 15;

const GROUND: &str = "▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄";
const GROUND_ASCII: &str = "=========================================";

pub(super) const fn scene(rows: [&'static str; 8], ground: &'static str) -> [&'static str; 9] {
    let [r0, r1, r2, r3, r4, r5, r6, r7] = rows;
    [r0, r1, r2, r3, r4, r5, r6, r7, ground]
}

pub(super) const fn unicode(rows: [&'static str; 8]) -> [&'static str; 9] {
    scene(rows, GROUND)
}

pub(super) const fn ascii(rows: [&'static str; 8]) -> [&'static str; 9] {
    scene(rows, GROUND_ASCII)
}

/// Snow falls between two evergreens while the snowman is built from the base snowball up to his
/// scarf, twig arms and dropping top hat.
pub(super) const BUILD: [CelebrationFrame; 10] = [
    CelebrationFrame {
        unicode: &unicode([
            "   ·        ·               ·        ·   ",
            "        ·           ·            ·       ",
            "  ·            ·         ·           ·   ",
            "      ·                      ·           ",
            "     ▲                             ▲     ",
            r"    /▲\                           /▲\    ",
            r"   /▲▲▲\                         /▲▲▲\   ",
            "     │                             │     ",
        ]),
        ascii: &ascii([
            "   .        .               .        .   ",
            "        .           .            .       ",
            "  .            .         .           .   ",
            "      .                      .           ",
            "     ^                             ^     ",
            r"    /^\                           /^\    ",
            r"   /^^^\                         /^^^\   ",
            "     |                             |     ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "        ·           ·            ·       ",
            "  ·            ·         ·           ·   ",
            "      ·                      ·           ",
            "   ·        ·               ·        ·   ",
            "     ▲                             ▲     ",
            r"    /▲\                           /▲\    ",
            r"   /▲▲▲\                         /▲▲▲\   ",
            "     │          (       )          │     ",
        ]),
        ascii: &ascii([
            "        .           .            .       ",
            "  .            .         .           .   ",
            "      .                      .           ",
            "   .        .               .        .   ",
            "     ^                             ^     ",
            r"    /^\                           /^\    ",
            r"   /^^^\                         /^^^\   ",
            "     |          (       )          |     ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "  ·            ·         ·           ·   ",
            "      ·                      ·           ",
            "   ·        ·               ·        ·   ",
            "        ·           ·            ·       ",
            "     ▲                             ▲     ",
            r"    /▲\                           /▲\    ",
            r"   /▲▲▲\        (       )        /▲▲▲\   ",
            "     │         (         )         │     ",
        ]),
        ascii: &ascii([
            "  .            .         .           .   ",
            "      .                      .           ",
            "   .        .               .        .   ",
            "        .           .            .       ",
            "     ^                             ^     ",
            r"    /^\                           /^\    ",
            r"   /^^^\        (       )        /^^^\   ",
            "     |         (         )         |     ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "      ·                      ·           ",
            "   ·        ·               ·        ·   ",
            "        ·           ·            ·       ",
            "  ·            ·         ·           ·   ",
            "     ▲                             ▲     ",
            r"    /▲\          (     )          /▲\    ",
            r"   /▲▲▲\        (   •   )        /▲▲▲\   ",
            "     │         (         )         │     ",
        ]),
        ascii: &ascii([
            "      .                      .           ",
            "   .        .               .        .   ",
            "        .           .            .       ",
            "  .            .         .           .   ",
            "     ^                             ^     ",
            r"    /^\          (     )          /^\    ",
            r"   /^^^\        (   o   )        /^^^\   ",
            "     |         (         )         |     ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "   ·        ·               ·        ·   ",
            "        ·           ·            ·       ",
            "  ·            ·         ·           ·   ",
            "      ·                      ·           ",
            "     ▲            ▄▄▄▄▄            ▲     ",
            r"    /▲\          (  •  )          /▲\    ",
            r"   /▲▲▲\        (   •   )        /▲▲▲\   ",
            "     │         (         )         │     ",
        ]),
        ascii: &ascii([
            "   .        .               .        .   ",
            "        .           .            .       ",
            "  .            .         .           .   ",
            "      .                      .           ",
            "     ^            _____            ^     ",
            r"    /^\          (  o  )          /^\    ",
            r"   /^^^\        (   o   )        /^^^\   ",
            "     |         (         )         |     ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "        ·           ·            ·       ",
            "  ·            ·         ·           ·   ",
            "      ·                      ·           ",
            "   ·             (     )             ·   ",
            "     ▲            ─────            ▲     ",
            r"    /▲\          (  •  )          /▲\    ",
            r"   /▲▲▲\        (   •   )        /▲▲▲\   ",
            "     │         (         )         │     ",
        ]),
        ascii: &ascii([
            "        .           .            .       ",
            "  .            .         .           .   ",
            "      .                      .           ",
            "   .             (     )             .   ",
            "     ^            -----            ^     ",
            r"    /^\          (  o  )          /^\    ",
            r"   /^^^\        (   o   )        /^^^\   ",
            "     |         (         )         |     ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "  ·            ·         ·           ·   ",
            "      ·                      ·           ",
            "   ·        ·               ·        ·   ",
            "        ·        ( •>• )         ·       ",
            "     ▲            ─────            ▲     ",
            r"    /▲\          (  •  )          /▲\    ",
            r"   /▲▲▲\        (   •   )        /▲▲▲\   ",
            "     │         (         )         │     ",
        ]),
        ascii: &ascii([
            "  .            .         .           .   ",
            "      .                      .           ",
            "   .        .               .        .   ",
            "        .        ( o>o )         .       ",
            "     ^            -----            ^     ",
            r"    /^\          (  o  )          /^\    ",
            r"   /^^^\        (   o   )        /^^^\   ",
            "     |         (         )         |     ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "      ·                      ·           ",
            "   ·        ·               ·        ·   ",
            "        ·           ·            ·       ",
            "  ·              ( •>• )             ·   ",
            "     ▲           ══════╗           ▲     ",
            r"    /▲\        \ (  •  ) /        /▲\    ",
            r"   /▲▲▲\        (   •   )        /▲▲▲\   ",
            "     │         (         )         │     ",
        ]),
        ascii: &ascii([
            "      .                      .           ",
            "   .        .               .        .   ",
            "        .           .            .       ",
            "  .              ( o>o )             .   ",
            "     ^           ======+           ^     ",
            r"    /^\        \ (  o  ) /        /^\    ",
            r"   /^^^\        (   o   )        /^^^\   ",
            "     |         (         )         |     ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "   ·        ·    ▄▄███▄▄    ·        ·   ",
            "        ·                        ·       ",
            "  ·                      ·           ·   ",
            "      ·          ( •>• )     ·           ",
            "     ▲           ══════╗           ▲     ",
            r"    /▲\        \ (  •  ) /        /▲\    ",
            r"   /▲▲▲\        (   •   )        /▲▲▲\   ",
            "     │         (         )         │     ",
        ]),
        ascii: &ascii([
            "   .        .    __###__    .        .   ",
            "        .                        .       ",
            "  .                      .           .   ",
            "      .          ( o>o )     .           ",
            "     ^           ======+           ^     ",
            r"    /^\        \ (  o  ) /        /^\    ",
            r"   /^^^\        (   o   )        /^^^\   ",
            "     |         (         )         |     ",
        ]),
    },
    CelebrationFrame {
        unicode: &unicode([
            "        ·          ███           ·       ",
            "  ·              ▄▄███▄▄             ·   ",
            "      ·                      ·           ",
            "   ·             ( •>• )             ·   ",
            "     ▲           ══════╗           ▲     ",
            r"    /▲\        \ (  •  ) /        /▲\    ",
            r"   /▲▲▲\        (   •   )        /▲▲▲\   ",
            "     │         (         )         │     ",
        ]),
        ascii: &ascii([
            "        .          ###           .       ",
            "  .              __###__             .   ",
            "      .                      .           ",
            "   .             ( o>o )             .   ",
            "     ^           ======+           ^     ",
            r"    /^\        \ (  o  ) /        /^\    ",
            r"   /^^^\        (   o   )        /^^^\   ",
            "     |         (         )         |     ",
        ]),
    },
];
