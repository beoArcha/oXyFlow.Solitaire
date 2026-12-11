How to read this export

This text describes one solitaire game in progress. It is written for a reader who cannot
see the board, so every card, pile and move has a short code.

Fields, in order:
- format: the version of this export format.
- game: the stable name of the variant (for example klondike_one, free_cell, tri_peaks).
- options: the rule options of this game. The game in the "game" field reads only the
  options that belong to it; the rest stand at their defaults.
- view: player or full (see below).
- counters: moves made so far, elapsed_seconds, and the stock counters that apply:
  recycles made, recycles_left (absent when the stock is unlimited or the game has no
  stock), and deals_left where a stock deal remains.
- piles: every pile of the game, each with its code and its cards from bottom to top.
  In the player view the stock pile has a count and lists only the face-up cards on its
  top (Pyramid shows its stock top). In the full view a pile may have face_down: the number
  of cards at its bottom that lie face down at the board.
- legal_moves: the codes of the moves that can be played now.
- rules: how this game is played.
- guide: this text.
- seed and moves (full view only): the deal's seed as a decimal string, and the codes of
  every move played from the start. Replaying them from the seed reproduces this position.

Card codes: rank then suit. Ranks are A 2 3 4 5 6 7 8 9 T J Q K (T is ten); suits are
S spades, H hearts, D diamonds, C clubs. A code is read rank first, then suit: the ace of
spades is written rank A then suit S, the ten of hearts rank T then suit H. XX is a
face-down card whose face is not shown.

Pile codes: S stock, W waste, T1.. tableau, F1.. foundation, C1.. free cell, R1.. reserve,
and P<row>.<position> for a pyramid or TriPeaks peak position. Indexes start at 1. The
bottom of a pile is listed first, so the last card of a pile is its top card.

Move codes: <from>-<to> moves cards between piles, with x<n> appended when more than one
card moves (T2-T5x3 moves 3 cards from tableau 2 to tableau 5). S alone turns the stock.
A removal names its places (W-P4.2 removes the pair at both; W- removes a lone king).

The two views:
- player (the default): what a player at the board can see. Face-down cards are XX, the
  stock gives its count and only its face-up top cards, and there is no seed and no move
  history. You cannot know which cards are hidden, the order of the stock, or what was
  played before. Do not guess hidden cards; say they are unknown when a question needs them.
- full: for a fault report. Every card by its face, the stock in order, face_down counts,
  the seed, and all moves played from the start.

To answer questions about the position: the top card of a pile is the last card listed for
it. legal_moves lists every move the rules allow right now; naming one of those codes is
how a move is described.
