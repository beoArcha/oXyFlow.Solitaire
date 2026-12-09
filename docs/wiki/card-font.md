# Card font

oXySol draws its cards with characters, and the **Symbols** setting (Settings, Screen) chooses which characters:
Unicode, ASCII, or the oXySol card font. The game never needs the card font; this page says what it adds, how to
turn it on, and what to choose when your terminal shows squares instead of symbols.

## The three kinds of Symbols

- **Unicode** (the default) draws the suits (♠ ♥ ♦ ♣) and the marks with WGL4 characters only, a set that every
  common terminal font has.
- **ASCII** uses plain printable characters only, for example `>` for the focus and letters for the suits. The
  command-line option `--ascii` does the same for one run.
- **oXySol font** draws card glyphs from the oXySol Mono font: the suit signs of the face style and, for the
  International face, an emblem for the jack, queen and king. A face-up card that is large enough shows one of them in
  its centre. The font has glyphs for the International, German and Italian faces and for both back styles; the other
  face styles keep their Unicode symbols.

## The font

oXySol Mono is Cascadia Mono with the card glyphs added in the Unicode Private Use Area (U+E6BC to U+E6FF), under the
SIL Open Font License 1.1. Every release archive has it in its `fonts` folder (`oXySolMono-Regular.ttf`, with
`OFL.txt` and `NOTICE.md`). Install that file the way your system installs fonts.

## Turning it on

1. **Make the terminal use the font.**
   - **Classic Windows console:** set the **oXySol font** row (Settings, Screen) to On. The game switches the console
     to oXySol Mono at the same size, checks that the console really uses it, and puts your font back when you turn
     the row off or quit. When it works, Symbols changes to oXySol font by itself.
   - **Windows Terminal:** set the font face of your profile to `oXySol Mono`, or to a list that ends with it, for
     example `"font": { "face": "Cascadia Mono, oXySol Mono" }` (lists work from Windows Terminal 1.20.11381).
   - **Other terminals** keep their own font, and the oXySol font row says "unavailable". Set the font in the
     terminal's own settings if it can use oXySol Mono.
2. **Choose oXySol font under Symbols.** The first time, a **Graphics check** window shows the suits, the court
   emblems and the back in the card font and asks: "Do they look like card symbols, not like squares or blanks?"
   **Yes** turns the card font on. **No** or Esc keeps Unicode, and a notice says to install the font first and then
   choose it again.

## When you see squares or blanks

- **In the Graphics check:** the terminal is not using oXySol Mono. Answer No; the game keeps Unicode. Install the
  font, set it in the terminal (step 1), and choose oXySol font again.
- **On the oXySol font row:** "not installed" means the console does not have oXySol Mono, and "refused" means the
  console did not accept it. In both cases the Unicode symbols stay.
- **In Unicode mode** (suits or marks drawn as squares or question marks): your terminal font lacks even these
  common characters. Choose **ASCII** under Symbols, or start the game with `--ascii`.

The game draws the card font only after a Yes in the Graphics check or while the console uses oXySol Mono, so its
glyphs never appear as squares by surprise.
