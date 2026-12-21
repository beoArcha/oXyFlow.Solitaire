# La Belle Lucie

## Goal

Move all 52 cards to the four foundations.

## Layout

- 52 cards, all face up.
- **Fans:** 17 fans of three cards and 1 fan of one card (18 fans in total). Every card can be seen, and only the top card of each fan is normally playable.
- **Foundations:** 4 piles built upward by suit from ace to king.
- There is no stock or waste pile; a redeal button sits beside the foundations and shows how many redeals remain.

## Moves

- **Foundations:** Aces move to empty foundations and build upward in suit to the king. Cards do not leave foundations.
- **Fans:** Play one card at a time onto a fan whose top card is one rank higher in the same suit.
- **Empty fans:** Stay empty and accept no card.

## Redeal

- Twice per game, whenever you choose, press the redeal key (`Shift+D`) or click the redeal slot beside the foundations.
- All cards still on the fans are gathered, shuffled deterministically (fixed by the deal seed and redeal number, so undoing a redeal restores the exact same layout), and dealt again in groups of three; the last fan may hold one or two cards.

## Winning

All 52 cards on the four foundations.

## Rule option

One row in Settings, Gameplay changes the rules of the next La Belle Lucie game:

- **La Belle Lucie merci:** Off (default) or **One card after last redeal**. When on, once per game after the second redeal is done, you may pull one buried card out of a fan and play it onto a foundation or an accepting fan.
