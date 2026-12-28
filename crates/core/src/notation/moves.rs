//! Move codes: `S` turns the stock, `<from>-<to>` moves cards with `x<n>` above one, and a removal
//! is named by its places (`W-P4.2` for a pair, `W-` for a lone king).

use crate::game::{StockKind, Variant};
use crate::moves::Move;
use crate::pile::PileRef;

use super::error::NotationError;
use super::pile::{pile_code, pile_description, read_pile_in};
use super::read_number;

/// The word of a stock turn, which has no target.
const STOCK_TURN: &str = "S";
/// The word of a redeal, which has no source or target.
const REDEAL: &str = "D";
/// Separates a pile from the one-based index of an extracted buried card (`T3.1-F1`).
const INDEX_SEPARATOR: char = '.';
/// Separates the source of a move from its target.
const TARGET_SEPARATOR: char = '-';
/// Separates a target from the number of cards when that number is above one.
const COUNT_SEPARATOR: char = 'x';
/// The smallest count a code writes after [`COUNT_SEPARATOR`].
const MIN_COUNT: u8 = 2;

/// The code of `mv` in the game of `variant`.
pub fn move_code(variant: Variant, mv: Move) -> String {
    match mv {
        Move::Stock => STOCK_TURN.to_owned(),
        Move::Redeal => REDEAL.to_owned(),
        Move::Extract { from, index, to } => format!(
            "{}{INDEX_SEPARATOR}{}{TARGET_SEPARATOR}{}",
            pile_code(variant, from),
            u16::from(index) + 1,
            pile_code(variant, to)
        ),
        Move::Transfer { from, to, count } => {
            let from = pile_code(variant, from);
            let to = pile_code(variant, to);
            if count < MIN_COUNT {
                format!("{from}{TARGET_SEPARATOR}{to}")
            } else {
                format!("{from}{TARGET_SEPARATOR}{to}{COUNT_SEPARATOR}{count}")
            }
        }
        Move::Remove { first, second } => {
            let first = pile_code(variant, first);
            match second {
                Some(second) => {
                    format!("{first}{TARGET_SEPARATOR}{}", pile_code(variant, second))
                }
                None => format!("{first}{TARGET_SEPARATOR}"),
            }
        }
    }
}

/// The English sentence of a move for the export's guide.
pub fn move_description(variant: Variant, mv: Move) -> String {
    match mv {
        Move::Stock => match variant.spec().stock {
            StockKind::RefillGrid => "close the gaps and refill from the stock".to_owned(),
            StockKind::None | StockKind::DrawToWaste | StockKind::DealRows => {
                "turn the stock".to_owned()
            }
        },
        Move::Redeal => "redeal the fans".to_owned(),
        Move::Extract { from, index, to } => format!(
            "extract card {} from {} to {}",
            u16::from(index) + 1,
            pile_description(variant, from),
            pile_description(variant, to)
        ),
        Move::Transfer { from, to, count } => format!(
            "move {} from {} to {}",
            card_count(count),
            pile_description(variant, from),
            pile_description(variant, to)
        ),
        Move::Remove {
            first,
            second: Some(second),
        } => format!(
            "remove the pair at {} and {}",
            pile_description(variant, first),
            pile_description(variant, second)
        ),
        Move::Remove {
            first,
            second: None,
        } => format!("remove the king at {}", pile_description(variant, first)),
    }
}

/// Reads a move code of the game of `variant`.
pub fn read_move(variant: Variant, text: &str) -> Result<Move, NotationError> {
    if text.is_empty() {
        return Err(NotationError::Empty);
    }
    if text == STOCK_TURN {
        return Ok(Move::Stock);
    }
    if text == REDEAL {
        return Ok(Move::Redeal);
    }
    let Some((source, target)) = text.split_once(TARGET_SEPARATOR) else {
        return Err(NotationError::Move {
            offset: 0,
            text: text.to_owned(),
        });
    };
    let target_at = source.len() + TARGET_SEPARATOR.len_utf8();
    if !variant.spec().pair_removal
        && variant.rules().facts().pyramid == crate::game::PyramidKind::None
        && let Some((pile_part, index_part)) = source.split_once(INDEX_SEPARATOR)
    {
        return read_extract(variant, text, pile_part, index_part, target, target_at);
    }
    let source = read_pile_in(variant, text, source, 0)?;
    if target.is_empty() {
        return if variant.spec().pair_removal {
            Ok(Move::Remove {
                first: source,
                second: None,
            })
        } else {
            Err(NotationError::Move {
                offset: target_at,
                text: text.to_owned(),
            })
        };
    }
    let (target, count) = read_target(variant, text, target, target_at)?;
    if variant.spec().pair_removal {
        return match count {
            Some((_, at)) => Err(NotationError::Move {
                offset: at,
                text: text.to_owned(),
            }),
            None => Ok(Move::Remove {
                first: source,
                second: Some(target),
            }),
        };
    }
    Ok(Move::Transfer {
        from: source,
        to: target,
        count: count.map_or(1, |(count, _)| count),
    })
}

fn read_extract(
    variant: Variant,
    text: &str,
    pile_part: &str,
    index_part: &str,
    target: &str,
    target_at: usize,
) -> Result<Move, NotationError> {
    let from = read_pile_in(variant, text, pile_part, 0)?;
    if !from.is_tableau() {
        return Err(NotationError::Pile {
            offset: 0,
            text: text.to_owned(),
        });
    }
    let index_at = pile_part.len() + INDEX_SEPARATOR.len_utf8();
    let value = read_number(index_part).map_err(|at| NotationError::Count {
        offset: index_at + at,
        text: text.to_owned(),
    })?;
    let index = value.checked_sub(1).ok_or_else(|| NotationError::Count {
        offset: index_at,
        text: text.to_owned(),
    })?;
    if target.is_empty() {
        return Err(NotationError::Move {
            offset: target_at,
            text: text.to_owned(),
        });
    }
    let (to, count) = read_target(variant, text, target, target_at)?;
    if let Some((_, at)) = count {
        return Err(NotationError::Move {
            offset: at,
            text: text.to_owned(),
        });
    }
    Ok(Move::Extract { from, index, to })
}

fn read_target(
    variant: Variant,
    text: &str,
    target: &str,
    target_at: usize,
) -> Result<(PileRef, Option<(u8, usize)>), NotationError> {
    let Some((pile, count)) = target.split_once(COUNT_SEPARATOR) else {
        return read_pile_in(variant, text, target, target_at).map(|pile| (pile, None));
    };
    let pile = read_pile_in(variant, text, pile, target_at)?;
    let count_at = target_at + target.len() - count.len();
    let count = read_number(count).map_err(|at| NotationError::Count {
        offset: count_at + at,
        text: text.to_owned(),
    })?;
    if count < MIN_COUNT {
        return Err(NotationError::Count {
            offset: count_at,
            text: text.to_owned(),
        });
    }
    Ok((pile, Some((count, count_at))))
}

fn card_count(count: u8) -> String {
    if count == 1 {
        "1 card".to_owned()
    } else {
        format!("{count} cards")
    }
}
