use super::super::position::{COLUMN_CAPACITY, COLUMNS, SUITS};
use super::{MAX_DRAWS, Step};
use crate::solver_models::board::TableStepFields;
use crate::solver_models::search::Field;

const FIELDS: TableStepFields = TableStepFields {
    columns: COLUMNS,
    column: Field::below(COLUMNS),
    cards: Field::below(COLUMN_CAPACITY + 1),
    draws: Field::below(MAX_DRAWS as usize + 1),
    dest: Field::below(COLUMNS + 1),
    suit: Field::below(SUITS),
};

const _: () = FIELDS.assert_fits();

impl Step {
    pub(in crate::solver_models::klondike) fn pack(self) -> Option<u16> {
        FIELDS.pack(self.into_table())
    }

    pub(in crate::solver_models::klondike) fn unpack(raw: u16) -> Option<Self> {
        FIELDS.unpack(raw).map(Self::from_table)
    }
}
