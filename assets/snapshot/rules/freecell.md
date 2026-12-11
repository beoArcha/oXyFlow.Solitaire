FreeCell family: FreeCell, Baker's Game, Eight Off and Seahaven Towers

Goal: move all 52 cards to the four foundations. All cards start face up; there is no stock.

Layout:
- FreeCell and Baker's Game: 8 columns (the first 4 hold 7 cards, the other 4 hold 6) and
  1 to 4 free cells (4 by default, set by the freecell_cells option), all empty at the start.
- Eight Off: 8 columns of 6 cards; 8 free cells, the first 4 filled at the start.
- Seahaven Towers: 10 columns of 5 cards; 4 free cells, the 2 middle cells filled at the start.

Moves:
- Foundations build up by suit from the ace. No moves come from the foundations.
- FreeCell tableau builds down in alternating colors; Baker's Game, Eight Off and Seahaven
  Towers build down in the same suit.
- An empty column takes any card or run in FreeCell and Baker's Game; only a king or a run
  starting with a king in Eight Off and Seahaven Towers.
- A cell holds one card. Column-to-cell, cell-to-column, column and cell to foundation,
  and column-to-column moves are allowed.
- Moving a run of n cards needs a valid run and enough free cells and empty columns:
  in FreeCell and Baker's Game n is at most (free cells + 1) times 2^(empty columns),
  where an empty target column does not count as empty; in Eight Off and Seahaven Towers
  n is at most free cells + 1, and empty columns do not raise the limit.

Winning: all 52 cards on the foundations.
