# Cards, themes and sound

Everything on this page is in **Settings**. The tab **Popular** gathers what people change most often. On the tabs with
pictures a preview shows how your choice looks.

Every change counts at once and is saved at once. The mark `•` stands beside every setting that you have changed. To bring its
default back, press <kbd>Backspace</kbd> on that row or click the mark. **Reset all settings** on the tab **System** does this for all of them.
Your language, low vision, favorites, statistics, achievements and saved game stay.

## Cards

- **Nine face styles:** International, French, German, Italian, Spanish, Portuguese, Swiss, Hungarian and Russian, each
  with its own suit signs or letters on the jacks, queens and kings.
- **Five back styles:** Lattice, Carnival, Ornament, Snowmen and Love letters. The **back color** is a separate choice.
- **Face color:** the color of the theme, white, ivory, light gray or dark.
- **Four-color deck:** black spades, red hearts, blue diamonds and green clubs.
- **Card size:** `]` makes the cards larger, `[` makes them smaller and `0` lets the game choose the size that fits the
  window.
- **Table:** its color (the theme's own, green felt, blue, red, gray, brown or black) and its texture (plain, felt or
  lined).

## Themes

A theme is a set of colors for the whole game. There are fifteen: Dark, Light, High contrast, Monokai, Dracula, Nord,
Gruvbox, Snowy Holidays, Fireworks Eve, Tokyo Night, Miami Day, Rio by Day, Venice by Night, Rose Garden and Chocolate Box. You can see them in the
[pictures](gallery.md#themes).

You can also make your own: put a file named `theme.toml` into the
[folder of the game](questions.md#files). It then appears in the list as **Custom**, if its
colors are easy enough to read.

## The card font {#card-font}

The game needs no special font. If you want finer card pictures, it brings two fonts: **oXySol Mono**, a whole font for a
terminal that has one font only, and **oXySol Symbols**, only the card pictures, to put behind a font you already have.

1. **Install the fonts.** If you installed the game, this is done. If you use it without installing, open the folder `fonts`
   beside the game and install the files `oXySolMono-Regular.ttf` and `oXySolSymbols-Regular.ttf`.
2. **Let your terminal use them.** In the classic Windows console, set **oXySol font** to On in Settings, Display; it uses
   `oXySol Mono`. In any other terminal, either choose `oXySol Mono` as the whole font, or keep your font and put
   `oXySol Symbols` behind it.
3. **Set Symbols to oXySol font** in Settings, Display. The game shows a few card signs and asks whether they look right. If
   you answer No, nothing changes.

## Sound and music

The tab **Sound** has a switch and a volume for the music in the game, the music in the menu, the music of a win and the
effects, and a maximum volume above them all.

- **Sound style:** Soft or Retro. It changes how every sound and every piece of music is played.
- **Music:** jazz, pop, electro, calm, winter holidays and carnival. The last two belong to a [season](#seasons) and are
  off until you turn them on.
- **Win celebration:** a drum roll, trumpets, winter holidays, carnival or a random choice.
- **Player window:** hear every piece in full, move inside it, change its speed and set the equalizer.

There is no sound in the Linux version without installing, or when you play over a remote (SSH) connection.

## Seasons {#seasons}

A season dresses the game for a few weeks: the theme, the card back, the music and the win celebration change together.
Every season is off until you turn it on. When its days begin, the main menu asks you. In Settings, Seasons, you can
turn it on and off on any day, or let it begin and end by itself. When it goes off, your own choices come back.

- **Winter Holidays**, December 7 – January 6: snow, carols and fireworks at midnight.
- **Carnival**, January 28 – February 10: the drums of Rio de Janeiro and the masks of Venice.
