Canfield

Goal: move all 52 cards to the four foundations.

Layout: 13 cards form the face-up reserve (only the top card is playable). The next card
starts the first foundation and sets the base rank for all four foundations. Four face-up
cards start the four columns. The other 34 cards form the stock. There are 4 foundations
and a waste pile.

Moves:
- Columns build down in alternating colors, wrapping round the corner (a king may go on an ace).
- By default only a whole column moves as one unit onto another column; the option
  `canfield_partial_move` allows any valid top run to move.
- Foundations build up by suit from the base rank, wrapping from king to ace, until each holds
  13 cards. Cards do not leave foundations.
- An empty column is filled immediately with the top card of the reserve. Once the reserve is
  empty, the top waste card or a column may fill an empty column.
- Only the top card of the reserve or waste may be played. Nothing is ever built on the reserve.

Stock: turns 3 cards to the waste (or 1 card when `canfield_draw_one` is on). When the stock
is empty, the waste turns back into the stock without shuffling as often as needed.

Winning: all 52 cards on the foundations.
