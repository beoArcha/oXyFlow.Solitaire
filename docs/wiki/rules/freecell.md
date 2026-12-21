# FreeCell, Baker's Game, Eight Off and Seahaven Towers

Sources: [FreeCell](https://en.wikipedia.org/wiki/FreeCell), [Baker's Game](https://en.wikipedia.org/wiki/Baker%27s_Game),
[Eight Off](https://en.wikipedia.org/wiki/Eight_Off), [Seahaven Towers](https://en.wikipedia.org/wiki/Seahaven_Towers), and PySolFC
[FreeCell](https://pysolfc.sourceforge.io/doc/rules/freecell.html),
[Baker's Game](https://pysolfc.sourceforge.io/doc/rules/bakersgame.html),
[Eight Off](https://pysolfc.sourceforge.io/doc/rules/eightoff.html), and
[Seahaven Towers](https://pysolfc.sourceforge.io/doc/rules/seahaventowers.html).

## Goal

Move all 52 cards to the four foundations.

## Layout

- 52 cards, all face up.
- **FreeCell and Baker's Game:** 8 columns (the first 4 hold 7 cards, the other 4 hold 6); 1 to 4 free cells (4 by default), all empty at the start.
- **Eight Off:** 8 columns of 6 cards; 8 free cells, the first 4 filled at the start.
- **Seahaven Towers:** 10 columns of 5 cards; 4 free cells, the 2 middle cells filled at the start.
- 4 foundations.

## Moves

- **Foundations:** By suit, ascending from the ace. No moves from foundations.
- **Tableau:**
  - **FreeCell:** Descending, alternating colors. An empty column takes any card or run.
  - **Baker's Game:** Descending, in the same suit. An empty column takes any card or run.
  - **Eight Off and Seahaven Towers:** Descending, in the same suit. An empty column takes only a king or a run starting with a king.
- **Cells:** A cell holds one card. Any empty cell accepts any single card from a column.
- **Allowed moves:**
  - Column to cell and cell to column.
  - Column to foundation.
  - Cell to foundation.
  - Column to column.
- **Moving runs between columns:** Moving *n* cards between columns needs a valid run and:
  - **FreeCell and Baker's Game:** *n* ≤ (free cells + 1) × 2^(empty columns); an empty target column does not count as empty.
  - **Eight Off and Seahaven Towers:** *n* ≤ free cells + 1. Empty columns do not raise the limit.

## Stock

None of the FreeCell-family variants have a stock, and drawing from a stock is not supported.

## Winning

52 cards on the foundations.

## Variants

- **FreeCell:** Alternating colors, any card on an empty column, 1 to 4 free cells (4 by default).
- **Baker's Game:** Same deal, cells, foundations, run limit, and win as FreeCell, except columns build down in the same suit instead of alternating colors.
- **Eight Off:** 8 columns of 6 cards, 8 free cells (4 filled at the start), same-suit building, kings only on empty columns, run limit `free cells + 1`.
- **Seahaven Towers:** 10 columns of 5 cards, 4 free cells (2 middle cells filled at the start), same-suit building, kings only on empty columns, run limit `free cells + 1`.

## Rule options

**FreeCell free cells** in Settings, Gameplay sets the cells of the next FreeCell or Baker's Game: 1, 2, 3 or 4
(default). Eight Off always has 8 cells and Seahaven Towers always has 4. The winnable search and the winnable check
(`w`) work with every rule option; the curated deals are rated for the default rules.

## Winnable deals

The solver covers all four games with every rule option. With "Winnable deals only" on, a new game is a deal the
solver has proven winnable. On seeds 0–49, Eight Off was 100 % winnable and Seahaven Towers 80 % winnable, 18 %
unwinnable and 2 % unknown.
