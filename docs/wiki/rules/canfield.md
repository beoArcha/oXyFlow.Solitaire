# Canfield

## Goal

Move all 52 cards to the four foundations.

## Layout

- 52 cards.
- **Reserve:** 13 cards dealt face up in a stack; only the top card can be played, and the pile shows how many cards remain.
- **Foundations:** 4 piles. The 14th card is placed on the first foundation and sets the **base rank** for all four foundations in that deal; empty foundations display this base rank.
- **Columns:** 4 tableau columns, each starting with 1 face-up card.
- **Stock and waste:** the remaining 34 cards form the stock, which turns onto a waste pile.

## Moves

- **Foundations:** One per suit, starting with the base rank and building upward in suit, wrapping round the corner from king to ace, until each holds 13 cards. Cards do not leave foundations.
- **Columns:** Build downward in alternating colors, wrapping round the corner (a king may be placed on an ace). By default only a **whole column** moves as one unit onto another column; the option **Canfield column moves** allows moving any correctly ordered run from the top of a column.
- **Empty columns:** Filled immediately with the top card of the reserve. Once the reserve is empty, an empty column may be filled with the top waste card or by moving a column into it.
- **Reserve:** Only the top card may be played onto a foundation or a column. Nothing is ever built on the reserve.
- **Waste:** Only the top card of the waste may be played.

## Stock

- Turns 3 cards at a time onto the waste (fewer if fewer remain), or 1 card at a time when the **Canfield stock draw** option is set to **Draw 1**.
- When the stock runs out, the waste turns back into the stock without shuffling as many times as needed.

## Winning

All 52 cards on the four foundations.

## Rule options

Two rows in Settings, Gameplay change the rules of the next Canfield game:

- **Canfield stock draw:** Draw 3 (default) or Draw 1.
- **Canfield column moves:** Whole column only (default) or Part of a column.
