use super::TableStep;
use super::talon_pack::{pack_talon, unpack_talon};
use crate::solver_models::search::{Field, pack_run, unpack_run};

const TAG: Field = Field::below(4);
const TAG_STACK: u8 = 0;
const TAG_UP: u8 = 1;
const TAG_TALON: u8 = 2;
const TAG_DOWN: u8 = 3;

/// Bit-field widths for packing a [`TableStep`] into a `u16`.
#[derive(Clone, Copy)]
pub(in crate::solver_models) struct TableStepFields {
    pub(in crate::solver_models) columns: usize,
    pub(in crate::solver_models) column: Field,
    pub(in crate::solver_models) cards: Field,
    pub(in crate::solver_models) draws: Field,
    pub(in crate::solver_models) dest: Field,
    pub(in crate::solver_models) suit: Field,
}

impl TableStepFields {
    pub(in crate::solver_models) const fn assert_fits(self) {
        assert!(TAG.bits + 2 * self.column.bits + self.cards.bits <= u16::BITS);
        assert!(TAG.bits + self.draws.bits + self.dest.bits <= u16::BITS);
        assert!(TAG.bits + self.suit.bits + self.column.bits <= u16::BITS);
    }

    #[inline]
    pub(in crate::solver_models) fn pack(self, step: TableStep) -> Option<u16> {
        let (tag, payload) = self.tag_and_payload(step)?;
        Some(u16::from(tag) | (payload << TAG.bits))
    }

    #[inline]
    fn tag_and_payload(self, step: TableStep) -> Option<(u8, u16)> {
        match step {
            TableStep::Stack { from, to, count } => Some((
                TAG_STACK,
                pack_run((self.column, self.cards), (from, to, count))?,
            )),
            TableStep::Up { from } => Some((TAG_UP, self.column.checked(from)?)),
            other => self.pack_other(other),
        }
    }

    #[inline]
    fn pack_other(self, step: TableStep) -> Option<(u8, u16)> {
        match step {
            TableStep::Talon { draws, to } => Some((
                TAG_TALON,
                pack_talon(self.draws, self.columns, self.column, draws, to)?,
            )),
            TableStep::Down { suit, to } => {
                let payload =
                    self.suit.checked(suit)? | (self.column.checked(to)? << self.suit.bits);
                Some((TAG_DOWN, payload))
            }
            TableStep::Stack { .. } | TableStep::Up { .. } => None,
        }
    }

    #[inline]
    pub(in crate::solver_models) fn unpack(self, mut raw: u16) -> Option<TableStep> {
        let tag = TAG.take(&mut raw)?;
        let step = if tag <= TAG_UP {
            self.unpack_tableau(tag, &mut raw)?
        } else {
            self.unpack_other(tag, &mut raw)?
        };
        (raw == 0).then_some(step)
    }

    #[inline]
    fn unpack_tableau(self, tag: u8, raw: &mut u16) -> Option<TableStep> {
        if tag == TAG_STACK {
            let (from, to, count) = unpack_run((self.column, self.cards), raw)?;
            return Some(TableStep::Stack { from, to, count });
        }
        Some(TableStep::Up {
            from: self.column.take(raw)?,
        })
    }

    #[inline]
    fn unpack_other(self, tag: u8, raw: &mut u16) -> Option<TableStep> {
        if tag == TAG_TALON {
            let (draws, to) = unpack_talon(self.draws, self.dest, self.columns, raw)?;
            return Some(TableStep::Talon { draws, to });
        }
        Some(TableStep::Down {
            suit: self.suit.take(raw)?,
            to: self.column.take(raw)?,
        })
    }
}
