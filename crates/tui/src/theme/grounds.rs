//! Ground fitting for palette resolution: the nearest candidate grounds that keep their
//! foregrounds and the ground pairs at the target ratios.

use super::ansi::squared_distance;
use super::candidates::CandidateSpace;
use super::contrast::MIN_GRAPHIC_CONTRAST;
use super::palette::Token;
use super::token_data::{
    CARD_BACK_TABLE_PAIR, GROUND_TOKENS, TABLE_BACKGROUND_PAIR, TOKEN_DATA, TokenKind,
};

pub(super) const GROUND_COUNT: usize = GROUND_TOKENS.len();
const TOKEN_COUNT: usize = Token::ALL.len();
const MAX_GROUND_PASSES: usize = 8;

pub(super) fn token_position(token: Token) -> usize {
    Token::ALL
        .iter()
        .position(|&other| other == token)
        .unwrap_or(0)
}

pub(super) fn ground_indices() -> [usize; GROUND_COUNT] {
    std::array::from_fn(|g| token_position(GROUND_TOKENS[g]))
}

pub(super) fn ground_position(token: Token) -> Option<usize> {
    GROUND_TOKENS.iter().position(|&other| other == token)
}

pub(super) fn foreground_needs(
    field_edge: bool,
    text_target: f32,
) -> [[f32; GROUND_COUNT]; TOKEN_COUNT] {
    let mut needs = [[0.0f32; GROUND_COUNT]; TOKEN_COUNT];
    for row in &TOKEN_DATA {
        if ground_position(row.token).is_some() {
            continue;
        }
        let token = token_position(row.token);
        let base = match row.kind {
            TokenKind::Text => text_target,
            TokenKind::Graphic | TokenKind::Mark => MIN_GRAPHIC_CONTRAST,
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
            add(ground, MIN_GRAPHIC_CONTRAST);
        }
        if row.token == Token::Border && field_edge {
            add(Token::Background, MIN_GRAPHIC_CONTRAST);
        }
    }
    needs
}

pub(super) fn ground_needs(needs: &[[f32; GROUND_COUNT]; TOKEN_COUNT]) -> [f32; GROUND_COUNT] {
    let mut ground_needs = [0.0f32; GROUND_COUNT];
    for token_needs in needs {
        for g in 0..GROUND_COUNT {
            ground_needs[g] = ground_needs[g].max(token_needs[g]);
        }
    }
    ground_needs
}

pub(super) fn repair_grounds(
    origins: &[[u8; 3]; TOKEN_COUNT],
    ground_indices: &[usize; GROUND_COUNT],
    ground_candidates: &[Vec<u8>; GROUND_COUNT],
    ground_needs: [f32; GROUND_COUNT],
    field_edge: bool,
    space: CandidateSpace,
) -> Option<[u8; GROUND_COUNT]> {
    repair_greedy(
        origins,
        ground_indices,
        ground_candidates,
        ground_needs,
        field_edge,
        space,
    )
    .or_else(|| fit_grounds_in_order(ground_candidates, ground_needs, field_edge, space))
}

fn repair_greedy(
    origins: &[[u8; 3]; TOKEN_COUNT],
    ground_indices: &[usize; GROUND_COUNT],
    ground_candidates: &[Vec<u8>; GROUND_COUNT],
    ground_needs: [f32; GROUND_COUNT],
    field_edge: bool,
    space: CandidateSpace,
) -> Option<[u8; GROUND_COUNT]> {
    let mut grounds = std::array::from_fn(|g| space.nearest_index(origins[ground_indices[g]]));
    for _ in 0..MAX_GROUND_PASSES {
        let pairs_changed = repair_ground_pairs(
            &mut grounds,
            origins,
            ground_indices,
            ground_candidates,
            field_edge,
            space,
        )?;
        let headroom_changed =
            ensure_ground_headroom(&mut grounds, ground_candidates, ground_needs, space)?;
        if !pairs_changed && !headroom_changed {
            break;
        }
    }
    grounds_valid(&grounds, field_edge, space).then_some(grounds)
}

fn repair_ground_pairs(
    grounds: &mut [u8; GROUND_COUNT],
    origins: &[[u8; 3]; TOKEN_COUNT],
    ground_indices: &[usize; GROUND_COUNT],
    ground_candidates: &[Vec<u8>; GROUND_COUNT],
    field_edge: bool,
    space: CandidateSpace,
) -> Option<bool> {
    let table_background = (
        ground_position(TABLE_BACKGROUND_PAIR.0).unwrap_or(0),
        ground_position(TABLE_BACKGROUND_PAIR.1).unwrap_or(0),
        !field_edge,
    );
    let card_back_table = (
        ground_position(CARD_BACK_TABLE_PAIR.0).unwrap_or(0),
        ground_position(CARD_BACK_TABLE_PAIR.1).unwrap_or(0),
        true,
    );
    let mut changed = false;
    for (first, second, active) in [table_background, card_back_table] {
        if !active || space.contrast(grounds[first], grounds[second]) >= MIN_GRAPHIC_CONTRAST {
            continue;
        }
        let (position, candidate) = choose_ground_move(
            grounds,
            first,
            second,
            origins,
            ground_indices,
            ground_candidates,
            space,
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
    space: CandidateSpace,
) -> Option<(usize, u8)> {
    let first_candidate = space.nearest_contrasting(
        &ground_candidates[first],
        grounds[second],
        MIN_GRAPHIC_CONTRAST,
    );
    let second_candidate = space.nearest_contrasting(
        &ground_candidates[second],
        grounds[first],
        MIN_GRAPHIC_CONTRAST,
    );
    let first_cost = first_candidate.map(|candidate| {
        ground_move_cost(
            origins[ground_indices[first]],
            grounds[first],
            candidate,
            space,
        )
    });
    let second_cost = second_candidate.map(|candidate| {
        ground_move_cost(
            origins[ground_indices[second]],
            grounds[second],
            candidate,
            space,
        )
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

fn ground_move_cost(origin: [u8; 3], current: u8, candidate: u8, space: CandidateSpace) -> i64 {
    let candidate_cost = i64::from(squared_distance(origin, space.rgb(candidate)));
    let current_cost = i64::from(squared_distance(origin, space.rgb(current)));
    candidate_cost - current_cost
}

fn ensure_ground_headroom(
    grounds: &mut [u8; GROUND_COUNT],
    ground_candidates: &[Vec<u8>; GROUND_COUNT],
    ground_needs: [f32; GROUND_COUNT],
    space: CandidateSpace,
) -> Option<bool> {
    let mut changed = false;
    for g in 0..GROUND_COUNT {
        let need = ground_needs[g];
        if need <= 0.0 || space.supports(grounds[g], need) {
            continue;
        }
        grounds[g] = space.nearest_supporting(&ground_candidates[g], need)?;
        changed = true;
    }
    Some(changed)
}

fn fit_grounds_in_order(
    ground_candidates: &[Vec<u8>; GROUND_COUNT],
    ground_needs: [f32; GROUND_COUNT],
    field_edge: bool,
    space: CandidateSpace,
) -> Option<[u8; GROUND_COUNT]> {
    let table = ground_position(CARD_BACK_TABLE_PAIR.1).unwrap_or(0);
    let background = ground_position(TABLE_BACKGROUND_PAIR.1).unwrap_or(0);
    let card_back = ground_position(CARD_BACK_TABLE_PAIR.0).unwrap_or(0);
    let mut grounds = [0u8; GROUND_COUNT];
    for g in 0..GROUND_COUNT {
        let need = ground_needs[g];
        let candidate = ground_candidates[g].iter().copied().find(|&index| {
            if need > 0.0 && !space.supports(index, need) {
                return false;
            }
            if g == table
                && !field_edge
                && space.contrast(index, grounds[background]) < MIN_GRAPHIC_CONTRAST
            {
                return false;
            }
            if g == card_back && space.contrast(index, grounds[table]) < MIN_GRAPHIC_CONTRAST {
                return false;
            }
            true
        })?;
        grounds[g] = candidate;
    }
    Some(grounds)
}

fn grounds_valid(grounds: &[u8; GROUND_COUNT], field_edge: bool, space: CandidateSpace) -> bool {
    let position = |token: Token| ground_position(token).unwrap_or(0);
    let table = grounds[position(TABLE_BACKGROUND_PAIR.0)];
    if !field_edge {
        let background = grounds[position(TABLE_BACKGROUND_PAIR.1)];
        if space.contrast(table, background) < MIN_GRAPHIC_CONTRAST {
            return false;
        }
    }
    let card_back = grounds[position(CARD_BACK_TABLE_PAIR.0)];
    space.contrast(card_back, table) >= MIN_GRAPHIC_CONTRAST
}
