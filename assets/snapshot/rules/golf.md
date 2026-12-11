Golf

Goal: clear all 35 cards from the seven tableau columns by playing them onto the waste.

Layout: 35 cards in 7 columns of 5, all face up. The other 17 cards form the stock; the deal
turns the first stock card onto the waste, so 16 stay in the stock. There is one waste pile
and no foundation. Empty columns are not refilled.

Moves:
- The top card of a column goes onto the waste when its rank is one higher or one lower than
  the waste top, in any suit. Only the top card of a column can be played, one at a time.
- By default a king and an ace are not adjacent: only a queen goes onto a king and only a 2
  onto an ace. The golf_wrap option makes them adjacent, and the golf_king_stops option
  ends the chain on a king (nothing may be played onto it).
- Turning the stock puts one card on the waste; one pass only, no redeal. Cards never
  leave the waste.

Winning: every column empty, whatever is left in the stock.
