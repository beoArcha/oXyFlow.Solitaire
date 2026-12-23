//! The fixed shape of the table in games whose rules and solver model must agree on it.

/// Golf: columns of face-up cards.
pub(crate) mod golf {
    /// Columns of the table.
    pub(crate) const COLUMNS: usize = 7;
    /// Cards dealt to each column.
    pub(crate) const COLUMN_CARDS: usize = 5;
}

/// TriPeaks: three overlapping peaks.
pub(crate) mod tripeaks {
    /// Rows of the three peaks together, the top row first.
    pub(crate) const ROWS: usize = 4;
    /// Cards in each row, the three peaks together.
    pub(crate) const ROW_LENS: [usize; ROWS] = [3, 6, 9, 10];
    /// Cards of the peaks.
    pub(crate) const POSITIONS: usize = 28;

    /// The two indices in `row + 1` that cover `(row, index)`, or `None` for the bottom row.
    pub(crate) const fn children_of(row: usize, index: usize) -> Option<[usize; 2]> {
        match row {
            0 => Some([2 * index, 2 * index + 1]),
            1 => {
                let left = index + index / 2;
                Some([left, left + 1])
            }
            2 => Some([index, index + 1]),
            _ => None,
        }
    }
}
