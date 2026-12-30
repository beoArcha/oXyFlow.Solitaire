# Monte Carlo

## Goal

Remove all 52 cards in pairs. Monte Carlo removes pairs of the same rank; Monte Carlo Thirteens removes pairs that add up to 13, and a king on its own. Nestor removes pairs of the same rank that need not touch.

## Layout

- Monte Carlo and Monte Carlo Thirteens: twenty-five face-up cards form a 5x5 grid. The remaining 27 cards wait face down in the stock.
- Monte Carlo and Monte Carlo Thirteens: removed pairs collect in the removed pile beside the grid. There is no waste pile and only one pass through the stock.
- Nestor has another board: eight columns of six face-up cards, with no rank twice in a column, and four reserve cards above them. There is no stock.

## Moves

- In Monte Carlo, pick a touching card of the same rank to remove both. In Monte Carlo Thirteens, pick a touching card so the two values add up to 13; a king is removed on its own with one pick. Cards touch horizontally, vertically or diagonally at a corner.
- Monte Carlo and Monte Carlo Thirteens: any time after removing at least one pair, press s or click the stock or the Close gaps button to close the gaps.
- Monte Carlo and Monte Carlo Thirteens: closing the gaps shifts every remaining card up in reading order (left to right, row by row) and fills the empty end slots from the stock.
- Monte Carlo and Monte Carlo Thirteens: once the stock is empty you can still close the gaps to bring remaining cards together, until all 52 cards are gone or no pairs touch.
- In Nestor, pick any two open cards of the same rank: the last card of a column or a reserve card. They need not touch, and there are no gaps to close.

## Controls

- **Left/Right/Up/Down** — Move the cursor. Up and Down also choose a card inside a column.
- **Enter / Space** — Pick a card, then pick a touching card to remove the pair. In Nestor the cards need not touch.
- **Esc** — Cancel the cards you picked up, or leave the game.
- **s** — Monte Carlo and Monte Carlo Thirteens: close the gaps in reading order and refill the grid from the stock.
- **a** — Send the cards under the cursor to the best target.
- **u / Ctrl+Z** — Take back the last move.
- **h** — Highlight a move you can make.
- **w** — Ask the solver whether the deal, and the game from here, can be won with every card known.

With the mouse: click a card, then click its match; double-click removes a pair when it has one match, and in Monte Carlo Thirteens a king goes with one click. Monte Carlo and Monte Carlo Thirteens: click the stock or the Close gaps button to close the gaps.

## Tips

- Check whether removing one more pair before closing the gaps brings another matching pair together after the shift.
- In Monte Carlo, when three cards of the same rank touch, look at which two leave the third beside another match once the gaps close.
- Stuck? Press h for a hint, or u to take a move back.
- In Monte Carlo Thirteens, a king always goes at once. When a card has two touching partners that make thirteen, consider which removal the shift then brings together.
- In Nestor, start with the pairs that uncover the longest columns, and keep the reserve cards for a rank that is stuck.

## Rule options

- **Gaps in grid (Monte Carlo, Monte Carlo Thirteens)**
  - Close by themselves — Monte Carlo and Monte Carlo Thirteens: gaps close by themselves right after each pair is removed. Monte Carlo and Monte Carlo Thirteens: once the stock is empty, gaps still close by themselves after each pair until all 52 cards are gone or no pairs touch.
- **Reserve cards (Nestor)**
  - Last one only — Nestor has another board: eight columns of six face-up cards, with no rank twice in a column, and four reserve cards above them in a row (only the last remaining one is open). There is no stock. In Nestor, pick any two open cards of the same rank: the last card of a column or the last remaining reserve card. They need not touch, and there are no gaps to close.
