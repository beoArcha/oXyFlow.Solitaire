//! Colour-depth resolution of a theme palette. True colour and normal 16 colours keep the palette
//! as written; `named_felt` fits a chosen table colour at 16 colours. At 256 colours, and at 16 colours in low vision, the whole palette is fitted to the
//! fixed candidate colors so every contrast pair keeps its target, taking the nearest candidates
//! to the origin palette.

use super::ansi::{ansi256_rgb, rgb_to_ansi256};
use super::candidates::CandidateSpace;
use super::grounds::{
    GROUND_COUNT, foreground_needs, ground_indices, ground_needs, ground_position, repair_grounds,
    token_position,
};
use super::palette::{Palette, Swatch, Token};
use crate::caps::ColorDepth;

const TOKEN_COUNT: usize = Token::ALL.len();

/// The named-color candidate set for the low-vision 16-color fit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum NamedFit {
    All,
    Grayscale,
}

#[derive(Debug, Clone, Copy)]
struct Policy {
    keep_unfit: bool,
    distinct_red_black: bool,
}

const WHOLE_FALLBACK: Policy = Policy {
    keep_unfit: false,
    distinct_red_black: false,
};

const NAMED_FIT: Policy = Policy {
    keep_unfit: true,
    distinct_red_black: true,
};

/// Resolves `palette` for `depth`. True colour and normal 16 colours return `palette` unchanged;
/// 256 colours and the low-vision 16-color `NamedFit` return the nearest palette that keeps every
/// contrast pair at its target, or the unchanged/nearest colors when no palette does.
pub(super) fn resolve_palette(
    palette: &Palette,
    depth: ColorDepth,
    text_target: f32,
    named_fit: Option<NamedFit>,
) -> Palette {
    match depth {
        ColorDepth::TrueColor => *palette,
        ColorDepth::Ansi256 => {
            let space = CandidateSpace::Ansi256;
            resolve_space(palette, space, text_target, WHOLE_FALLBACK)
                .unwrap_or_else(|| nearest_palette(palette))
        }
        ColorDepth::Ansi16 => match named_fit {
            None => *palette,
            Some(fit) => {
                let space = CandidateSpace::Ansi16 {
                    monochrome: fit == NamedFit::Grayscale,
                };
                resolve_space(palette, space, text_target, NAMED_FIT).unwrap_or(*palette)
            }
        },
    }
}

fn nearest_palette(palette: &Palette) -> Palette {
    let mut resolved = *palette;
    for token in Token::ALL {
        let swatch = palette.swatch(token);
        let [r, g, b] = swatch.rgb;
        resolved.set(
            token,
            Swatch {
                rgb: ansi256_rgb(rgb_to_ansi256(r, g, b)),
                ..swatch
            },
        );
    }
    resolved
}

fn resolve_space(
    palette: &Palette,
    space: CandidateSpace,
    text_target: f32,
    policy: Policy,
) -> Option<Palette> {
    let origins = origins(palette, space);
    let ground_indices = ground_indices();
    let ground_candidates: [Vec<u8>; GROUND_COUNT] =
        std::array::from_fn(|g| space.sorted_candidates(origins[ground_indices[g]]));
    let fg_candidates: [Vec<u8>; TOKEN_COUNT] = std::array::from_fn(|token| {
        if ground_position(Token::ALL[token]).is_some() {
            Vec::new()
        } else {
            space.sorted_candidates(origins[token])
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
        space,
    )?;
    let chosen = fit_foregrounds(
        space,
        ground_indices,
        &fg_candidates,
        &needs,
        &grounds,
        policy,
    )?;
    Some(resolved_from_indices(palette, &chosen, space))
}

fn origins(palette: &Palette, space: CandidateSpace) -> [[u8; 3]; TOKEN_COUNT] {
    std::array::from_fn(|index| space.origin_rgb(palette.swatch(Token::ALL[index])))
}

fn fit_foregrounds(
    space: CandidateSpace,
    ground_indices: [usize; GROUND_COUNT],
    fg_candidates: &[Vec<u8>; TOKEN_COUNT],
    needs: &[[f32; GROUND_COUNT]; TOKEN_COUNT],
    grounds: &[u8; GROUND_COUNT],
    policy: Policy,
) -> Option<[u8; TOKEN_COUNT]> {
    let mut chosen = [0u8; TOKEN_COUNT];
    for (g, &token) in ground_indices.iter().enumerate() {
        chosen[token] = grounds[g];
    }
    for token in 0..TOKEN_COUNT {
        if ground_position(Token::ALL[token]).is_some() {
            continue;
        }
        chosen[token] = match fit_token(space, &fg_candidates[token], &needs[token], grounds) {
            Some(index) => index,
            None if policy.keep_unfit => fg_candidates[token].first().copied().unwrap_or(0),
            None => return None,
        };
    }
    if policy.distinct_red_black {
        enforce_distinct_card_colors(space, fg_candidates, needs, grounds, &mut chosen);
    }
    Some(chosen)
}

fn enforce_distinct_card_colors(
    space: CandidateSpace,
    fg_candidates: &[Vec<u8>; TOKEN_COUNT],
    needs: &[[f32; GROUND_COUNT]; TOKEN_COUNT],
    grounds: &[u8; GROUND_COUNT],
    chosen: &mut [u8; TOKEN_COUNT],
) {
    let red = token_position(Token::CardRed);
    let black = token_position(Token::CardBlack);
    if chosen[red] == chosen[black] {
        let candidates: Vec<u8> = fg_candidates[red]
            .iter()
            .copied()
            .filter(|&index| index != chosen[black])
            .collect();
        chosen[red] = fit_token(space, &candidates, &needs[red], grounds)
            .or_else(|| fg_candidates[red].first().copied())
            .unwrap_or(chosen[red]);
    }
}

fn fit_token(
    space: CandidateSpace,
    candidates: &[u8],
    needs: &[f32; GROUND_COUNT],
    grounds: &[u8; GROUND_COUNT],
) -> Option<u8> {
    candidates.iter().copied().find(|&index| {
        needs
            .iter()
            .enumerate()
            .all(|(g, &need)| need <= 0.0 || space.contrast(index, grounds[g]) >= need)
    })
}

fn resolved_from_indices(
    palette: &Palette,
    chosen: &[u8; TOKEN_COUNT],
    space: CandidateSpace,
) -> Palette {
    let mut resolved = *palette;
    for (index, &token) in Token::ALL.iter().enumerate() {
        let swatch = resolved.swatch(token);
        resolved.set(token, space.resolved_swatch(swatch, chosen[index]));
    }
    resolved
}
