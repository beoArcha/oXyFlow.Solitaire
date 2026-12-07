# FreeCell

## Goal

Move all 52 cards to the four foundations.

## Layout

- 52 cards, all face up.
- 8 columns: the first 4 hold 7 cards, the other 4 hold 6.
- 1 to 4 free cells (4 by default).
- 4 foundations.

## Moves

- **Foundations:** By suit, ascending from the ace. No moves from foundations.
- **Tableau:**
  - **FreeCell:** Descending, alternating colors.
  - **Baker's Game:** Descending, in the same suit.
  - An empty column takes any card or run.
- **Cells:** A cell holds one card.
- **Allowed moves:**
  - Column to cell and cell to column.
  - Column to foundation.
  - Cell to foundation.
  - Column to column.
- **Moving runs between columns:** Moving *n* cards between columns needs a valid run and *n* ≤ (free cells + 1) × 2^(empty columns); an empty target column does not count as empty.

## Stock

FreeCell has no stock, and drawing from a stock is not supported.

## Winning

52 cards on the foundations.

## Variants

- **Baker's Game:** Same deal, cells, foundations, run limit, and win as FreeCell, except columns build down in the same suit instead of alternating colors.
- **Cells (rule option):** Both FreeCell and Baker's Game can be played with 1, 2, 3, or 4 free cells (4 by default).
