# UI inventory: colors, sizes and fonts

Reference for the owner and for the backlog cards on themes, interface size, table and card colors,
and low-vision and color-blind variants. It lists what the code does today. It changes no behavior.

**Method.** Every fact was read from the code. A source is the name of a file and, where it helps, of the function,
constant or type in it. Paths without a prefix are relative to `crates/tui/src/`. The word **unknown** marks what the code
does not decide. The contrast ratios in section 1.4 are **computed** with the WCAG 2 formula of `contrast_ratio`
(`theme/contrast.rs`) from the values in section 1.3; no test prints them. The 16-color tests use the reference RGB
values in `theme/ansi.rs`; the player's actual terminal palette is **unknown** here.

**Counts.** 24 color tokens (`Token::ALL`), 15 built-in themes (`ThemeId::ALL`) plus an optional user theme, 4 card sizes
(`SIZES`), 4 interface sizes (`SCALES`), 3 screen classes (`Class`), 3 glyph modes (`GlyphMode`), 4 color modes
(`ColorMode`), 5 Settings tabs (`Tab::ALL`).

---

## 1. Colors (theme tokens)

### 1.1 Mechanism

- A `Token` (`theme/palette.rs`) is a semantic slot. Components ask for tokens, never for colors. The one exception is the
  flags of the language selector (`i18n/flags.rs`, T-34).
- A `Swatch { rgb, ansi16 }` holds the color of one token. `Theme` resolves its palette once for its color depth:
  TrueColor emits the RGB value, normal Ansi16 the named 16-color value, and Ansi256 the nearest fixed ANSI-256 colors of
  the whole palette that keep every contrast pair at its limit (`theme/resolve.rs`, `theme/candidates.rs`,
  `theme/grounds.rs`); a palette that cannot meet every limit falls back to the nearest 256 color per swatch. In low
  vision, Ansi16 fits the named candidate colors (the four named grays in Monochrome) through the same resolver, keeping
  an already passing named color and never making `CardRed` equal `CardBlack`; true-color and 256-color output does not
  change. The four-colour suit colors are resolved the same way. `Swatch::resolve` alone still picks the single-swatch
  nearest 256 color (`rgb_to_ansi256` in `theme/ansi.rs`) for the rare direct use.
- The only 16-color pairs allowed below their target are the two entries of `ANSI16_EXCEPTIONS`
  (`theme/exceptions_tests.rs`, test-read, each with pair and reason): fixed White/Ivory/Light Grey card-face `CardRed` and non-spade four-color suits at 7:1;
  and the theme white card face at 7:1 for the same inks, where only named `Black` reaches 7:1 and is already the black
  suit/spade. On light card faces, non-Monochrome four-color `Clubs` uses named `Magenta` (4.59:1 on White/Ivory,
  3.64:1 on Light Grey; the 7:1 tints stay in the exception), while Monochrome keeps `DarkGray`; a test checks that
  every face tint and every non-Monochrome vision mode resolves the four suits to four distinct named colors at 16
  colors.
- The built-in themes are data: `assets/themes/<id>.toml`, embedded and checked by `theme/manifest.rs`. A `theme.toml` in
  the data directory (`AppPaths::data_dir()`) becomes `ThemeId::Custom` when it can be read and passes the contrast checks
  (`UserTheme::from_toml`).
- `Theme` (`theme/mod.rs`) gives the common styles: `style(fg, bg)`, `base` (Text on Background), `surface` (Text on
  Surface), `focus` (FocusFg on FocusBg), `active_tab` and `focused_button`.
- Color depth: `Settings::color_depth` uses the forced `ColorMode`, else the detected depth. `detect_color` (`caps.rs`)
  gives TrueColor on Windows always. Elsewhere `COLORTERM` gives TrueColor, `TERM` with `256color` gives 256 colors,
  otherwise it is 16. The host terminal is never asked.

Settings that change the palette of a theme:

| Setting | What it changes | Source |
|---|---|---|
| Color vision (P3-35) | Accent, focus, error, success, CardRed, Target, Selection, Hint and both auras; Monochrome makes every token gray. Protanopia and Deuteranopia share one palette. On a light table the marks and auras use dark colors instead of light ones. | `theme/vision.rs` (`remap`), `theme/vision_marks.rs` |
| Low vision (P3-34) | Text pairs reach 7:1, graphics 3:1, TextMuted equals Text | `theme/low_vision.rs` (`remap`) |
| Table color (P3-32) | Table: Green, Blue, Red, Gray, Brown, Black. A preset that fails the contrast of the theme is shifted to the nearest shade that passes. At 16 colors the named felt stays and the colors on it move. | `theme/table.rs`, `theme/named_felt.rs` |
| Face color (P3-33), Four-color deck (P3-35) | CardFace, CardRed and CardBlack; the four-color deck has black spades, red hearts, blue diamonds and green clubs (16-color light faces use named Magenta for clubs outside Monochrome, DarkGray within it) | `theme/face.rs` |
| Back color | CardBack and CardBackMark of the theme, of Monokai or of Dracula | `theme/card_back.rs` |

Table texture (`theme/table_feel.rs`) draws a faint mark on free table cells only: Felt `·` (ASCII `.`) or Lined `─` (`-`).

### 1.2 The tokens: purpose, class, and where they are used

Class: **Meaning** = the color tells a player something that the glyphs tell too; **Text** = words;
**Structure** = frames, panels, fills; **Highlight** = titles and button labels. Every token changes with the theme; the
last column names what else changes it. Low vision and the Monochrome mode can change most of them too.

| Token | Purpose | Class | Used in | Also changed by |
|---|---|---|---|---|
| `Background` | Screen background | Structure | every full screen, footer, `widgets/too_small.rs` | — |
| `Surface` | Dialog and panel background | Structure | dialogs, side panels, controls strip, docked help, language list, scroll bar, frame of the focused card | — |
| `Text` | Primary text on Background and Surface | Text | everywhere | — |
| `TextMuted` | Secondary text | Text | key lines, notes, blocked rows and controls, moves that cannot be made, unearned achievements (`screens/achievements.rs`) | — |
| `Accent` | Titles and highlights | Highlight | titles, headings, header row, logo, keys in footers, button labels, active tab, scroll thumb, win picture | color vision |
| `Border` | Border of an unfocused element | Structure | side panels, rules between sections, field frame (`widgets/edge.rs`), box of an offer in the main menu | — |
| `BorderFocus` | Border of the focused element | **Meaning** (focus) | focused card (`Mark::token`), dialogs, docked help, language list, focused banner | color vision |
| `FocusFg`, `FocusBg` | Text and background of the focused list item | **Meaning** (focus) | lists, settings rows, seed field, sliders of dialogs, focused buttons | color vision |
| `Error` | Error text | **Meaning** (error) | last event (`event_token` in `screens/board/controls.rs`), seed, statistics, achievements load failure (`screens/achievements.rs`), `widgets/too_small.rs` | color vision |
| `Success` | Success text | **Meaning** (success) | last event, queued notices (`events/notice.rs`), won games in the statistics (`result_token`), earned achievement icons and dates (`screens/achievements.rs`), the stem and the leaves of the rose (`celebration/street_light.rs`) | color vision |
| `Table` | Playing field | **Meaning** (the field) | `screens/board/view.rs`, settings preview, under card marks and auras | table color |
| `TableText` | Text on Table | Text | the field, aura color Text | — |
| `Slot` | Outline of an empty pile | **Meaning** (empty slot) | `look` in `widgets/card/mod.rs`, slot placeholders | — |
| `CardFace` | Face of a card | **Meaning** (card) | fill and normal frame of a face-up card | face color |
| `CardBack`, `CardBackMark` | Face-down card and the pattern on it | **Meaning** (card back) | `widgets/card/back.rs` | back color |
| `CardRed`, `CardBlack` | Rank and suit | **Meaning** (suit) | `Glyphs::suit_token` | face color, four-color deck, color vision (`CardRed`) |
| `Target` | Legal move target on Table | **Meaning** (target) | target frame, corners and halo | color vision |
| `Selection` | Selected card on Table | **Meaning** (selection) | `Mark::token`, aura color Selection | color vision |
| `Hint` | Hinted card on Table | **Meaning** (hint) | `Mark::token`, aura color Hint | color vision |
| `AuraFocus`, `AuraCarry` | Halo of the focused and of the carried cards | **Meaning** (focus, carry) | `Role::token` in `widgets/aura.rs` | aura color, color vision |

The frame of a focused card is `BorderFocus` on `Surface`. The frame of a selected, target or hinted card is the token of
the mark on `Table`. Any other card uses its own fill for the frame (`look` in `widgets/card/mod.rs`).

### 1.3 Value of every token in every theme

Format: `R,G,B · ansi16`. Source: `assets/themes/*.toml`. The test
`every_builtin_toml_parses_passes_contrast_and_matches_previous_table_token_by_token` pins the values.

| Token | Dark | Light | High Contrast | Monokai | Dracula | Nord | Gruvbox | Snowy Holidays | Fireworks Eve | Tokyo Night | Miami Day | Rio by Day | Venice by Night | Rose Garden | Chocolate Box |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Background | 24,28,38 · Black | 244,246,248 · White | 0,0,0 · Black | 39,40,34 · Black | 40,42,54 · Black | 46,52,64 · Black | 40,40,40 · Black | 232,242,252 · White | 6,10,24 · Black | 26,27,38 · Black | 255,241,226 · White | 255,245,214 · White | 18,8,20 · Black | 255,238,242 · White | 28,17,13 · Black |
| Surface | 36,42,58 · Black | 255,255,255 · White | 16,16,16 · Black | 46,47,39 · Black | 68,71,90 · Black | 59,66,82 · Black | 50,48,47 · Black | 250,253,255 · White | 16,24,52 · Black | 41,46,66 · Black | 255,255,255 · White | 255,253,243 · White | 40,18,40 · Black | 255,250,251 · White | 50,32,26 · Black |
| Text | 232,236,244 · White | 24,28,36 · Black | 255,255,255 · White | 248,248,242 · White | 248,248,242 · White | 236,239,244 · White | 235,219,178 · White | 16,32,52 · Black | 238,242,255 · White | 192,202,245 · White | 36,27,77 · Black | 18,46,42 · Black | 252,242,228 · White | 58,20,38 · Black | 255,241,230 · White |
| TextMuted | 184,194,214 · Gray | 96,104,116 · DarkGray | 255,255,255 · White | 185,182,164 · Gray | 190,195,225 · Gray | 216,222,233 · Gray | 213,196,161 · Gray | 68,88,112 · DarkGray | 172,188,222 · Gray | 169,177,214 · Gray | 90,74,120 · DarkGray | 88,88,62 · DarkGray | 208,184,198 · Gray | 116,74,90 · DarkGray | 214,186,172 · Gray |
| Accent | 140,190,255 · LightCyan | 18,76,160 · Blue | 0,255,255 · Cyan | 102,217,239 · LightCyan | 139,233,253 · LightCyan | 136,192,208 · LightCyan | 142,192,124 · LightGreen | 0,92,68 · Blue | 250,214,120 · LightYellow | 122,162,247 · LightBlue | 194,24,91 · Red | 0,104,60 · Blue | 238,198,112 · LightYellow | 168,22,84 · Magenta | 255,160,186 · LightMagenta |
| Border | 110,122,150 · Gray | 140,146,158 · Gray | 255,255,255 · White | 130,126,105 · Gray | 155,165,205 · Gray | 129,161,193 · Gray | 146,131,116 · Gray | 100,122,150 · DarkGray | 96,116,158 · Gray | 115,122,162 · Gray | 110,90,158 · DarkGray | 138,116,58 · DarkGray | 152,112,140 · Gray | 168,116,136 · DarkGray | 164,124,106 · Gray |
| BorderFocus | 255,214,102 · LightYellow | 0,12,40 · Black | 255,255,0 · Yellow | 230,219,116 · LightYellow | 241,250,140 · LightYellow | 235,203,139 · LightYellow | 254,128,25 · LightYellow | 140,92,10 · DarkGray | 255,214,102 · LightYellow | 224,175,104 · LightYellow | 59,42,122 · DarkGray | 168,30,98 · DarkGray | 246,208,120 · LightYellow | 28,88,60 · DarkGray | 255,186,206 · LightMagenta |
| FocusFg | 20,24,32 · Black | 255,255,255 · White | 0,0,0 · Black | 39,40,34 · Black | 40,42,54 · Black | 46,52,64 · Black | 40,40,40 · Black | 26,22,8 · Black | 10,16,34 · Black | 26,27,38 · Black | 255,255,255 · White | 28,26,6 · Black | 32,12,26 · Black | 255,255,255 · Black | 44,14,24 · Black |
| FocusBg | 255,214,102 · LightYellow | 28,92,196 · Blue | 255,255,0 · Yellow | 230,219,116 · LightYellow | 241,250,140 · LightYellow | 136,192,208 · LightCyan | 250,189,47 · LightYellow | 242,190,70 · LightYellow | 255,214,102 · LightYellow | 122,162,247 · LightBlue | 194,24,91 · Red | 255,200,20 · LightYellow | 246,208,120 · LightYellow | 34,96,66 · LightGreen | 255,186,206 · LightMagenta |
| Error | 255,160,150 · LightRed | 180,24,24 · Red | 255,128,128 · LightRed | 255,110,150 · LightRed | 255,155,155 · LightRed | 217,162,168 · LightRed | 252,111,95 · LightRed | 162,24,38 · Red | 255,130,145 · LightRed | 247,118,142 · LightRed | 194,65,12 · Red | 178,28,28 · Red | 255,142,132 · LightRed | 170,44,8 · Red | 255,150,112 · LightRed |
| Success | 150,230,160 · LightGreen | 20,116,48 · Green | 0,255,0 · LightGreen | 166,226,46 · LightGreen | 80,250,123 · LightGreen | 163,190,140 · LightGreen | 184,187,38 · LightGreen | 0,110,72 · Blue | 112,230,170 · LightGreen | 158,206,106 · LightGreen | 0,121,107 · Blue | 0,108,64 · Blue | 134,224,176 · LightGreen | 20,104,62 · Blue | 162,224,158 · LightGreen |
| Table | 40,120,80 · Green | 32,114,70 · Green | 0,0,0 · Black | 46,128,70 · Green | 40,130,94 · Green | 67,76,94 · Black | 60,56,54 · Black | 62,108,152 · Black | 20,38,82 · Black | 22,22,30 · Black | 255,248,237 · White | 0,108,122 · Black | 92,20,48 · Black | 156,58,92 · Black | 82,48,34 · Black |
| TableText | 236,246,240 · White | 245,252,248 · White | 255,255,255 · White | 255,255,255 · White | 255,255,255 · White | 236,239,244 · White | 235,219,178 · White | 244,250,255 · White | 234,242,255 · White | 192,202,245 · White | 36,27,77 · Black | 248,255,250 · White | 255,242,234 · White | 255,246,248 · White | 255,243,232 · White |
| Slot | 170,220,190 · LightGreen | 200,230,210 · White | 255,255,255 · White | 166,226,46 · LightGreen | 140,245,180 · LightGreen | 129,161,193 · Blue | 168,153,132 · DarkGray | 208,232,255 · White | 120,176,206 · LightCyan | 125,207,255 · LightCyan | 0,122,135 · Blue | 190,236,228 · White | 222,168,158 · LightCyan | 248,206,218 · White | 218,174,150 · Gray |
| CardFace | 250,250,244 · White | 255,255,255 · White | 255,255,255 · White | 248,248,242 · White | 248,248,242 · White | 236,239,244 · White | 251,241,199 · White | 255,255,255 · White | 250,248,242 · White | 225,230,250 · White | 255,255,255 · White | 255,255,255 · White | 253,247,235 · White | 255,255,255 · White | 255,250,242 · White |
| CardBack | 184,208,248 · White | 0,14,46 · Black | 0,160,255 · LightBlue | 30,31,26 · Black | 30,32,42 · Black | 216,222,233 · Gray | 213,196,161 · Gray | 0,20,52 · Blue | 32,128,104 · DarkGray | 122,162,247 · LightBlue | 194,24,91 · Red | 255,206,48 · Blue | 104,190,184 · DarkGray | 206,236,198 · Green | 240,142,172 · LightMagenta |
| CardBackMark | 16,20,40 · Black | 230,240,255 · White | 0,0,0 · Black | 230,219,116 · LightYellow | 139,233,253 · LightCyan | 46,52,64 · Black | 40,40,40 · Black | 236,246,255 · White | 246,252,248 · White | 26,27,38 · Black | 255,241,226 · White | 0,92,58 · White | 46,10,38 · White | 28,84,56 · Black | 60,16,32 · Black |
| CardRed | 166,20,20 · Red | 176,24,24 · Red | 160,0,0 · Red | 180,24,48 · Red | 185,25,30 · Red | 174,71,80 · Red | 204,36,29 · Red | 172,24,40 · Red | 190,32,48 · Red | 159,36,56 · Red | 179,18,63 · Red | 188,20,62 · Red | 180,20,44 · Red | 186,16,30 · Red | 186,18,30 · Red |
| CardBlack | 16,16,20 · Black | 20,20,24 · Black | 0,0,0 · Black | 39,40,34 · Black | 40,42,54 · Black | 46,52,64 · Black | 40,40,40 · Black | 18,28,44 · Black | 20,22,34 · Black | 26,27,38 · Black | 36,27,77 · Black | 16,40,44 · Black | 34,18,36 · Black | 44,18,32 · Black | 44,24,18 · Black |
| Target | 255,214,102 · LightYellow | 255,214,102 · Yellow | 0,255,0 · LightGreen | 230,219,116 · LightYellow | 80,250,123 · LightGreen | 163,190,140 · LightGreen | 184,187,38 · LightGreen | 255,222,120 · Yellow | 255,214,102 · LightYellow | 224,175,104 · LightYellow | 211,84,0 · Red | 255,226,110 · Yellow | 250,212,110 · LightYellow | 255,228,122 · Yellow | 255,218,122 · LightYellow |
| Selection | 150,220,255 · LightCyan | 80,200,255 · LightCyan | 0,255,255 · LightCyan | 118,224,244 · LightCyan | 139,233,253 · LightCyan | 136,192,208 · LightCyan | 131,165,152 · LightCyan | 140,225,255 · LightCyan | 140,225,255 · LightCyan | 125,207,255 · LightCyan | 0,122,135 · Blue | 160,240,255 · LightCyan | 142,228,250 · LightCyan | 172,240,255 · LightCyan | 150,232,240 · LightCyan |
| Hint | 255,196,110 · LightYellow | 255,186,70 · LightYellow | 255,255,0 · LightYellow | 255,198,70 · LightYellow | 241,250,140 · LightYellow | 235,203,139 · LightYellow | 250,189,47 · LightYellow | 255,200,120 · LightYellow | 255,150,170 · LightMagenta | 255,0,124 · LightMagenta | 194,24,91 · Magenta | 255,186,206 · LightYellow | 255,170,214 · LightMagenta | 255,204,158 · LightYellow | 218,192,255 · LightBlue |
| AuraFocus | 255,246,184 · LightYellow | 255,236,140 · Yellow | 255,255,0 · Yellow | 255,255,180 · LightYellow | 255,255,185 · LightYellow | 236,239,244 · White | 251,241,199 · White | 255,244,190 · LightYellow | 255,240,176 · LightYellow | 180,249,248 · LightCyan | 59,42,122 · DarkGray | 255,244,180 · LightYellow | 255,238,184 · LightYellow | 255,244,190 · LightYellow | 255,238,184 · LightYellow |
| AuraCarry | 210,244,255 · LightCyan | 172,240,255 · LightCyan | 0,255,255 · LightCyan | 210,255,255 · LightCyan | 230,255,255 · LightCyan | 235,203,139 · LightYellow | 142,192,124 · LightGreen | 200,248,255 · LightCyan | 188,240,255 · LightCyan | 187,154,247 · LightMagenta | 0,95,107 · Blue | 196,248,255 · LightCyan | 192,242,255 · LightCyan | 206,248,255 · LightCyan | 196,244,250 · LightCyan |

Tokens that share one RGB value, where both carry a meaning or a highlight:

| Theme | Equal tokens |
|---|---|
| Dark | BorderFocus, FocusBg, Target |
| High Contrast | BorderFocus, FocusBg, Hint, AuraFocus; Accent, Selection, AuraCarry; Success, Target; Table, Background |
| Monokai | BorderFocus, FocusBg, CardBackMark, Target; Success, Slot |
| Dracula | Accent, CardBackMark, Selection; BorderFocus, FocusBg, Hint; Success, Target |
| Nord | Accent, Selection, FocusBg; Success, Target; BorderFocus, Hint, AuraCarry; Border, Slot |
| Gruvbox | Success, Target; Accent, AuraCarry; Hint, FocusBg |
| Fireworks Eve | BorderFocus, FocusBg, Target |
| Tokyo Night | Accent, FocusBg, CardBack; BorderFocus, Target; Slot, Selection |
| Miami Day | Accent, FocusBg, CardBack, Hint; Slot, Selection |
| Venice by Night | BorderFocus, FocusBg |
| Chocolate Box | BorderFocus, FocusBg |

### 1.4 Contrast: what is computed and what the tests check

**What the tests check.** The lists of pairs are in `theme/palette.rs`, each checked by a test against the single
token table in `theme/token_data.rs`, which gives every token its name, kind and pairs.

- `TEXT_PAIRS` (17 pairs) must reach `ThemeId::contrast_target`: **7.0** in High Contrast, **4.5** in the other themes.
- `GRAPHIC_PAIRS` (5 pairs) and `MARK_PAIRS` (6 pairs) must reach **3.0**.
- The edge of the field (`Palette::field_edge_pair`) must reach 3.0 too: `Table` on `Background` without the field frame, `Border` on
  `Background` with it. The frame appears whenever the drawn felt is below that limit, with any table color.
- The same pair limits hold on the resolved colors of TrueColor, Ansi256 and Ansi16 for every built-in theme, every
  color-vision mode and low vision off/on, including the card-face tints and the four-color deck. TrueColor is the
  palette as written; Ansi256 is the pair-aware 256-color palette resolution; normal Ansi16 is the named palette after
  the static 16-color choices, with the colors on a chosen table color fitted to it; low-vision Ansi16 is the shared pair-aware named-color fit. Every below-limit pair must
  match `ANSI16_EXCEPTIONS` (`theme/exceptions_tests.rs`) with its reason; the test fails on an unmatched below-limit pair and
  on a listed exception that matches nothing.
- Color vision modes keep these targets (`every_color_vision_mode_keeps_contrast_targets`). In a simulation of each mode
  the meaning tokens keep a minimum color difference (`simulated_meaning_tokens_maintain_minimum_color_difference`).
  The color-vision remap follows the palette: on a light table (table luminance above 0.5, today only Miami Day) Target,
  Selection, Hint and both auras use dark colors, and Monochrome uses dark grays, while Light and Snowy Holidays keep the
  light colors for their dark felt; `built_in_themes_fall_on_the_expected_table_luminance_side` pins each built-in theme
  to its side.
- Both suit colors reach the target on every face color, and the count mark on every card back. Low vision reaches 7:1.
- Red and black cards, and focus and plain text, differ in RGB and in the 16 colors.
- `accessibility_tests/board.rs` checks that focus, selection, targets and halos differ **by glyph** in both glyph sets.

**What is not tested.** Other pairs, such as `CardFace` on `Table`, and the player's actual terminal palette: the
16-color tests use the reference ANSI-16 RGB values (`ANSI16_REFERENCE` in `theme/ansi.rs`); the only accepted
below-target pairs are the two entries of `ANSI16_EXCEPTIONS`. `sixteen_color_variants_use_only_named_colors` checks
that the palette colors are named ones.

`BorderFocus` is drawn on `Surface` at every one of its uses (the focused card, dialogs, docked help,
the language list and the focused banner), never on `Table`, so only the `Surface` pair is checked.
In the light themes' color vision modes the token keeps the theme's own color (`0,12,40` in Light,
`140,92,10` in Snowy Holidays, `59,42,122` in Miami Day): a frame bright enough to read as yellow or pink is 1.19:1 to 1.72:1 on the white
`Surface`.

**Computed ratios.** `T` = in `TEXT_PAIRS`, `G` = in `GRAPHIC_PAIRS`, `M` = in `MARK_PAIRS`, `E` = the field edge.

| Pair (fg on bg) | Dark | Light | High Contrast | Monokai | Dracula | Nord | Gruvbox | Snowy Holidays | Fireworks Eve | Tokyo Night | Miami Day | Rio by Day | Venice by Night | Rose Garden | Chocolate Box | Tested |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Text on Background | 14.39 | 15.75 | 21.00 | 13.94 | 13.36 | 10.84 | 10.75 | 14.50 | 17.64 | 10.59 | 14.14 | 13.30 | 17.71 | 14.35 | 16.71 | T |
| Text on Surface | 12.09 | 17.07 | 19.03 | 12.69 | 8.59 | 8.73 | 9.57 | 16.08 | 15.62 | 8.32 | 15.68 | 14.20 | 15.70 | 15.54 | 13.98 | T |
| TextMuted on Background | 9.51 | 5.20 | 21.00 | 7.28 | 8.19 | 9.25 | 8.59 | 6.45 | 10.34 | 8.10 | 7.05 | 6.69 | 10.61 | 6.54 | 10.11 | T |
| TextMuted on Surface | 7.99 | 5.63 | 19.03 | 6.63 | 5.27 | 7.45 | 7.65 | 7.15 | 9.15 | 6.36 | 7.82 | 7.15 | 9.40 | 7.08 | 8.46 | T |
| Accent on Background | 8.86 | 7.55 | 16.75 | 9.01 | 10.29 | 6.24 | 7.01 | 7.09 | 14.05 | 6.79 | 5.29 | 6.33 | 12.09 | 6.45 | 9.68 | T |
| Accent on Surface | 7.45 | 8.18 | 15.18 | 8.21 | 6.61 | 5.03 | 6.24 | 7.86 | 12.44 | 5.33 | 5.87 | 6.76 | 10.72 | 6.99 | 8.10 | T |
| FocusFg on FocusBg | 12.75 | 6.22 | 19.56 | 10.44 | 12.74 | 6.24 | 8.69 | 10.52 | 13.57 | 6.79 | 5.87 | 11.27 | 12.59 | 7.45 | 11.13 | T |
| Error on Background | 8.70 | 6.28 | 8.65 | 5.61 | 7.06 | 5.76 | 5.32 | 6.88 | 8.32 | 6.46 | 4.67 | 6.27 | 8.83 | 6.11 | 8.67 | T |
| Error on Surface | 7.31 | 6.81 | 7.84 | 5.10 | 4.54 | 4.64 | 4.74 | 7.63 | 7.36 | 5.08 | 5.18 | 6.70 | 7.83 | 6.61 | 7.26 | T |
| Success on Background | 11.45 | 5.43 | 15.30 | 9.58 | 10.38 | 6.13 | 7.14 | 5.58 | 12.77 | 9.35 | 4.80 | 5.99 | 12.43 | 6.09 | 12.06 | T |
| Success on Surface | 9.63 | 5.88 | 13.87 | 8.72 | 6.67 | 4.94 | 6.36 | 6.19 | 11.30 | 7.35 | 5.32 | 6.40 | 11.02 | 6.60 | 10.09 | T |
| TableText on Table | 4.88 | 5.67 | 21.00 | 4.89 | 4.72 | 7.49 | 8.45 | 5.25 | 13.05 | 11.14 | 14.86 | 6.03 | 11.98 | 6.24 | 10.66 | T |
| CardRed on CardFace | 7.34 | 7.02 | 8.42 | 6.33 | 6.12 | 4.77 | 4.82 | 7.20 | 5.75 | 6.07 | 6.83 | 6.35 | 6.40 | 6.60 | 6.33 | T |
| CardBlack on CardFace | 18.12 | 18.37 | 21.00 | 13.94 | 13.36 | 10.84 | 12.99 | 17.10 | 16.94 | 13.76 | 15.68 | 15.42 | 16.68 | 17.29 | 16.21 | T |
| CardBackMark on CardBack | 11.64 | 16.58 | 7.47 | 11.65 | 11.71 | 9.25 | 8.59 | 16.69 | 4.64 | 6.79 | 5.29 | 5.45 | 8.12 | 6.92 | 7.12 | T |
| AuraFocus on Table | 4.91 | 4.96 | 19.56 | 4.71 | 4.56 | 7.49 | 10.22 | 4.98 | 12.84 | 15.28 | 11.07 | 5.50 | 11.37 | 5.97 | 10.07 | T |
| AuraCarry on Table | 4.66 | 4.68 | 16.75 | 4.54 | 4.52 | 5.52 | 5.51 | 4.82 | 11.93 | 7.77 | 6.99 | 5.32 | 10.88 | 5.83 | 9.79 | T |
| BorderFocus on Table (not drawn: the frame is on Surface) | 3.87 | 3.28 | 19.56 | 3.44 | 4.23 | 5.52 | 4.59 | 1.04 | 10.54 | 8.99 | 11.07 | 1.13 | 8.89 | 1.26 | 7.30 | — |
| CardBack on Table (edge of a face-down card) | 3.45 | 3.23 | 7.47 | 3.39 | 3.43 | 6.39 | 6.76 | 3.31 | 3.04 | 7.14 | 5.57 | 4.12 | 6.04 | 5.18 | 5.08 | G |
| Slot on Table | 3.52 | 4.42 | 21.00 | 3.15 | 3.56 | 3.21 | 4.17 | 4.38 | 6.23 | 10.48 | 4.81 | 4.76 | 6.38 | 4.67 | 5.80 | G, M |
| Target on Table | 3.87 | 4.23 | 15.30 | 3.44 | 3.44 | 4.23 | 5.62 | 4.20 | 10.54 | 8.99 | 3.95 | 4.77 | 9.20 | 5.24 | 8.62 | G, M |
| Selection on Table | 3.59 | 3.11 | 16.75 | 3.20 | 3.41 | 4.31 | 4.31 | 3.77 | 10.03 | 10.48 | 4.81 | 4.79 | 9.16 | 5.25 | 8.37 | G, M |
| Hint on Table | 3.44 | 3.48 | 19.56 | 3.13 | 4.23 | 5.52 | 6.84 | 3.62 | 7.14 | 4.75 | 5.57 | 3.84 | 7.49 | 4.53 | 7.18 | G, M |
| Border on Surface (panel frame) | 3.33 | 3.12 | 19.03 | 3.31 | 3.77 | 3.74 | 3.58 | 4.31 | 3.73 | 3.22 | 5.80 | 4.44 | 4.17 | 3.68 | 4.18 | M |
| Table on Background (field edge without a frame) | 3.16 | 5.45 | 1.00 | 3.04 | 3.01 | 1.45 | 1.27 | 4.87 | 1.34 | 1.05 | 1.05 | 5.63 | 1.49 | 5.91 | 1.59 | E, not High Contrast, Nord, Gruvbox, Fireworks Eve, Tokyo Night, Miami Day, Venice by Night or Chocolate Box |
| Border on Background (field frame of the framed themes) | 3.96 | 2.88 | 21.00 | 3.64 | 5.87 | 4.64 | 4.02 | 3.89 | 4.22 | 4.10 | 5.23 | 4.16 | 4.70 | 3.40 | 4.99 | E, High Contrast, Nord, Gruvbox, Fireworks Eve, Tokyo Night, Miami Day, Venice by Night and Chocolate Box |
| BorderFocus on Surface (dialog and focused card frame) | 10.27 | 19.39 | 17.72 | 9.50 | 8.19 | 6.44 | 5.20 | 5.63 | 12.53 | 6.72 | 11.68 | 6.80 | 11.77 | 8.09 | 9.70 | M |
| CardFace on Table (edge of a face-up card) | 5.15 | 5.90 | 21.00 | 4.59 | 4.43 | 7.49 | 10.22 | 5.52 | 13.84 | 14.47 | 1.06 | 6.13 | 12.32 | 6.62 | 11.20 | — |
| FocusBg on Background | 12.22 | 5.74 | 19.56 | 10.44 | 12.74 | 6.24 | 8.69 | 1.52 | 14.15 | 6.79 | 5.29 | 1.43 | 13.28 | 6.65 | 11.60 | — |

**The focus frame in the light color vision modes (O-153).** Protanopia, Deuteranopia and Tritanopia
kept `BorderFocus` light (`250,240,100` yellow, `255,178,170` pink), which is 1.19:1 and 1.72:1 on the
white `Surface`. As a `Border` line on that ground, only a very dark color reaches 3:1; the three light
modes keep the theme's `0,12,40`, which is 19.39:1 on `Surface`. The felt goes darker than that frame
allows in Low vision on the light theme, but the frame is never drawn on the felt, so it is not checked
against it.

**`Border` on `Background` (2.88 in Light).** It is drawn only by `widgets/edge.rs`, as the one-cell
frame around the field, and only when `Theme::field_edge` says so. In Light every table color at true color and 256 colors stays 3:1 or more from
the background, so its 2.88 is never drawn, and the named border of 16 colors passes. `Theme::field_frame` draws `Text` where the
border of a player's own theme falls below 3:1. In Low vision the light felt drops below 3:1 against the background, the remap sets
`field_edge` and raises `Border` on `Background` above 3:1 before the frame appears.

**High Contrast field edge (P3-23).** `Table` and `Background` are both black there, and no pair of values can meet both
bars with white text: 7:1 on `Table` needs a `Table` luminance of at most 0.10, and 3:1 against black needs at least 0.10.
So the edge is a drawn line (owner decision 2026-11-19): `Palette::field_edge` is `true`, and
`widgets/edge.rs` draws a one-cell `Border` frame around the field. Nord, Gruvbox, Fireworks Eve, Tokyo Night, Miami Day, Venice by Night and Chocolate Box draw the same frame,
because their felt is a shade of the background too close to be an edge (1.45, 1.27, 1.34, 1.05, 1.05, 1.49 and 1.59). The board is laid out inside it (`FRAME_INSET`,
`Chrome::field` and `Chrome::body` in `layout/chrome.rs`), so no card covers the frame and no click lands on it. It costs
two columns and two rows.

---

## 2. Text styles (modifiers)

No `ITALIC` and no `DIM` is used.

| Modifier | For what | Where |
|---|---|---|
| **BOLD** | Rank and suit row in the centre of a 9×7 card | `widgets/card/face.rs` |
| BOLD | Headings of side panels, help, rules, command line, docked help and game list | `widgets/guide/mod.rs`, `widgets/overlay/`, `screens/game_select/list/draw.rs` |
| BOLD | Titles of screens, windows and sections in the shared form | `widgets/controls/heading.rs` |
| BOLD | Keys in the guide and moves in the list that work now | `widgets/guide/keys.rs`, `widgets/moves.rs` |
| BOLD | Frame of the offer in the main menu when it has the focus | `screens/main_menu/banner.rs` |
| BOLD | In Low vision: text of face-up cards, focus and target frames, target marks, auras | `widgets/card/mod.rs`, `widgets/aura.rs` |
| **BOLD and REVERSED** | Focused button of every screen and window; title of the docked help when it has the focus | `Theme::focused_button`, `widgets/controls/button.rs`, `widgets/overlay/dock/dock_view.rs` |
| **BOLD and UNDERLINED** | Active tab | `Theme::active_tab` |
| REVERSED | Entry of a key line under the mouse; focused or hovered move in the list | `widgets/footer.rs`, `widgets/moves.rs` |
| **UNDERLINED** | The seed of the game, which a click copies | `Facts::spans` in `screens/board/header.rs` |

Focus without modifiers: list rows use `FocusFg` on `FocusBg` and the marker `►` (`marker` in `widgets/focus.rs`). Cards use
a double frame, the marker `►` and the halo (section 5).

---

## 3. Sizes

All sizes are terminal cells. The size of the font is section 4.3. **Interface size** (P6-18) has the steps S, M (default), L
and XL. Everything that it changes is in `SCALES` (`layout/scale_table.rs`); when a step does not fit the window,
`InterfaceSize::fit` takes a smaller one. Values below that differ by step are written S / M / L / XL.

### 3.1 Card sizes

`SIZES` (`layout/size.rs`) has four card sizes. The steps are those of interface size M.

| Size W×H | Row gap | Step of face-up cards | Step of face-down cards | Step of the waste fan | Centre of a face-up card |
|---|---|---|---|---|---|
| 13×11 | 2 | 5 | 2 | 7 | 7×4 suit, no text row |
| 11×9 | 2 | 4 | 2 | 6 | 7×4 suit, no text row |
| 9×7 | 1 | 3 | 1 | 5 | text row and 5×3 suit |
| 7×5 | 1 | 2 | 1 | 4 | one suit symbol |

- Rank and suit are always in the corner labels of the top and bottom rows (`widgets/card/rows.rs`). The centre is chosen by
  `scale_for` (`widgets/card/face.rs`): from an interior of 7 rows the text row is dropped and the suit takes its place. A
  covered card shows only its header, unless the whole suit picture is visible (`draw_covered`).
- `compute_for_scale` (`layout/mod.rs`) takes the largest size that fits the board and is not above the Card size setting and
  `card_cap` (9×7 for S, 13×11 otherwise). 7×5 is the last resort.
- Columns are in `layout/columns.rs`, horizontal fans in `layout/fans.rs`, Pyramid in `layout/pyramid.rs`, TriPeaks in `layout/tripeaks.rs`, the grid of Monte Carlo in `layout/grid.rs`. Klondike Draw
  Three and Canfield fan the waste (`FAN_CARDS` 3). Canfield places stock, fanned waste, a single stacked reserve (showing
  its remaining card count as `xN` in the bottom corner) and four foundations (whose empty slots display the deal's base
  rank) over four tableau columns. La Belle Lucie places four foundations and a clickable redeal button slot (`Shift+D`,
  showing remaining redeals and a `Merci` badge when free) over a 6×3 grid of sideways-fanned piles so all 18 fans fit at
  100×30. Monte Carlo and Thirteens place a grid of 5×5 cards between the stock with its `Close gaps` button on the left and
  the removed cards on the right; at 7×5 the rows may touch or overlap by one row. Nestor places its four reserve cards on the left
  and its removed cards on the right, over eight columns. Pyramid uses the step of face-up cards for its rows.
- A card needs at least 3×2 cells to be drawn.

### 3.2 Fan steps (`layout/fan.rs`, `layout/scale.rs`)

- Step of face-up cards: half the card height plus −1 / 0 / +1 / +2, at least 2. Face-down cards: half of the face-up step
  of M plus −1 / 0 / 0 / +1, at least 1. Waste: the table value plus −1 / 0 / +1 / +2, at least 4.
- With spare rows the face-up step grows by one. Without room, face-down steps shrink first, then face-up steps, then the
  leading face-down cards become one counted row. The last resort is one row per card, with the newest cards visible.
- Low vision uses a step one larger where there is room.

### 3.3 Gaps and margins

| Gap or margin | Value | Source |
|---|---|---|
| Column gap, smallest | 1 / 1 / 1 / 2 | `GapsScale::min_gap` |
| Column gap, largest (grows with the window) | 2 / 3 / 4 / 5 | `GapsScale::max_gap` |
| Gap between groups of piles | 1 / 2 / 3 / 4 | `GapsScale::group_gap` |
| Gap in the TriPeaks base row | 1 / 2 / 3 / 4 | `GapsScale::tripeaks_base_gap` |
| Row gap above the tableau, card height below 9 | 1 | `FanScale::small_row_gap` |
| Row gap above the tableau, card height from 9 | 1 / 2 / 2 / 3 | `FanScale::tall_row_gap` |
| Card border | 1 cell on each side | `widgets/card/mod.rs` |
| Controls strip | 2 rows (`Now:` and `Do:`) | `layout/chrome.rs` |
| Side panel padding | `SIDE` 2 columns, `FRAME_ROWS` 2 | `widgets/guide/mod.rs` |
| Dialog | `chrome_columns` 4, `button_gap` 2 / 2 / 3 / 4, `BORDER_ROWS` 2, `BUTTON_ROWS` 2 | `DialogScale`, `widgets/overlay/dialog.rs` |
| Help window | `gap` 2 / 4 / 6 / 8, `key_padding` 1 / 2 / 3 / 4 | `HelpScale` |
| Tabs of the help and rules windows | `TAB_GAP` 2, `ARROW_COLUMNS` 3; game tabs `tab_padding` 2, `tab_gap` 1 | `widgets/overlay/tabs.rs`, `HowToPlayScale` |
| Keys in the guide | `KEY_GAP` 2, `MARKER_WIDTH` 2 | `widgets/guide/keys.rs` |
| Buttons of the seed screen, of the statistics | `BUTTON_GAP` 3, 2 | `screens/main_menu/seed.rs`, `screens/stats/view.rs` |

### 3.4 Screen classes (`layout/chrome.rs`, `ChromeScale`)

| Constant | Value |
|---|---|
| Smallest terminal (`MIN_WIDTH`, `MIN_HEIGHT` in `widgets/too_small.rs`) | 100 × 30; below it the "too small" notice shows |
| `BOARD_MIN_WIDTH`, kept for the board beside a panel | 100 columns |
| Standard class from (`standard_min_width`) | 126 / 130 / 134 / 138 columns |
| Wide class from (`wide_min_width`) | 174 / 180 / 186 / 192 columns |
| Side panel, Standard (`guide_width`) | 26 / 30 / 34 / 38 columns |
| Side panel, Wide (`guide_width_wide`) | 34 / 40 / 46 / 52 columns |
| Possible moves in the side column (`moves_rows`) | 15 / 15 / 15 / 16 rows; 24 / 24 / 25 / 26 from a column of 56 rows |

A Compact screen has no side panel. The header row is drawn only when there is no guide panel. The board keeps the size of
the window in `BoardScreen::screen`; every draw sets it first, so its start value `DEFAULT_SCREEN` (120 × 40) is never drawn.

### 3.5 Dialogs and windows

| Window | Size | Source |
|---|---|---|
| Text dialogs | width of the longest line, at most 56 / 64 / 72 / 82 and at least 22 / 24 / 28 / 32 text columns, plus 4 | `DialogScale`, `widgets/overlay/dialog.rs` |
| Help | width of its two columns, at least 74 / 80 / 88 / 96; height 58 / 60 / 64 / 68 % of the window, between 28 and 36 / 40 / 44 / 48 rows | `HelpScale`, `widgets/overlay/help.rs` |
| Rules (How to play) | box of the help window; text 70 / 76 / 84 / 92 columns | `HowToPlayScale`, `widgets/overlay/how_to_play/` |
| Command line | box of the help window | `widgets/overlay/command_line.rs` |
| Docked help | column beside the board, 26 / 30 / 34 / 38 to 52 / 60 / 68 / 76 columns | `DockScale`, `widgets/overlay/dock.rs` |
| Guide, where there is no panel | box 60 / 62 / 70 / 78, text 56 / 58 / 66 / 74 columns, 16 / 17 / 19 / 21 rows, then it scrolls | `GuideWindowScale`, `widgets/overlay/guide_window.rs` |
| Possible moves, where there is no panel | 50 / 54 / 62 / 70 columns | `MovesWindowScale`, `widgets/overlay/moves_window.rs` |
| Quick options | 74 / 76 / 84 / 92 columns | `QuickOptionsScale`, `widgets/overlay/quick_options.rs` |
| Player | width of its widest line (the table, the playing line, the rows Sound style and Sound or the line of keys), the rows Sound style and Sound under the list, one row for the line of keys above the buttons, at least one row of the list, and as many as fit above and below one free row; then it scrolls | `widgets/overlay/player_window/view.rs` |
| Win screen | section 8 | `widgets/overlay/win_layout.rs` |
| Box of an offer (low vision, a season) | 3 rows and those of its wrapped words, at most 78 columns | `screens/main_menu/banner.rs` |
| Last event in the controls strip | 42 columns with its sign (`EVENT_WIDTH`), at most half the row | `screens/board/controls.rs` |
| Seed field | 22 columns (`FIELD_WIDTH`), up to the length of a deal text (`MAX_FIELD_LENGTH`) | `screens/main_menu/seed.rs` |
| Statistics list | at least 4 rows (`MIN_LIST_ROWS`) beside 9 fixed rows (`FIXED_ROWS`) | `screens/stats/view.rs` |
| Volume slider | 21 columns (`TRACK_WIDTH`), step 5 (`STEP`) | `widgets/slider.rs` |
| Logo | 48 columns × 5 rows | `widgets/logo.rs` |

Windows of text scroll 3 lines per turn of the mouse wheel (`WHEEL_LINES`).

The quit question (`Ctrl+C` on every screen, `q` on every screen and window outside text fields, and `Esc` on the main menu) is a text
dialog drawn over any screen and window: `Tab` switches between its two buttons, `Esc` closes it and
brings back the window that was below it, and `Ctrl+C` in it quits at once. The question `Ctrl+C` or `q`
opens is a layer above everything, so the window below it keeps its docked side, its focus and any
running animation.

---

## 4. Glyphs and fonts

### 4.1 Glyph modes and how they are chosen

- `GlyphMode { Font, Unicode, Ascii }` (`glyph_mode.rs`), the Settings row "Symbols". The default is Unicode, or ASCII where
  Unicode is not detected (`Settings::for_caps`).
- `detect_unicode` (`caps.rs`) is always true on Windows. Elsewhere the first of `LC_ALL`, `LC_CTYPE` and `LANG` that is set
  must name UTF-8.
- `Glyphs::new` gives the symbols of a mode; Font starts from the Unicode set. `Glyphs::styled` adds the card styles.
- Font is drawn only after the graphics check (`widgets/overlay/graphics_check.rs`) confirmed it, or while the game has set
  the console to the font. Until then Unicode is drawn (`Settings::drawn_glyph_mode`).

### 4.2 The symbol sets

The sets are the constants `UNICODE` and `ASCII` in `glyphs.rs`. `every_unicode_glyph_field_is_wgl4` and the screen tests in
`wgl4/tests.rs` check Unicode symbols against the list in `is_wgl4`; `ascii_set_is_pure_ascii` checks the other set.

| Field | Unicode | ASCII | Drawn as |
|---|---|---|---|
| `suits` | ♣ ♦ ♥ ♠ | `c d h s` | corner labels and centre text of cards, unless the face style has its own |
| `focus_left` | ► | `>` | focus marker of cards and lists, right arrow of tabs and settings rows |
| `focus_right` | ◄ | `<` | left arrow of tabs and settings rows |
| `selected` | ● | `*` | mark of selected cards |
| `target` | `+` | `+` | both top corners of a target (all four in Low vision), middle of an empty target |
| `hint_source`, `hint_target` | `?→`, `→?` | `?>`, `>?` | marks of a hint |
| `recycle`, `spent` | ↑, `x` | `^`, `x` | empty stock that can, or cannot, be turned over |
| `face_down` | ▒ | `#` | card back without a style |
| `aura_focus`, `aura_carry`, `aura_target` | ░, ▓, · | `:`, `=`, `.` | halos (section 5) |
| `edge` | │ | `\|` | separator between the Settings tabs |
| `scroll_track`, `scroll_thumb` | ░, █ | `:`, `#` | scroll bars |
| `entry_on`, `entry_off` | •, × | `o`, `x` | moves that can, or cannot, be made |
| `proof_winnable`, `proof_unwinnable`, `proof_unknown`, `proof_unchecked` | √, ×, `?`, · | `+`, `x`, `?`, `.` | result of the solver in the statistics and in the facts `This deal` and `From here` of the board (O-115) |
| `star` | `*` | `*` | popular game |
| `favourite`, `not_favourite` | ♥, · | `!`, `.` | favourite game |
| `border` | plain line | not used | frame of the offer in the main menu |

Not fields of `Glyphs`: the sign of the last event, √ / × (ASCII `+` / `x`, `event_sign` in `screens/board/controls.rs`), and the
mark • (`o`) of a key that works now (`available_mark` in `widgets/guide/mod.rs`).

Frames:

| Frame | Unicode | ASCII | Source |
|---|---|---|---|
| Card, normal | `┌ ┐ └ ┘` `─` `│` | `+` `-` `\|` | `UNICODE_EDGES` and `ASCII_EDGES` in `widgets/card/frame.rs` |
| Card, target | as normal, with `+` in the corners | corners `+`, edges `~` and `!` | same |
| Card, hint | `╓ ╖ ╙ ╜` `─` `║` | corners `+`, edges `.` and `:` | same |
| Card, selected | `╒ ╕ ╘ ╛` `═` `│` | `*` | same |
| Card, focused | `╔ ╗ ╚ ╝` `═` `║` | corners `@`, edges `=` and `@` | same |
| Card, covered but face up | `┌ ┐ └ ┘` `·` | corners `+`, edges `.` and `:` | same |
| Card, covered and focused | `╔ ╗ ╚ ╝` `·` | corners `@`, edges `.` and `:` | same |
| Dialog, docked help | double line | `+` `-` `\|` | `widgets/overlay/dialog.rs` |
| Side panel, language list, field edge | single line | `+` `-` `\|` | `widgets/guide/mod.rs`, `widgets/edge.rs` |

Card styles (`card_style.rs`) are data in `assets/cards/`:

- Nine faces: International (default), French, German, Hungarian, Italian, Portuguese, Russian, Spanish and Swiss. They differ in the
  suit symbols, the court letters or both.
- Five backs: Lattice (▒, ASCII `#`, default), Carnival (◊, `x`), Ornament (┼, `%`), Snowmen (`*`, `*`; in Font mode a tile of snowmen), and Love letters (•, `&`; in Font mode an envelope over a small heart).
- In Font mode a card shows one large glyph, the court emblem or the suit, instead of the block picture. The glyphs are in the
  Private Use Area, U+E6BC to U+E6FF (`assets/cards/codepoints.toml`). International, French, German and Italian have them; the
  other five draw Unicode.

The suit pictures of the other modes (`widgets/card/art.rs`) use block characters in Unicode and `# / \ ^ v < > = |` in ASCII. There
are two sets: club, diamond, heart and spade, and baton, coin, cup and sword for the Portuguese, Spanish and Italian faces
(`pictograms = "latin"` in the `style.toml`). The four shapes of a set differ in both. The logo (`widgets/logo.rs`) has one form for each set.

### 4.3 Fonts: what the game can change

- **Most terminals: nothing.** The terminal decides the font and its size (T-13). The Settings rows then say so, with the zoom
  keys of the terminal (`screens/settings/font_rows.rs`).
- **Classic Windows console: font and size.** `FontZoom` in `src/console/font.rs` of the package `oxysol` uses the Windows calls
  `GetCurrentConsoleFontEx` and `SetCurrentConsoleFontEx`. The font found at the start comes back at exit.
  - Ctrl+Plus and Ctrl+Minus change the size by 2 pixels, from 8 to 72; Ctrl+0 resets it (P3-16).
  - **Font** has Default, Consolas, Lucida Console and Cascadia Mono. **Font size** has Default and 12, 14, 16, 18, 20, 24, 28 and
    32 pixels (P3-29, `settings/console_face.rs`).
  - **oXySol font** sets the console to the card font when it is installed (P5-02, `src/console/card_font.rs`). The game
    never installs it.
  - Low vision raises the font to at least 24 pixels (`LOW_VISION_MIN_FONT_SIZE`).
- The card font is `assets/fonts/oXySolMono-Regular.ttf`, built by `cargo xtask fonts`. In another terminal the player installs
  and selects it, and the graphics check asks whether the glyphs look right. `assets/fonts/oXySolSymbols-Regular.ttf` has the glyphs
  alone, for a player who keeps a font of their own ([tooling.md](tooling.md#oxysol-symbols-behind-a-font-of-the-player)). Both fonts
  hold the two-cell pictures of the seasons in U+E400 to U+E5EF, with plain Unicode (width-1 WGL4) and ASCII fallbacks in
  `assets/cards/seasons/plain.toml` (`card_style::SeasonPictures`). The game draws each season's lead picture before its name on the
  Seasons tab of Settings, the season's pictures on the top border of the seasonal question in the main menu (beginning and end),
  and the active season's pictures on both sides of the main-menu logo (using the season turned on last when more than one is on).

---

## 5. Aura: focus, carry and target halos (`widgets/aura.rs`)

- **Shape.** A ring of cells around the card or run. It is drawn only on free cells of the board, so it moves nothing and covers
  nothing, and it is cut at the edge of the board.
- **Symbols and tokens.** Focus ░ in `AuraFocus`, carried cards ▓ in `AuraCarry`, target · in `Target`, all on `Table`. Targets are
  drawn first, then focus, then carry.
- **Glow style** (the aura; the player reads "glow"). Halo is the form above. Frame draws lines: focus `┌ ─ │` (ASCII `+ - |`), carry `╔ ═ ║` (`# = H`); a target
  keeps its dot. Marks only draws no halo.
- **Glow width.** Thin is one cell, Thick two. **Glow color** is the theme's, or Text, Selection or Hint for all halos.
  **Glow around** is Everything or Focus only.
- **Target marks** switches the `+` marks on the cards and is separate from the aura.
- Low vision draws the halos bold.

---

## 6. Configurable today (Settings screen)

Source: `screens/settings/tab_fields.rs` (rows of each tab), `locales/en-US/settings.toml` (names), `settings.rs` and
`audio/options.rs`. The default of every row stands in `settings/defaults.rs` and is not repeated here. The table has every row of the Sound tab and the older rows of the other tabs; all
canonical rows are listed in `screens/settings/tab_fields.rs`. A row changes with ←/→ or Enter. Rows that need the sound output are locked
when it is unavailable (`is_unavailable` in `screens/settings/values.rs`), and rows under a switch that is off are
skipped (`screens/settings/dependencies.rs`; the rule of the sound rows is `SoundField::blocker` in `settings/sound_field.rs`).

These rows of the Sound tab end with a listen button of three columns (`[♪]` silent, `[■]` while its
sample plays, ASCII `[p]`/`[#]`; the playing form is also bold, and `Accent` on a row without the focus): Sound style, Music, the
genres, Fades on a win and Win celebration. Sound, Where it plays, the three effects rows and Player have no
button; an effect is heard when its level moves instead. The button column is always reserved on the
Sound tab, so rows never move. A click on a button focuses the row and plays or stops its sample
without changing the row's value, as `p` does. The footer says Listen, or Stop while the focused row's
sample plays, and omits `p` on a row without a button. With `Sound` off, no device, a build without sound, or the master level and every level the sample uses at 0%, there is no button and the reason line says why once per reason (never repeated as `(unavailable)` on every row); `p` then plays the unavailable cue (`screens/settings/listen.rs`,
`screens/settings/view.rs`). `t` (`SettingsCommand::Timbre`) takes the next sound style from any row of
the Sound tab and keeps the focus there; on the other tabs it behaves as `p` does there, and the
typed number field receives it as text.

| Row (`Field`) | Options | Notes | Source | Changed by |
|---|---|---|---|---|
| Language | the complete locales | tabs Popular and Display | `i18n/locale.rs` (`offered`); `settings.rs` | own setting (language) |
| Theme | Dark, Light, High Contrast, Monokai, Dracula, Nord, Gruvbox, Snowy Holidays, Fireworks Eve, Tokyo Night, Miami Day, Rio by Day, Venice by Night, Rose Garden, Chocolate Box, Custom (when `theme.toml` valid) | tabs Popular and Display; `assets/themes/*.toml` + optional `theme.toml` | `options.rs`, `settings.rs` | theme |
| Face style | the folders of `assets/cards/fronts/` | tab Cards | `card_style.rs`; `settings.rs` | card face |
| Back style | Lattice, Carnival, Ornament, Snowmen, Love letters (`assets/cards/backs/`) | tab Cards | `card_style.rs`; `settings.rs` | card back |
| Symbols | Unicode, ASCII, oXySol font | tab Display; the font draws as Unicode until it is confirmed (`drawn_glyph_mode`) | `options.rs`; `settings.rs` | glyphs |
| Reduced motion | on / off | tab Display, after Interface size; shows final static celebration frame at once | `options.rs`; `settings.rs` | own setting (`reduced_motion`) |
| Color depth | Auto, 16, 256, True color | tab Display; Auto = detected; Windows detects TrueColor (`detect_color`) | `options.rs`; `settings.rs` | own setting (color mode) |
| Sound | on / off and 0–100 in steps of 5, or typed | tabs Popular and Sound; the master of all sound | `audio/options.rs` | own setting (sound) |
| Sound style | Soft, Retro (the folders of `assets/audio/` with a `style.toml`) | tab Sound; `sound_style` in the code, Soft is `default` | `settings.rs`; `screens/settings/sound_rows.rs` | own setting (sound) |
| Music | as Sound | tabs Popular and Sound | `audio/options.rs` | own setting (sound) |
| Where it plays | Game only, Game and main menu | tab Sound, under Music | `audio/genres.rs` | own setting (sound) |
| Jazz, Pop, Electro, Calm, Winter holidays, Carnival, Valentine's Day | on / off each | tab Sound, under Music; at least one stays on | `audio/genres.rs` | own setting (sound) |
| Fades on a win | on / off | tab Sound, under Music | `audio/options.rs` | own setting (sound) |
| Game effects, Win effects, Menu effects | as Sound, one row each | tab Sound | `audio/options.rs` | own setting (sound) |
| Win celebration | General, Drum roll, Trumpets (outside a season with wins); Season, Season and general, General, Drum roll, Trumpets (while a season with wins is on) | tab Sound; needs no sound output | `settings/celebration.rs` | own setting outside a season; separate `season_win` inside one |
| Player window | opens the player window, which also changes Sound style and Sound; the window names `t` on Sound style and its key line names the remaining keys | tab Sound, last row; needs no sound output, the window says why nothing can be heard | `widgets/overlay/player_window.rs` | nothing |
| Auto-finish | on / off | tabs Popular and Gameplay; a forced win plays out | `settings.rs` | own setting (gameplay) |
| Guide | on / off | tab Gameplay; beside the board when wide enough | `settings.rs` | own setting (guide panel) |
| Seasons to ask about | Local, All | tab Seasons; limits the questions about a beginning and the automatic beginnings, never the end | `settings/seasons/choice.rs`; `screens/settings/season_rows.rs` | own setting (`seasons_asked`) |
| All seasons at once | Ask, Automatic, Off (`Mixed` while the seasons differ) | tab Seasons; sets the beginning of every season, turns none on or off | `screens/settings/season_rows.rs` | the seasons |
| One row for each season | a button On / Off, and for its beginning Ask, Automatic, Off | tab Seasons; the row shows the days of the season, the description what it changes. The main menu asks about a season or turns it on by its date | `settings/seasons.rs` (`SEASONS`); `screens/settings/season_rows.rs` | own setting (`seasons`) |

The other rows that change the look:

| Row | Options | Tab |
|---|---|---|
| Low vision | on / off | Popular, Display |
| Color vision | Normal, Protanopia, Deuteranopia, Tritanopia, Monochrome | Display |
| Interface size | S, M, L, XL | Display |
| Card size | Auto, Small (7×5), Medium (9×7), Large (11×9), Huge (13×11) | Popular, Cards |
| Face color | Theme, White, Ivory, Light gray, Dark | Cards |
| Four-color deck | on / off | Cards |
| Back color | Theme, Monokai, Dracula | Cards |
| Table color | Theme, Green felt, Blue, Red, Gray, Brown, Black | Cards |
| Table texture | Plain, Felt, Lined | Cards |
| Glow style, color, width, around | section 5 | Cards |
| Target marks | on / off | Cards |
| Quick move | on / off | Gameplay, Quick options |
| Waste card (`e`) | Off, To the focused pile, To the best pile | Gameplay, Quick options |
| While carrying | Legal targets only, Every pile | Gameplay; what `Left`, `Right`, `Tab` and `Shift+Tab` do while a card or pair is carried |
| Message when no move is left | on / off | Gameplay, Quick options; off: nothing opens by itself and the board says the game is lost; a hint opens the dialog, on or off |
| Winnable deals only | on / off | Popular, Rules and game selection (one switch, chosen answer bracketed); on: a new game searches for a proven winnable deal, a typed seed is dealt as typed, games with changed rules are not searched |
| Contents | What you can see, The whole game | System; the first is what the table shows, the second also gives the face-down cards, the stock in order, the seed and every move; the board command `x` uses it |
| File format | JSON, TOML | System; the text format of the file `x` writes |
| Full screen | Auto, On, Off | Display |
| Window size (own console window only) | 130×40, 195×60, 260×80 | Display |
| oXySol font, Font, Font size | section 4.3 | Display |

Quick options (`o` on the board) has Sound, Music, Glow around (blocked when Glow style is Marks only), Target marks, Guide, Possible moves, Auto-finish,
Quick move, Waste card (`e`) (blocked when Quick move is off), Message when no move is left, Hints may use, Stock cards remembered and Best move. A change there works at once and is saved for all games (`widgets/overlay/quick_options.rs`, `widgets/overlay/quick_aids.rs`).

Saved in `Settings` but not on this screen:
`undo_allowed` and `folded_families` (a family that is not in it is open,
`settings.rs`); they are offered in the game selection, where group headings carry
`[-]` (open) or `[+]` (folded, with game count) in both Unicode and ASCII modes, and the list
scrolls by mouse wheel (3 rows), `PageUp`/`PageDown`, `Home`/`End`, and the shared vertical
scroll bar (`widgets/scrollbar`, Unicode `█`/`░`, ASCII `#`/`:`, track click pages, thumb drag
scrolls) at its right edge whenever the list is longer than the view. The Settings list uses the
same shared scroll bar at its right edge whenever the active tab is longer than the view.

**Not configurable (no setting or code path found):** single spacings and fan steps (Interface size
changes them together), margins, per-token colors in the UI (a user `theme.toml` in `AppPaths::data_dir()` supplies a Custom theme, section 1.1), the
font and font size outside the classic Windows console, single aura and frame glyphs.

---

## 7. Gaps for accessibility (findings only; nothing is fixed here)

### 7.1 Meaning carried by color alone, or by hue pairs

1. **Equal colors for different meanings.** Focus and target are the same yellow in Dark, Monokai, Fireworks Eve and Tokyo Night
   (the focus frame there, not the focused list item, which is blue); focus and hint are the same in High Contrast, Dracula,
   Gruvbox and Miami Day (section 1.3). Shape carries the difference: frames, `►`, `+`, `?→` and the halo symbols.
2. **Error and success by hue only.** Closed by P3-35 for the last event on the board, which starts with √ or ×. The seed error and
   the message that the statistics cannot be read have only the color and their words.
3. **Red and black suits.** Closed by P3-35: the settings have a Four-color deck and Color vision modes. Suit shapes always differ.
4. **Selection, hint and carry: close hues.** Dark `Selection` (150,220,255) and `AuraCarry` (210,244,255) are both light cyan. Light
   `Target` (255,214,102) and `Hint` (255,186,70) are yellow and orange. These pairs rely on shapes.

### 7.2 Text and marks that may be too small or too faint

5. **Light: little margin.** `Selection` on `Table` is 3.11 and `Border` on `Surface` is 3.12, just above the bar of 3. The other contrast
   gaps of cards, marks and panel frames are closed by O-26 and P3-23 (section 1.4).
6. **Halo symbols have little ink.** `·`, `:` and `.` are small, and a halo is drawn only on free cells, so it may be broken around a
   crowded column. Aura size Thick and Aura style Frame help (P3-29).
7. **Suit pictures are small.** The picture is 5×3 at 9×7, and at 7×5 one suit character is left. At 7×5, 11×9 and 13×11 only the corner
   labels show the rank.
8. **No text scale outside the classic Windows console.** The terminal decides the text size. The smallest terminal is 100×30, so a
   large font in a small window can lead to the "too small" notice.

### 7.3 Other findings

9. **Wide and ambiguous characters.** Text width is counted with `chars().count()` everywhere. Many Unicode symbols of the set are of
   East Asian **Ambiguous** width (**external fact, not checked in this repository**). A terminal that draws them two cells
   wide would break the card layout. The code does not look at the width that the terminal uses.
10. **Windows is always taken as TrueColor and Unicode** (`detect_color`, `detect_unicode`). The host is not checked. The player can
    force a color mode and the ASCII symbols.
11. **16-color contrast is tested on reference values.** The tests cover all built-in themes, color-vision modes, low
    vision and card-face tints against the fixed ANSI-16 reference RGB values; the player's actual palette still
    decides the real contrast, and the two below-target categories are named in `ANSI16_EXCEPTIONS`.

---

## 8. Win screen (`widgets/overlay/win.rs`, `celebration.rs`)

- **Pictures.** Every win shows one of fourteen celebrations. Two drum rolls and two trumpets have an opening of their own
  (`celebration/drums.rs`, `celebration/trumpets.rs`) and then the same fireworks (`celebration/fireworks.rs`), in 41 columns × 5 rows.
  The four winter celebrations are scenes of 41 columns × 9 rows. In "Fireworks Eve" (`celebration/fireworks_eve.rs`) a clock over a town in
  snow strikes midnight, and the rockets go up left and right of it. In "Eve of Yule" (`celebration/eve_of_yule.rs`) a fire burns under
  three stockings beside a window with presents below it; snow falls behind the panes, then rockets go up there. In "The Snowman's Bow"
  (`celebration/snowman_bow.rs`) a snowman is built from the bottom up between two evergreens, a top hat drops onto his head, and he lifts it
  to bow and greet the player. In "Skaters on the Pond" (`celebration/skaters_pond.rs`) two skaters glide across a frozen pond from opposite
  banks beneath a starry sky, meet at the center to spin, and finish with raised arms above a figure-eight trail.
  The four carnival celebrations have the same size. In "Marigold Avenue" (`celebration/marigold_avenue.rs`) one drummer, then three, then five
  play in front of round hills and raise their sticks under fireworks. In "Make Room" (`celebration/make_room.rs`) a ribbon across an avenue
  tears, a float rolls in under the bunting and its dancer opens a fan of feathers. In
  "Paper Lanterns" (`celebration/paper_lanterns.rs`) a gondola comes from under a bridge while five lanterns light up, and its guests take off
  their masks. In "Masks Off" (`celebration/masks_off.rs`) a great mask winks at midnight and rises, and four guests throw their masks into the
  air.
  The two celebrations of Valentine's Day have the same size and follow their piece of music. In "A Light Across the Street"
  (`celebration/street_light.rs`) a pointed bud in a pot on a window sill opens into a rose, further with each bar; a light goes on in the window across
  the street, two people, one with long hair and one in a hat, come to look, and one petal falls onto the sill. In "Postmark Over the Valley" (`celebration/valley_post.rs`) a letter hops to the edge
  of a valley, leaps over it to the other house, and in a close picture gets its postmark. No season turns them on yet; the `win` command of the dev
  bridge opens them. Every frame has a Unicode and an ASCII form.
- **Color.** The picture is `Accent` on `Surface` (`draw_picture`). A scene may give its parts a color of their own, also a part
  that moves, with one place for each frame (`celebration/scene.rs`): in "Fireworks Eve" the tower and the snow are `Text` and the houses `TextMuted`; in "Eve of Yule" the stockings
  and the log are `Text`, and the window frame, the presents and the fireplace `TextMuted`; in "The Snowman's Bow" the snowman and the
  snowbank are `Text`, the evergreens `TextMuted`, and the snow, scarf and top hat `Accent`; in "Skaters on the Pond" the far snowy ridge and
  the near bank are `TextMuted`, the pond and skaters are `Text`, and the starry sky keeps `Accent`;
  in "Marigold Avenue" the drummers are `Text`, the hills and the ground `TextMuted`, and the drums `Accent`; in "Make Room" the float is `Text`,
  the crowd and the ground `TextMuted`, and the bunting and the feathers `Accent`;
  in "Paper Lanterns" the gondola is `Text`, the bridge and the water `TextMuted`, and the lanterns and the moon `Accent`; in "Masks Off" the
  guests are `Text`, the candlesticks and the floor `TextMuted`, and the masks `Accent`;
  in "A Light Across the Street" the pot, the lit window frame and the heads of the people are `Text`, the sill, the coats and the dark window
  `TextMuted`, the stem and the leaves `Success`, and the rose and the light `Accent`; in "Postmark Over the Valley" the houses and the envelope are `Text`, the valley, the address and the edge of the
  stamp `TextMuted`, and the letter, the lit windows, the heart and the postmark `Accent`. The caption under it says the same in
  words, so neither color nor the picture is needed.
- **Motion.** One frame lasts 200 ms (`FRAME_STEP`) and the whole at most 4 s (`MAX_DURATION`); then the last frame stays. The two
  celebrations of Valentine's Day have a time of its own for each frame, counted in the notes of their piece (`Pace::Music` in
  `celebration/playback.rs`), and end with it, after 14.8 s and 12.9 s. With **Reduced
  motion** the last frame is there at once, with no Skip button.
- **Layout.** From top to bottom: heading, picture, caption, time and moves, personal bests, sound controls, Skip, keys, and the buttons
  New game, Same seed and Menu. The box does not move while the picture plays (`layout_for` in `widgets/overlay/win_layout.rs`).
- **Controls.** Each works by key and by mouse (`widgets/overlay/win_controls.rs`):

| Control | Key | Effect |
|---|---|---|
| Win effects slider | `+` and `-`, or the arrows on the slider | volume by 5, saved for all games |
| Mute now | `x` | silences this win only |
| Mute always, Win sound on | `X` | switches the win effects off or on, saved for all games |
| Skip, while the picture plays | Esc | shows the last frame and stops the win sound |
| New game, Same seed, Menu | Tab or the arrows, then Enter | Esc closes the screen once the picture stands still |

Without a working sound (no device, no sound in the build, or Sound off) the win screen draws no sound controls at all: no slider, no mute buttons, no focus stops and no mouse targets, and their keys (`x`, `X`, `+`, `-`) do nothing there; a line says why there is no sound. Pressing `u` (undo) on the win screen shows `board.status.won_no_undo` in the footer until the next key, because a won game cannot be undone.

---

## Open questions

- The real color and width handling of the Windows host (items 9 and 10): unknown from the code.
- 16-color palettes and their real contrast (item 11): unknown, they depend on the player's terminal; the tests use the
  reference ANSI-16 values and document the two exceptions in `ANSI16_EXCEPTIONS`.
