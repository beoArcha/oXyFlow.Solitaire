//! A chosen table colour at 16 colours. The whole-palette fit of `resolve` may trade the felt for
//! another hue, so here the felt the player chose stays and everything drawn on it moves instead.

use super::candidates::CandidateSpace;
use super::contrast::MIN_GRAPHIC_CONTRAST;
use super::palette::{Palette, Swatch, Token};
use super::token_data::{TOKEN_DATA, TokenKind};

const NAMED: CandidateSpace = CandidateSpace::Ansi16 { monochrome: false };

/// `resolved` with `felt` as its table. The felt changes only when neither black nor white text
/// reaches `text_target` on it, to the nearest named colour that carries such text. The card back
/// and every text, graphic and mark on the felt take the nearest named colour that keeps their
/// contrast, a gray when `monochrome` is set.
pub(super) fn lay(resolved: &Palette, felt: Swatch, text_target: f32, monochrome: bool) -> Palette {
    let inks = CandidateSpace::Ansi16 { monochrome };
    let mut palette = *resolved;
    palette.table = nearest(NAMED, felt, |index| NAMED.supports(index, text_target));
    let table = index_of(palette.table);
    palette.card_back = nearest(inks, palette.card_back, |index| {
        NAMED.contrast(index, table) >= MIN_GRAPHIC_CONTRAST && NAMED.supports(index, text_target)
    });
    for row in &TOKEN_DATA {
        let target = match row.kind {
            TokenKind::Ground => continue,
            TokenKind::Text => text_target,
            TokenKind::Graphic | TokenKind::Mark => MIN_GRAPHIC_CONTRAST,
        };
        let grounds: Vec<u8> = [row.text, row.graphic, row.mark]
            .concat()
            .into_iter()
            .filter(|ground| matches!(ground, Token::Table | Token::CardBack))
            .map(|ground| index_of(palette.swatch(ground)))
            .collect();
        if row.token == Token::CardBack || grounds.is_empty() {
            continue;
        }
        let ink = nearest(inks, palette.swatch(row.token), |index| {
            grounds
                .iter()
                .all(|&ground| NAMED.contrast(index, ground) >= target)
        });
        palette.set(row.token, ink);
    }
    palette
}

fn index_of(swatch: Swatch) -> u8 {
    NAMED.nearest_index(NAMED.origin_rgb(swatch))
}

/// `swatch` with the named colour nearest to its own that `accepts` takes, or unchanged when none
/// does.
fn nearest(space: CandidateSpace, swatch: Swatch, accepts: impl Fn(u8) -> bool) -> Swatch {
    space
        .sorted_candidates(space.origin_rgb(swatch))
        .into_iter()
        .find(|&index| accepts(index))
        .map_or(swatch, |index| space.resolved_swatch(swatch, index))
}
