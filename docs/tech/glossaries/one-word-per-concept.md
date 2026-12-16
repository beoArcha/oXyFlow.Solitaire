# One word per concept: the term table of P8-67

**Abstract.** In eight translations one concept is sometimes written with two, three or four words: a deal is a
"game", a "hand" and a "distribution" in the same language, a hint is called help, a goal and a target are one word.
This table fixes one word per concept and language and lists every value that has to change. It replaces the term
table of the R6 report, which is not in the repository. It was built on 2026-12-16 from `main` (a5dc3d92) by
comparing each English value with its translations. The language glossaries in this folder and
`docs/tech/pl-glossary.md` follow it. A glossary entry that disagrees is corrected in the same task.

## Contents

1. [Rules for the whole table](#1-rules-for-the-whole-table)
2. [The table: one word per concept and language](#2-the-table-one-word-per-concept-and-language)
3. [Values to change, per language](#3-values-to-change-per-language)
4. [Key names come from placeholders](#4-key-names-come-from-placeholders)
5. [How a language task is checked](#5-how-a-language-task-is-checked)

## 1. Rules for the whole table

- **English "deal" is two concepts.** *Deal (A)* is one arrangement of the cards that a seed produces: "this deal is
  winnable", "winnable deals only". *Deal (B)* is the act of dealing cards, in Spider the deal of a new row:
  "deal a row", "deals left". Each language has one word for A and one for B. They may be the same word, as in English.
- **The game played and the deal (A)** may share a word, because they are the same thing on the board. The choice
  below follows what each language already uses most and what reads naturally.
- **Help and hint are different concepts.** Help is the window of keys and rules. A hint is a suggested move.
  "Win without help" in the achievements means without assistance (no hint, no undo) and stays with the help word.
- **The goal and the target are different concepts.** The goal is what the player must reach to win (the "Goal"
  heading of the guide and of the rules). A target is a place a carried card can go to.
- **The stock and turning the stock are different things.** A key or a button that turns the stock is named with a
  verb, never with the name of the pile alone.
- **Owner decisions (2026-12-12):** Dutch keeps "Hint" (QA-R6-44). Ukrainian keeps J/Q/K for the court cards (QA-R6-45).
- Width: every changed value must still fit at 100 × 30 (the fit tests of `cargo xtask check --quick`). If the chosen
  word does not fit, shorten the rest of the value, not the term.

## 2. The table: one word per concept and language

| Concept | de-DE | es-ES | fr-FR | it-IT | nl-NL | pl-PL | pt-BR | uk-UA |
|---|---|---|---|---|---|---|---|---|
| deal (A), one arrangement | Spiel | partida | donne | partita | spel | rozdanie | partida | роздача |
| deal (B), to deal / a deal of a row | austeilen / Austeilen | repartir / reparto | distribuer / distribution | distribuire / distribuzione | delen / delen | rozdać / rozdanie | distribuir / distribuição | роздати / роздача |
| winnable | lösbar | ganable | gagnable | vincibile | winbaar | do wygrania | vencível | виграшна (-ий, -і) |
| foundation | Fundament | base | fondation | fondazione | basis (pl. basissen) | stos końcowy | fundação | база |
| stock (the pile) | Talon | mazo | pioche | mazzo | stapel | talia | monte | колода |
| turn the stock (action) | ziehen ("Vom Talon ziehen") | pasar ("pasar mazo") | piocher | girare ("gira mazzo") | omdraaien ("stapel omdraaien") | dobierz ("dobierz z talii") | virar ("virar monte") | взяти з колоди |
| goal | Spielziel | objetivo | objectif | scopo | speldoel | cel gry | objetivo | мета |
| target | Ziel | destino | cible | meta | doel | cel | destino | ціль |
| hint | Hinweis | pista | indice | suggerimento | hint | podpowiedź | dica | підказка |
| help | Hilfe | ayuda | aide | aiuto | help | pomoc | ajuda | довідка |
| Settings (the screen) | Einstellungen | Ajustes | Paramètres | Impostazioni | Instellingen | Ustawienia | Configurações | Налаштування |
| restart | Neustart / neu starten | reinicio / reiniciar | reprise / recommencer | riavvio / riavvia | herstart / opnieuw | od nowa | reinício / reiniciar | спочатку (action); in a noun position, rephrase around "гра спочатку" |

The turn-the-stock verbs of es, it, pl and pt are the ones these languages already use in every value; they are listed
so that a new value does not bring a second verb. French and Dutch use two verbs today and are corrected in section 3.

## 3. Values to change, per language

Keys are written as `<file>.<table>.<key>`, for example `board.header.deal` is `[header] deal` in `board.toml`. The
lists name every value found on 2026-12-16; a value that the task finds and this list missed is changed the same way
and named in the report.

### de-DE

- **deal (A) → Spiel:** `common.select.no_search` (Blättern), `menu.seed.levels_prompt` and `menu.seed.levels_none`
  (Partien), `menu.winnable.on_hint`, `off_hint`, `no_search_hint` (Verteilung), `menu.winnable.options_hint` (Blatt).
- **winnable → lösbar:** `settings.row.winnable_only`, `settings.desc.winnable_only`, `settings.desc.klondike_passes`,
  `klondike_empty_column`, `golf_wrap`, `tripeaks_wrap`, `common.select.no_search`, `menu.winnable.options_hint` (gewinnbar).
- **hint → Hinweis:** `rules.golf.tips_3`, `rules.tripeaks.tips_3`, `settings.desc.no_moves_dialog` (Tipp).
  `rules.section.tips` "Tipps" means tips and stays.
- **stock → Talon:** `board.counter.recycled` (Stapel-Umläufe → Talon-Durchgänge, the word of the option
  `board.header.option.passes_*`), `settings.row.klondike_passes`, `settings.desc.klondike_passes`,
  `board.guide.winnable_note`, `rules.yukon.layout_6`. "Stapel" for any other pile stays.
- **turn the stock:** `board.action.turn_stock` "{key}: Talon" → "{key}: ziehen".
- **goal → Spielziel:** `board.guide.goal_title`, `rules.section.goal`.
- **key names:** `board.guide.window_scroll` and `help.command_line.footer_move` (section 4).

### es-ES

- **deal (A) → partida:** `common.select.no_search`, `settings.row.winnable_only`, `settings.desc.winnable_only`,
  `menu.winnable.on_hint`, `off_hint` (mano), `menu.winnable.options_hint`, `no_search_hint` (reparto). Deal (B)
  "reparto" in Spider stays.
- **key names:** section 4.

### fr-FR

- **deal (A) → donne:** `menu.seed.levels_prompt`, `menu.seed.levels_none` (parties). "Partie" for the game played
  (`board.confirm.*`) stays.
- **Settings → Paramètres:** `menu.winnable.options_hint` (Réglages), `settings.confirm.keep_interface` (réglages),
  `cli.help` (le réglage → le paramètre).
- **space before a colon:** every colon in a value has a space before it, as 150 values already do:
  `"Coups : {moves}"`, `"{key} : indice"`. About 54 values lack it, among them `board.header.moves`, `restarts`,
  `card_size`, `card_size_auto`, `deal`, `here`, `board.status.winnable_deal_unknown`, `winnable_here_unknown` and the 30
  `{key}:` footers of `board.toml`. Use an ordinary space, like the existing values.
- **turn the stock → piocher:** `board.guide.stock`, `board.moves.label.turn_stock`, `help.action.stock` ("tirer
  pioche" → "piocher"), `help.mouse.click_stock` ("Tirer de la pioche" → "Piocher").
- **statistics:** `stats.summary.fewest_moves` "Moins coups" → "Min. coups".
- **key names:** section 4.

### it-IT

- **deal (A) → partita:** `board.header.deal`, `board.status.winnable_deal_yes`, `_no`, `_unknown` (mano),
  `common.select.no_search`, `settings.row.winnable_only`, `settings.desc.winnable_only` (smazzate),
  `common.search.title`, `running`, `capped`, `menu.winnable.on_hint`, `off_hint`, `options_hint`, `no_search_hint`,
  `rules.control.winnable`, `rules.freecell.tips_1` (distribuzioni), and `help.action.toggle_winnable`,
  `help.game_menu.winnable`, `menu.footer.winnable` ("Risolvibili" → "Partite vincibili").
- **winnable → vincibile:** `common.search.title`, `running`, `slow`, `capped`, `capped_offer` (risolvibilità →
  vincibilità), `help.action.check_winnable`, `menu.winnable.on_hint`, `off_hint` (risolvibile).
- **deal (B) → distribuire:** `board.action.deal_row`, `board.guide.deal_row` ("nuova riga" → "distribuisci riga"),
  `board.moves.reason.no_deals` ("Nessuna riga rimasta" → "Nessuna distribuzione rimasta").
- **foundation → fondazione:** `board.action.quick_foundation`, `board.action.waste_quick_foundation`,
  `board.moves.label.waste_foundation` (base). `settings.desc.glyphs` "caratteri base" is no foundation and stays.
- **hint → suggerimento:** `board.action.hint`, `hint_move`, `hint_stock`, `hint_pair`, `hint_single`,
  `board.guide.hint`, `board.guide.legend_hint`, `board.moves.label.hint`, `board.moves.reason.no_hint` (aiuto).
  "Aiuto" stays for Help and in `achievements.item.win_without_help.*`.
- **target → meta:** `board.error.target_rejects`, `board.moves.reason.no_target`, `rules.control.select`,
  `settings.row.target_marks`, `settings.desc.aura_colour` (destinazione).
- **key names:** section 4.

### nl-NL

- **deal (A) → spel:** `menu.winnable.off_hint`, `menu.winnable.no_search_hint` (deal).
- **foundation → basis:** `board.guide.goal.klondike`, `board.guide.goal.freecell`, `rules.klondike.goal`,
  `rules.klondike.moves_3`, `rules.klondike.tips_2`, `rules.spider.goal`, `rules.freecell.goal`, `rules.yukon.goal`,
  `rules.yukon.moves_4` (fundament, fundamenten).
- **turn the stock → omdraaien:** `board.guide.stock`, `board.moves.label.turn_stock`, `help.action.stock` ("stapel
  draaien" → "stapel omdraaien"), `help.mouse.click_stock` ("Trek van de stapel" → "Stapel omdraaien");
  `board.action.turn_stock` "{key}: omdraaien" stays.
- **goal → speldoel:** `board.guide.goal_title`, `rules.section.goal` (Doel → Speldoel).
- **statistics:** `stats.history.winnable` "Winkans" (a chance) → "Winbaar".
- "Hint" stays (owner, QA-R6-44). **key names:** section 4.

### pl-PL

- **deal (A) → rozdanie:** `board.header.deal` ("Układ" → "Rozdanie"), `help.action.toggle_winnable`,
  `help.game_menu.winnable`, `menu.footer.winnable` ("Gry do wygrania" → "Rozdania do wygrania").
  `rules.section.layout` "Układ" is the layout and stays.
- **goal → cel gry:** `board.guide.goal_title`, `rules.section.goal`.
- **statistics:** `stats.summary.played` "Gry" (the same as the column Game) → "Rozegrane";
  `stats.summary.fewest_moves` "Ruchy" (the same as the column Moves) → "Min. ruchów".
- **key names:** section 4.

### pt-BR

- **deal (A) → partida:** `board.header.deal`, `board.status.winnable_deal_yes`, `_no`, `_unknown` (jogo),
  `common.select.no_search`, `settings.row.winnable_only`, `settings.desc.winnable_only`,
  `menu.winnable.options_hint`, `no_search_hint` (distribuição), `rules.control.winnable` (o jogo → a partida),
  `help.action.toggle_winnable`, `help.game_menu.winnable`, `menu.footer.winnable` ("Jogos vencíveis" → "Partidas
  vencíveis"). Deal (B) "distribuir", "distribuição" in Spider and in the layout rules stays.
- **key names:** section 4.

### uk-UA

- **deal (A) → роздача:** `board.header.deal`, `board.status.winnable_deal_yes`, `_no`, `_unknown`,
  `menu.seed.levels_prompt`, `menu.seed.levels_none`, `rules.control.winnable` (партія).
- **turn the stock → взяти з колоди:** `board.action.turn_stock` ("{key}: колода"), `board.guide.stock`,
  `board.moves.label.turn_stock`, `help.action.stock` ("Колода").
- **restart → спочатку:** спочатку is for the action (`Shift+R: спочатку`); in a noun position, rephrase around
  "гра спочатку" instead of using it as a noun. `achievements.item.win_after_restart.name` says "рестарт" and
  `board.confirm.restart_no_undo` did too; reword them with that phrase.
- **statistics:** `stats.summary.played` "Ігри" (the same as the column Game) → "Зіграно".
- J/Q/K stay (owner, QA-R6-45). **key names:** section 4.

## 4. Key names come from placeholders

Key names are written into these values and differ per language (German writes "Bild" in one place and "PgUp/PgDn" in
another):

| Key | en-US today | Becomes |
|---|---|---|
| `board.guide.window_scroll` | `{up}/{down}/PgUp/PgDn: scroll` | `{up}/{down}/{page_up}/{page_down}: scroll` |
| `help.command_line.footer_move` | `{up}/{down}/PgUp/PgDn: scroll` | `{up}/{down}/{page_up}/{page_down}: scroll` |
| `help.game_menu_keys.page` | `PgUp / PgDn` | `{page_up} / {page_down}` |
| `menu.seed.keys` | `Digits type the seed   Backspace Delete   Enter Continue   Esc Back` | `Digits type the seed   {backspace} Delete   {enter} Continue   {esc} Back` |

The code that shows these values fills the placeholders from the key names of `help.key.*`
(`crates/tui/src/widgets/overlay/guide_window.rs`, `crates/tui/src/widgets/overlay/tabs.rs`,
`crates/tui/src/screens/main_menu/seed.rs`, `crates/tui/src/widgets/overlay/help/game_menu.rs`). `help.key.backspace`
is new. This part is the first commit of P8-67, before any language. It changes the four values and adds
`help.key.backspace` in **every** locale under `locales/`, the hidden ones (cs, sv, tr, id, ro, ja, zh) included, with
the placeholders and each locale's own key names, so that the locale parity check stays clean. The language tasks then
only correct words.

## 5. How a language task is checked

- The language's glossary (`docs/tech/glossaries/<lang>.md`, Polish `docs/tech/pl-glossary.md`) carries the words of
  section 2.
- `cargo xtask-art locale-diff` is clean.
- The fit tests of `cargo xtask check --quick` pass.
- With the dev bridge, the board (Klondike and Spider, with the hint and a carried card), the game menu with the
  winnable switch, and Statistics are looked at in the language, and the report says what was seen.
