# Scorpion, Wasp and Three Blind Mice

Sources: [Scorpion (solitaire)](https://en.wikipedia.org/wiki/Scorpion_(solitaire)), PySolFC
[Scorpion](https://pysolfc.sourceforge.io/doc/rules/scorpion.html), PySolFC
[Wasp](https://pysolfc.sourceforge.io/doc/rules/wasp.html), and PySolFC
[Three Blind Mice](https://pysolfc.sourceforge.io/doc/rules/threeblindmice.html).

## Goal

Assemble four complete same-suit runs from King down to Ace and move them to the foundations.

## Layout

- **Deck:** 52 cards (one standard deck).
- **Columns, Scorpion and Wasp:** 7 columns of 7 cards. The first 4 columns hold 3 face-down cards under 4 face-up cards; the other 3 columns are all face up (49 cards in total).
- **Columns, Three Blind Mice:** 10 columns of 5 cards. The last 3 columns hold 3 face-down cards under 2 face-up cards; the other 7 columns are all face up (50 cards in total).
- **Stock, Scorpion and Wasp:** 3 face-down cards. Three Blind Mice has no stock.
- **Reserve, Three Blind Mice:** 2 reserve places with one face-up card each. Scorpion and Wasp have no reserve.
- **Foundations:** 4 foundations.

## Moves

- **Building:** Descending by rank in the **same suit** (for example, the 6 of spades on the 7 of spades). Nothing goes onto an ace.
- **Moving groups:** Any face-up card may be moved together with every card on top of it, in any order; only the bottom card of the moved group must fit the target.
- **Empty columns:**
  - **Scorpion and Three Blind Mice:** Only a king, or a group with a king at the bottom.
  - **Wasp:** Any face-up card or group.
- **Reserve (Three Blind Mice):** A reserve card may be played at any time onto a column that takes it. No card may be put into a reserve place, also not into an empty one.
- **Revealing cards:** An exposed face-down card turns over automatically.
- **Completing a run:** A complete same-suit King-to-Ace run at the end of a column moves automatically to a foundation, and any exposed face-down card beneath it flips. No other move to or from a foundation.

## Stock (Scorpion and Wasp)

- Deals the 3 stock cards face up onto the first 3 columns.
- Allowed at any time, even when a column is empty.
- No redeal.

## Winning

4 complete runs on the foundations.

## Winnable deals

The solver covers all three variants. With "Winnable deals only" on, a new game is a deal the solver has
proven winnable; the winnable check (`w`) and the curated deals work here too. Scorpion and Three Blind Mice are
slow to prove, so the game menu says their search can take long.

## Variants

- **Scorpion:** Empty columns accept kings only.
- **Wasp:** Empty columns accept any card or group.
- **Three Blind Mice:** Ten columns and two reserve cards instead of a stock; empty columns accept kings only.
