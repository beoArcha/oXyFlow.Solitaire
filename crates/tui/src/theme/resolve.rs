//! Colour-depth resolution of a theme palette. True colour and 16 colours emit the palette as
//! written; at 256 colours the whole palette is fitted to the fixed ANSI-256 list so every
//! contrast pair keeps its target, taking the nearest fixed colours to the true palette.

use std::sync::OnceLock;

use super::ansi::{ansi256_rgb, rgb_to_ansi256};
use super::contrast::relative_luminance;
use super::palette::{Palette, Swatch, Token};
use super::token_data::{TOKEN_DATA, TokenKind};
use crate::caps::ColorDepth;

const ANSI256_FIRST: u8 = 16;
const ANSI256_LAST: u8 = 255;
const ANSI256_COUNT: usize = 240;
const ANSI256_BLACK: u8 = 16;
const ANSI256_WHITE: u8 = 231;
const GRAPHIC_TARGET: f32 = 3.0;
const MAX_GROUND_PASSES: usize = 8;
const TOKEN_COUNT: usize = Token::ALL.len();
const GROUND_COUNT: usize = GROUND_TOKENS.len();
const GROUND_TOKENS: [Token; 6] = [
    Token::Background,
    Token::Surface,
    Token::FocusBg,
    Token::Table,
    Token::CardFace,
    Token::CardBack,
];

/// Resolves `palette` for `depth`. True colour and 16 colours return `palette` unchanged; 256
/// colours return the nearest palette that keeps every contrast pair at its target, or the nearest
/// 256 colours when no palette does.
pub(super) fn resolve_palette(palette: &Palette, depth: ColorDepth, text_target: f32) -> Palette {
    if depth != ColorDepth::Ansi256 {
        return *palette;
    }
    resolve_ansi256(palette, text_target).unwrap_or_else(|| nearest_palette(palette))
}

fn resolve_ansi256(palette: &Palette, text_target: f32) -> Option<Palette> {
    let origins = origins(palette);
    let ground_indices = ground_indices();
    let ground_candidates: [Vec<u8>; GROUND_COUNT] =
        std::array::from_fn(|g| sorted_candidates(origins[ground_indices[g]]));
    let fg_candidates: [Vec<u8>; TOKEN_COUNT] = std::array::from_fn(|token| {
        if ground_position(Token::ALL[token]).is_some() {
            Vec::new()
        } else {
            sorted_candidates(origins[token])
        }
    });
    let needs = foreground_needs(palette.field_edge, text_target);
    let mut ground_needs = [0.0f32; GROUND_COUNT];
    for token_needs in &needs {
        for g in 0..GROUND_COUNT {
            ground_needs[g] = ground_needs[g].max(token_needs[g]);
        }
    }
    let mut grounds = std::array::from_fn(|g| nearest_index(origins[ground_indices[g]]));
    for _ in 0..MAX_GROUND_PASSES {
        let mut changed = false;
        let pairs = [
            (
                ground_position(Token::Table).unwrap_or(0),
                ground_position(Token::Background).unwrap_or(0),
                !palette.field_edge,
            ),
            (
                ground_position(Token::CardBack).unwrap_or(0),
                ground_position(Token::Table).unwrap_or(0),
                true,
            ),
        ];
        for (first, second, active) in pairs {
            if !active || contrast_indices(grounds[first], grounds[second]) >= GRAPHIC_TARGET {
                continue;
            }
            let first_index = ground_indices[first];
            let second_index = ground_indices[second];
            let first_candidate = ground_candidates[first]
                .iter()
                .copied()
                .find(|&index| contrast_indices(index, grounds[second]) >= GRAPHIC_TARGET);
            let second_candidate = ground_candidates[second]
                .iter()
                .copied()
                .find(|&index| contrast_indices(grounds[first], index) >= GRAPHIC_TARGET);
            let first_cost = first_candidate.map(|index| {
                dist_sq(origins[first_index], ansi256_rgb(index))
                    - dist_sq(origins[first_index], ansi256_rgb(grounds[first]))
            });
            let second_cost = second_candidate.map(|index| {
                dist_sq(origins[second_index], ansi256_rgb(index))
                    - dist_sq(origins[second_index], ansi256_rgb(grounds[second]))
            });
            match (first_candidate, first_cost, second_candidate, second_cost) {
                (Some(candidate), Some(cost), Some(_), Some(other_cost)) if cost <= other_cost => {
                    grounds[first] = candidate;
                }
                (Some(_), Some(_), Some(other), Some(_)) => grounds[second] = other,
                (Some(candidate), Some(_), _, _) => grounds[first] = candidate,
                (_, _, Some(other), Some(_)) => grounds[second] = other,
                _ => return None,
            }
            changed = true;
        }
        for g in 0..GROUND_COUNT {
            let need = ground_needs[g];
            if need <= 0.0 || supports(grounds[g], need) {
                continue;
            }
            let candidate = ground_candidates[g]
                .iter()
                .copied()
                .find(|&index| supports(index, need))?;
            grounds[g] = candidate;
            changed = true;
        }
        if !changed {
            break;
        }
    }
    if !grounds_valid(&grounds, palette.field_edge) {
        return None;
    }
    let mut chosen = [0u8; TOKEN_COUNT];
    for (g, &token) in ground_indices.iter().enumerate() {
        chosen[token] = grounds[g];
    }
    for token in 0..TOKEN_COUNT {
        if ground_position(Token::ALL[token]).is_some() {
            continue;
        }
        chosen[token] = fit_token(&fg_candidates[token], &needs[token], &grounds)?;
    }
    Some(resolved_from_indices(palette, &chosen))
}

fn origins(palette: &Palette) -> [[u8; 3]; TOKEN_COUNT] {
    std::array::from_fn(|index| palette.swatch(Token::ALL[index]).rgb)
}

fn ground_indices() -> [usize; GROUND_COUNT] {
    std::array::from_fn(|g| token_position(GROUND_TOKENS[g]))
}

fn token_position(token: Token) -> usize {
    Token::ALL
        .iter()
        .position(|&other| other == token)
        .unwrap_or(0)
}

fn ground_position(token: Token) -> Option<usize> {
    GROUND_TOKENS.iter().position(|&other| other == token)
}

fn foreground_needs(field_edge: bool, text_target: f32) -> [[f32; GROUND_COUNT]; TOKEN_COUNT] {
    let mut needs = [[0.0f32; GROUND_COUNT]; TOKEN_COUNT];
    for row in &TOKEN_DATA {
        if ground_position(row.token).is_some() {
            continue;
        }
        let token = token_position(row.token);
        let base = match row.kind {
            TokenKind::Text => text_target,
            TokenKind::Graphic | TokenKind::Mark => GRAPHIC_TARGET,
            TokenKind::Ground => continue,
        };
        let mut add = |ground: Token, need: f32| {
            if let Some(position) = ground_position(ground) {
                needs[token][position] = needs[token][position].max(need);
            }
        };
        for &ground in row.text {
            add(ground, base);
        }
        for &ground in row.graphic.iter().chain(row.mark) {
            add(ground, GRAPHIC_TARGET);
        }
        if row.token == Token::Border && field_edge {
            add(Token::Background, GRAPHIC_TARGET);
        }
    }
    needs
}

fn grounds_valid(grounds: &[u8; GROUND_COUNT], field_edge: bool) -> bool {
    let position = |token: Token| ground_position(token).unwrap_or(0);
    let table = grounds[position(Token::Table)];
    if !field_edge {
        let background = grounds[position(Token::Background)];
        if contrast_indices(table, background) < GRAPHIC_TARGET {
            return false;
        }
    }
    let card_back = grounds[position(Token::CardBack)];
    contrast_indices(card_back, table) >= GRAPHIC_TARGET
}

fn supports(ground: u8, need: f32) -> bool {
    contrast_indices(ground, ANSI256_BLACK) >= need
        || contrast_indices(ground, ANSI256_WHITE) >= need
}

fn fit_token(
    candidates: &[u8],
    needs: &[f32; GROUND_COUNT],
    grounds: &[u8; GROUND_COUNT],
) -> Option<u8> {
    candidates.iter().copied().find(|&index| {
        needs
            .iter()
            .enumerate()
            .all(|(g, &need)| need <= 0.0 || contrast_indices(index, grounds[g]) >= need)
    })
}

fn sorted_candidates(origin: [u8; 3]) -> Vec<u8> {
    let mut candidates: Vec<u8> = (ANSI256_FIRST..=ANSI256_LAST).collect();
    candidates.sort_by_key(|&index| (dist_sq(origin, ansi256_rgb(index)), index));
    candidates
}

fn nearest_index(rgb: [u8; 3]) -> u8 {
    rgb_to_ansi256(rgb[0], rgb[1], rgb[2])
}

fn nearest_swatch(swatch: Swatch) -> Swatch {
    Swatch {
        rgb: ansi256_rgb(nearest_index(swatch.rgb)),
        ..swatch
    }
}

pub(super) fn nearest_index_meeting(origin: [u8; 3], ground: u8, target: f32) -> Option<u8> {
    sorted_candidates(origin)
        .into_iter()
        .find(|&index| contrast_indices(index, ground) >= target)
}

fn nearest_palette(palette: &Palette) -> Palette {
    let mut resolved = *palette;
    for token in Token::ALL {
        resolved.set(token, nearest_swatch(palette.swatch(token)));
    }
    resolved
}

fn resolved_from_indices(palette: &Palette, chosen: &[u8; TOKEN_COUNT]) -> Palette {
    let mut resolved = *palette;
    for (index, &token) in Token::ALL.iter().enumerate() {
        resolved.set(
            token,
            Swatch {
                rgb: ansi256_rgb(chosen[index]),
                ..palette.swatch(token)
            },
        );
    }
    resolved
}

fn luminances() -> &'static [f32; ANSI256_COUNT] {
    static LUMINANCES: OnceLock<[f32; ANSI256_COUNT]> = OnceLock::new();
    LUMINANCES.get_or_init(|| {
        std::array::from_fn(|offset| relative_luminance(ansi256_rgb(ANSI256_FIRST + offset as u8)))
    })
}

fn contrast_indices(a: u8, b: u8) -> f32 {
    let luminances = luminances();
    let la = luminances[usize::from(a - ANSI256_FIRST)];
    let lb = luminances[usize::from(b - ANSI256_FIRST)];
    let (lighter, darker) = if la >= lb { (la, lb) } else { (lb, la) };
    (lighter + 0.05) / (darker + 0.05)
}

fn dist_sq(a: [u8; 3], b: [u8; 3]) -> u64 {
    let dr = i32::from(a[0]) - i32::from(b[0]);
    let dg = i32::from(a[1]) - i32::from(b[1]);
    let db = i32::from(a[2]) - i32::from(b[2]);
    (dr * dr + dg * dg + db * db) as u64
}
