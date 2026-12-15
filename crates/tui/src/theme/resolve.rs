//! Colour-depth resolution of a theme palette. True colour and 16 colours emit the palette as
//! written; at 256 colours the whole palette is fitted to the fixed ANSI-256 list so every
//! contrast pair keeps its target, taking the nearest fixed colours to the true palette.

use super::ansi::{
    ansi256_rgb, contrast_indices, dist_sq, nearest_contrasting, nearest_index, nearest_palette,
    nearest_supporting, sorted_candidates, supports,
};
use super::palette::{Palette, Swatch, Token};
use super::token_data::{
    CARD_BACK_TABLE_PAIR, GROUND_TOKENS, TABLE_BACKGROUND_PAIR, TOKEN_DATA, TokenKind,
};
use crate::caps::ColorDepth;

const GRAPHIC_TARGET: f32 = 3.0;
const MAX_GROUND_PASSES: usize = 8;
const TOKEN_COUNT: usize = Token::ALL.len();
const GROUND_COUNT: usize = GROUND_TOKENS.len();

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
    let ground_needs = ground_needs(&needs);
    let grounds = repair_grounds(
        &origins,
        &ground_indices,
        &ground_candidates,
        ground_needs,
        palette.field_edge,
    )?;
    let chosen = fit_foregrounds(ground_indices, &fg_candidates, &needs, &grounds)?;
    Some(resolved_from_indices(palette, &chosen))
}

fn repair_grounds(
    origins: &[[u8; 3]; TOKEN_COUNT],
    ground_indices: &[usize; GROUND_COUNT],
    ground_candidates: &[Vec<u8>; GROUND_COUNT],
    ground_needs: [f32; GROUND_COUNT],
    field_edge: bool,
) -> Option<[u8; GROUND_COUNT]> {
    let mut grounds = std::array::from_fn(|g| nearest_index(origins[ground_indices[g]]));
    for _ in 0..MAX_GROUND_PASSES {
        let pairs_changed = repair_ground_pairs(
            &mut grounds,
            origins,
            ground_indices,
            ground_candidates,
            field_edge,
        )?;
        let headroom_changed =
            ensure_ground_headroom(&mut grounds, ground_candidates, ground_needs)?;
        if !pairs_changed && !headroom_changed {
            break;
        }
    }
    grounds_valid(&grounds, field_edge).then_some(grounds)
}

fn repair_ground_pairs(
    grounds: &mut [u8; GROUND_COUNT],
    origins: &[[u8; 3]; TOKEN_COUNT],
    ground_indices: &[usize; GROUND_COUNT],
    ground_candidates: &[Vec<u8>; GROUND_COUNT],
    field_edge: bool,
) -> Option<bool> {
    let pairs = [
        (
            ground_position(TABLE_BACKGROUND_PAIR.0).unwrap_or(0),
            ground_position(TABLE_BACKGROUND_PAIR.1).unwrap_or(0),
            !field_edge,
        ),
        (
            ground_position(CARD_BACK_TABLE_PAIR.0).unwrap_or(0),
            ground_position(CARD_BACK_TABLE_PAIR.1).unwrap_or(0),
            true,
        ),
    ];
    let mut changed = false;
    for (first, second, active) in pairs {
        if !active || contrast_indices(grounds[first], grounds[second]) >= GRAPHIC_TARGET {
            continue;
        }
        let (position, candidate) = choose_ground_move(
            grounds,
            first,
            second,
            origins,
            ground_indices,
            ground_candidates,
        )?;
        grounds[position] = candidate;
        changed = true;
    }
    Some(changed)
}

fn choose_ground_move(
    grounds: &[u8; GROUND_COUNT],
    first: usize,
    second: usize,
    origins: &[[u8; 3]; TOKEN_COUNT],
    ground_indices: &[usize; GROUND_COUNT],
    ground_candidates: &[Vec<u8>; GROUND_COUNT],
) -> Option<(usize, u8)> {
    let first_candidate =
        nearest_contrasting(&ground_candidates[first], grounds[second], GRAPHIC_TARGET);
    let second_candidate =
        nearest_contrasting(&ground_candidates[second], grounds[first], GRAPHIC_TARGET);
    let first_cost = first_candidate.map(|candidate| {
        ground_move_cost(origins[ground_indices[first]], grounds[first], candidate)
    });
    let second_cost = second_candidate.map(|candidate| {
        ground_move_cost(origins[ground_indices[second]], grounds[second], candidate)
    });
    match (first_candidate, first_cost, second_candidate, second_cost) {
        (Some(candidate), Some(cost), Some(_), Some(other_cost)) if cost <= other_cost => {
            Some((first, candidate))
        }
        (Some(_), Some(_), Some(candidate), Some(_)) => Some((second, candidate)),
        (Some(candidate), Some(_), _, _) => Some((first, candidate)),
        (_, _, Some(candidate), Some(_)) => Some((second, candidate)),
        _ => None,
    }
}

fn ground_move_cost(origin: [u8; 3], current: u8, candidate: u8) -> i64 {
    let candidate_cost = dist_sq(origin, ansi256_rgb(candidate));
    let current_cost = dist_sq(origin, ansi256_rgb(current));
    candidate_cost as i64 - current_cost as i64
}

fn ensure_ground_headroom(
    grounds: &mut [u8; GROUND_COUNT],
    ground_candidates: &[Vec<u8>; GROUND_COUNT],
    ground_needs: [f32; GROUND_COUNT],
) -> Option<bool> {
    let mut changed = false;
    for g in 0..GROUND_COUNT {
        let need = ground_needs[g];
        if need <= 0.0 || supports(grounds[g], need) {
            continue;
        }
        grounds[g] = nearest_supporting(&ground_candidates[g], need)?;
        changed = true;
    }
    Some(changed)
}

fn fit_foregrounds(
    ground_indices: [usize; GROUND_COUNT],
    fg_candidates: &[Vec<u8>; TOKEN_COUNT],
    needs: &[[f32; GROUND_COUNT]; TOKEN_COUNT],
    grounds: &[u8; GROUND_COUNT],
) -> Option<[u8; TOKEN_COUNT]> {
    let mut chosen = [0u8; TOKEN_COUNT];
    for (g, &token) in ground_indices.iter().enumerate() {
        chosen[token] = grounds[g];
    }
    for token in 0..TOKEN_COUNT {
        if ground_position(Token::ALL[token]).is_some() {
            continue;
        }
        chosen[token] = fit_token(&fg_candidates[token], &needs[token], grounds)?;
    }
    Some(chosen)
}

fn ground_needs(needs: &[[f32; GROUND_COUNT]; TOKEN_COUNT]) -> [f32; GROUND_COUNT] {
    let mut ground_needs = [0.0f32; GROUND_COUNT];
    for token_needs in needs {
        for g in 0..GROUND_COUNT {
            ground_needs[g] = ground_needs[g].max(token_needs[g]);
        }
    }
    ground_needs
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
