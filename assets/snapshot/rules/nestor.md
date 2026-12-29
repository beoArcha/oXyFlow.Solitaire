Nestor

Goal: remove all 52 cards in pairs of the same rank.

Layout: 48 cards in 8 columns of 6 (`T1` to `T8`), all face up, with no rank twice in a column.
The last 4 cards are the reserve, one in each cell (`C1` to `C4`). Removed pairs collect in
`F1`. There is no stock and no waste pile, and an empty column or cell is not refilled.

Moves:
- Pick any two open cards of the same rank to remove both. The last card of a column and every
  reserve card are open. The cards need not touch, and suits do not matter.
- With `nestor_reserve_row` on, only the last remaining reserve card (`C4`, then `C3`, `C2`,
  `C1`) is open; the earlier reserve cards are blocked until the cards after them are removed.

Winning: all 52 cards removed (all 52 in `F1`).
