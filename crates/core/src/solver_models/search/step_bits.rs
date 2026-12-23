//! The parts of a 16-bit step code (see [`Model::pack_step`](super::Model::pack_step)) that several
//! families write the same way. The step and the list of its fields belong to each family.

/// The code of the step that turns the stock where a step is only that or the play of one card.
const DRAW_CODE: u16 = 0;

/// One field of a step code: the numbers from 0 up to, not including, a limit.
#[derive(Clone, Copy)]
pub(in crate::solver_models) struct Field {
    limit: usize,
    pub(in crate::solver_models) bits: u32,
}

impl Field {
    /// The narrowest field for the numbers below `limit`, which are the values of a `u8` at most.
    pub(in crate::solver_models) const fn below(limit: usize) -> Self {
        assert!(limit > 1 && limit <= 1 << u8::BITS);
        Self {
            limit,
            bits: (limit - 1).ilog2() + 1,
        }
    }

    /// `value` as the lowest bits of a payload, or `None` when it is out of range.
    #[inline]
    pub(in crate::solver_models) fn checked(self, value: u8) -> Option<u16> {
        (usize::from(value) < self.limit).then_some(u16::from(value))
    }

    /// Moves the field out of the lowest bits of `raw`, or `None` when its value is out of range.
    #[inline]
    pub(in crate::solver_models) fn take(self, raw: &mut u16) -> Option<u8> {
        let value = (*raw & ((1 << self.bits) - 1)) as u8;
        *raw >>= self.bits;
        (usize::from(value) < self.limit).then_some(value)
    }
}

/// The payload of the top `count` cards of column `from` moving onto column `to`.
#[inline]
pub(in crate::solver_models) fn pack_run(
    (column, cards): (Field, Field),
    (from, to, count): (u8, u8, u8),
) -> Option<u16> {
    let (from, to) = (column.checked(from)?, column.checked(to)?);
    let count = cards.checked(count).filter(|&count| count > 0)?;
    Some(from | (to << column.bits) | (count << (2 * column.bits)))
}

#[inline]
pub(in crate::solver_models) fn unpack_run(
    (column, cards): (Field, Field),
    raw: &mut u16,
) -> Option<(u8, u8, u8)> {
    let (from, to) = (column.take(raw)?, column.take(raw)?);
    let count = cards.take(raw).filter(|&count| count > 0)?;
    Some((from, to, count))
}

/// The whole code of a step that turns the stock (`None`) or plays the card of one of `places`.
#[inline]
pub(in crate::solver_models) fn pack_draw_or_play(places: usize, play: Option<u8>) -> Option<u16> {
    match play {
        None => Some(DRAW_CODE),
        Some(place) => (usize::from(place) < places).then_some(u16::from(place) + 1),
    }
}

/// The step of a code of [`pack_draw_or_play`], built from `draw` or `play`.
#[inline]
pub(in crate::solver_models) fn unpack_draw_or_play<S>(
    places: usize,
    raw: u16,
    draw: S,
    play: fn(u8) -> S,
) -> Option<S> {
    if raw == DRAW_CODE {
        return Some(draw);
    }
    let place = u8::try_from(raw - 1).ok()?;
    (usize::from(place) < places).then(|| play(place))
}
