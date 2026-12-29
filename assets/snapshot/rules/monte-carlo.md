Monte Carlo

Goal: remove all 52 cards in touching pairs. Monte Carlo removes pairs of the same rank;
Monte Carlo Thirteens removes pairs that add up to 13, and a king on its own.

Layout: 25 cards are dealt face up into a 5x5 grid (`T1` to `T25` in reading order, left to
right and row by row). The other 27 cards wait face down in the stock (`S`). Removed pairs
collect in `F1`. There is no waste pile.

Moves:
- Monte Carlo: pick a card in the grid and a touching card of the same rank to remove both.
- Monte Carlo Thirteens: pick a touching card so the two values add up to 13 (`T3-T8`); a
  king is removed on its own with one pick.
  Cards touch horizontally, vertically or diagonally at a corner.
- Close the gaps (`S`) at any time after removing at least one pair: the remaining cards
  shift up in reading order and the stock refills the empty slots at the end. One pass only;
  once the stock is empty, `S` still closes gaps while cards can shift up.
  With `monte_carlo_auto_close` on, gaps close and refill automatically after each pair
  and `S` is not used.

Winning: all 52 cards removed (all 52 in `F1`, grid and stock empty).
