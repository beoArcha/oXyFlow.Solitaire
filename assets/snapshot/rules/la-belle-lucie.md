La Belle Lucie

Goal: move all 52 cards to the four foundations.

Layout: the whole deck is dealt face up into 17 fans of three cards and 1 fan of one card
(18 fans in all). There are 4 foundations and no stock or waste pile.

Moves:
- Foundations build up by suit from ace to king. Cards do not leave foundations.
- Move only the top card of a fan at a time.
- A fan accepts a card one rank lower in the same suit.
- An empty fan stays empty and accepts no card.

Redeal: twice per game, at any time you choose, gather the cards left in the fans, shuffle
them deterministically from the seed and redeal number, and lay them out again in threes
(the final fan may hold one or two cards). Move code: `D`.

Merci option: when `belle_lucie_merci` is on, once per game after the last redeal you may
pull one buried card out of a fan onto a foundation or accepting fan (`T3.1-F1`).

Winning: all 52 cards on the foundations.
