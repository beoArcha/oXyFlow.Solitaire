# Japanese Glossary (ja-JP)

Japanese texts in oXySol must use this glossary for consistency. Japanese nouns do not inflect for
plural (the `OtherOnly` rule), so a counted key has only the `_other` form — there is no `_one`,
`_few` or `_many`. The translation follows `locales/en-US` at commit
`be341e8fdeac5ff35dc14b845c5a32a15c30a4cf` (`be341e8f`).

## Contents

1. [Tone and style](#tone-and-style)
2. [Punctuation and spacing](#punctuation-and-spacing)
3. [Card names, suits and colors](#card-names-suits-and-colors)
4. [Main glossary table](#main-glossary-table)
5. [Game families and variants](#game-families-and-variants)
6. [Short board pile codes](#short-board-pile-codes)
7. [Sources](#sources)

## Tone and style

- **Polite です/ます form** in sentences, explanations, prompts, and notices.
  Example: `このディールは勝てます。` (This deal is winnable.)
- **Short noun forms (体言止め) or concise verb phrases** on buttons, headers, footers, and labels.
  Example: `ヒント` (Hint), `設定` (Settings), `山札をめくる` (Turn the stock).
- **Natural Japanese**, not word-for-word translation from English. Use established Japanese
  solitaire terminology (`組札`, `場札`, `山札`, `捨て札`, `最善手`) rather than literal
  calques.
- **Terminal cell width awareness**: each full-width Japanese character (hiragana, katakana, kanji,
  and full-width punctuation) takes **2 terminal cells**; ASCII characters take **1 cell**. A
  30-column panel fits about 15 full-width characters. Keep header answers, column headings, and
  footer labels concise; if a value is too wide, shorten surrounding wording, never swap a glossary
  term.
- **One term per concept**: keep `目標` (goal) distinct from `移動先` (target), `ヒント` (hint)
  distinct from `ヘルプ` (help), `山札` (stock pile) distinct from `山札をめくる` (action), and
  `やり直す` (redo) distinct from `リスタート` (restart).

## Punctuation and spacing

- **Prose (sentences, rules, descriptions, dialogs)**: use full-width Japanese punctuation —
  `、` (comma), `。` (period), `！` (exclamation), `？` (question), `「」` (quotation marks),
  `（）` (parentheses). Full sentences end with `。`; buttons, headings, menu items, and footers
  take no trailing period.
- **Tight UI (headers, footers, key hints, short labels)**: use compact ASCII punctuation where the
  English source does — `: ` (ASCII colon + space) and `...` or `…` (single U+2026 ellipsis, 1 cell
  wide). Example: `{key}: ヒント`, `手数: {moves}`, `このディール: {answer}`.
- **No spaces between Japanese words** and **never insert full-width spaces (`　`)** around ASCII,
  digits, or placeholders. Adjacent Japanese and ASCII/numbers normally take no space (`52枚`,
  `100×30`, `{key}キー`); keep a single ASCII space only where it separates distinct UI tokens such
  as `{key}: ヒント`, `{when} · {result} · シード {seed}`, or footer column gaps matching English.
- **Katakana middle dot (`・`)**: use `・` inside multi-word katakana names (`ラ・ベル・ルーシー`,
  `シーヘブン・タワーズ`). Keep `·` (U+00B7) for metadata separators (`{when} · {result}`).
- **Prolonged sound mark (`ー`)**: follow standard Japanese katakana orthography (`ソリティア`,
  `スパイダー`, `フリーセル`, `スコーピオン`).
- **Variant labels**: separate the game name and qualifier with a full-width comma `、`
  (`クロンダイク、1枚引き`, `スパイダー、2スート`, `ピラミッド、リラックス`).

## Card names, suits and colors

### Ranks

Card face ranks (`board.rank.*` and `board.word.*`) keep `A`, `2`–`10`, `J`, `Q`, `K` so card
names stay short and clear on the board. In rules prose, `エース`, `ジャック`, `クイーン`,
`キング` or `A`, `J`, `Q`, `K` may be used consistently (`A`–`K` preferred for brevity).

| English | Japanese | Notes |
|---|---|---|
| A / ace | A（エース） | `A` in `board.rank.*` and `board.word.*`; `A` or `エース` in rules prose |
| 2–10 | 2–10 | Digits stay as digits |
| J / jack | J（ジャック） | `J` in `board.rank.*` and `board.word.*` |
| Q / queen | Q（クイーン） | `Q` in `board.rank.*` and `board.word.*` |
| K / king | K（キング） | `K` in `board.rank.*` and `board.word.*` |

### Standard suits

| English | Japanese | Symbol | Notes |
|---|---|---|---|
| clubs | クラブ | ♣ | |
| diamonds | ダイヤ | ♦ | Short standard Japanese form (not `ダイヤモンド`) |
| hearts | ハート | ♥ | |
| spades | スペード | ♠ | |

### Card display format

- `board.name.card` uses `{suit}の{rank}` — e.g. `スペードのA`, `ハートのK`, `ダイヤの10`.
- Notice suit comes first, followed by `の`, then rank.

### Color and suit

`色` (red or black: `赤` / `黒`) and `スート` (suit: クラブ, ダイヤ, ハート, スペード) are
distinct concepts. "Alternating colors" is `赤黒交互` (or `色が交互`); "same suit" is `同じスート`;
"by suit" is `スート別` or `同じスートで`.

### Traditional deck suits (from `cards.toml`)

| Key | English | Japanese | Deck style and notes |
|---|---|---|---|
| `rose` | roses | バラ | Swiss deck (Rosen) |
| `shield` | shields | 盾 | Swiss deck (Schilten) |
| `acorn` | acorns | どんぐり | Swiss and German decks (Eichel) |
| `bell` | bells | 鈴 | Swiss and German decks (Schellen) |
| `leaf` | leaves | 葉 | German deck (Laub) |
| `baton` | batons | こん棒 | Spanish deck (bastos) |
| `coin` | coins | 金貨 | Spanish deck (oros) |
| `cup` | cups | 聖杯 | Spanish deck (copas) |
| `sword` | swords | 剣 | Spanish deck (espadas) |
| `kresti` | kresti | クレスティ | Russian deck (clubs) |
| `bubny` | bubny | ブブヌィ | Russian deck (diamonds) |
| `chervi` | chervi | チェルヴィ | Russian deck (hearts) |
| `piki` | piki | ピキ | Russian deck (spades) |

The Spanish style name `cards.style.spanish` is `スペイン式`.

## Main glossary table

| English | Japanese | Notes |
|---|---|---|
| deal (A), one arrangement | ディール | One card arrangement from a seed (`このディールは勝てます。`, `勝てるディールのみ`, `厳選ディール`). |
| deal (B), to deal / a deal of a row | 配る / ディール | Verb: `配る` (to deal cards; Spider row: `1列配る`); counter noun: `ディール` (`残りディール: {count}`, `配れるカードがありません`). |
| winnable | 勝てる | Short answers: `勝てる` / `勝てない`; check: `勝てるか確認`; noun phrase: `勝てるディール`. |
| foundation | 組札 | Traditional Japanese solitaire term for the goal pile (`組札 {number}`, short `組{number}`). |
| stock (the pile) | 山札 | Draw pile (`山札`). Never use this noun alone for the turn action. |
| turn the stock (action) | 山札をめくる | Verb phrase, never the pile noun alone (`{key}: 山札をめくる`, guide/moves `山札をめくる`). |
| goal | 目標 | What the player must reach to win; heading in the guide and rules (`目標`). |
| target | 移動先 | A valid destination for a carried card or run (`{count}件の移動先`, `移動先マーク`). Distinct from `目標`. |
| hint | ヒント | Suggested move (`{key}: ヒント`, `ヒント: {what}`). Distinct from `ヘルプ`. |
| help | ヘルプ | The window of keys and rules (`ヘルプ`). "Win without help" stays with this word (`ヘルプなしで勝利`). |
| Settings (the screen) | 設定 | Settings screen and title (`設定`). |
| restart | リスタート | Restart the same deal (`リスタート`, header `リスタート: {count}`, stats `リスタートなし`, verb `リスタートする`). Kept distinct from redo `やり直す`. |
| solitaire (a game) | ソリティア | Standard Japanese loanword for the genre. |
| tableau / column | 列（場札） | Board column name: `列 {number}` (short `列{number}`); in rules prose `場札` or `列` (`空の列`). |
| waste | 捨て札 | Turned-over cards from the stock (board name `捨て札`). |
| free cell | 空きセル | Temporary single-card place in FreeCell (`空きセル {number}`, short `空{number}`). |
| reserve | 予備 | Reserve pile in Canfield and Three Blind Mice (`予備 {number}`, short `予{number}`). |
| fan (La Belle Lucie) | ファン | One of the 18 face-up fans of La Belle Lucie (`ファンを配り直す`). |
| peak (TriPeaks) | ピーク | One of the three peaks of TriPeaks (`3つのピーク`). |
| base rank (Canfield) | 基準ランク | The rank that all four foundations start from in Canfield. |
| merci (La Belle Lucie) | メルシー | Named rule allowing one buried card to be extracted once after the last redeal. |
| redeal | 配り直し / 配り直す | Gather, shuffle and deal the cards again (`配り直し: {count}`, `{key}: 配り直す`). Distinct from restart `リスタート`. |
| run | 並び | Ordered sequence of cards moving together (`同じスートの並び`). |
| run size | 並びの長さ | Number of cards moved together (`+/-: 並びの長さ`, `並びを長くする / 短くする`). |
| pile (generic) | 山 | Any pile on the board (`山`, `どの山にも置けません`). |
| best move (super hint) | 最善手 | Solver-found winning move using hidden cards; counts as a hint (`{key}: 最善手`). |
| win without a restart | リスタートなし | Statistics column (`リスタートなし`, short if tight: `再始なし`). |
| no undo | 戻しなし | Board header (`戻しなし`); status `このゲームでは元に戻せません。`. |
| undo / redo | 元に戻す / やり直す | Standard Japanese UI pair; distinct from restart `リスタート`. |
| win rate | 勝率 | Statistics column (`勝率`). |
| best time | 最速時間 | Statistics column (`最速時間`). |
| fewest moves | 最少手数 | Statistics column (`最少手数`). |
| unknown (solvable?) | 不明 | Short header answer `不明`; status `このディール: 未判定。`; stats legend `不明`. |
| not checked | 未確認 | Statistics legend (`未確認`). |
| difficulty levels | とても簡単 / 簡単 / 普通 / 難しい / とても難しい | Very easy to Very hard; `not rated` = `評価なし`; menu easy/medium/hard = `簡単 / 普通 / 難しい`. |
| Page Up / Page Down | PgUp / PgDn | Key names kept as ASCII; use placeholders `{page_up}` / `{page_down}`. |
| rejected move prefix | 無効な手：… | Prefix of `board.error.*`; keep messages concise for the status line. |
| hints and help | ヒントとヘルプ | Settings group (`ヒントとヘルプ`). |
| target marks | 移動先マーク | Visual marks on valid targets (`移動先マーク`). |
| quick options | クイックオプション | In-game options panel (`クイックオプション`). |
| face-up / face-down | 表向き / 裏向き | Card state (`表向きのカード`, `裏向きのカード`, short board `裏向きのカード`). |
| pick up / drop / put back | 持つ / 置く / 戻す | Card actions (`持つ`, `置く`, `戻す`). |
| move (noun) | 手（手数） | One card move (`1手`, header `手数: {moves}`, stats column `手数`). |
| draw | 引く | Draw from the stock (`山札から引く`); Draw 1 / Draw 3 = `1枚引き / 3枚引き`. |
| seed | シード | Random seed (`シード {seed}`, `シードを入力`, `シードをコピー`). |
| quick move | クイック移動 | Send a card to its best target at once (`{key}: クイック移動`). |
| suit | スート | One of the four card suits (`クラブ`, `ダイヤ`, `ハート`, `スペード`). |
| rank | ランク | Card rank (`ランクが1つ上または下`). |
| color (red or black) | 色 | `赤黒交互` / `色が交互` (never `スート` for red/black). |
| pass (through the stock) | 周 | One pass through the stock (`山札3周`, `{pass}/{total}周目`, `最終周（{pass}/{total}）`). |
| tab (UI) | タブ | Settings tabs: `人気` (Popular), `カード` (Cards), `表示` (Display), `サウンド` (Sound), `ゲームプレイ` (Gameplay), `ルール` (Rules), `システム` (System). |
| dock (help window) | 固定 | Dock the help window to a side (`固定: {side}`; sides `中央 / 右 / 左`). |
| pause | 一時停止 | `一時停止`, `一時停止中`. |
| achievements | 実績 | Screen title `実績`. |
| statistics | 統計 | Screen title `統計`. |
| streak | 連勝 | Win streak (`連勝`, `最多連勝`). |
| assisted | 補助あり | Statistics tag and column (`補助あり`). |
| low vision | ロービジョン | Accessibility mode (`ロービジョン`). |
| guide panel | ガイドパネル | Side panel (`ガイド`, `ガイドパネル`). |
| music player | 音楽プレイヤー | In-game music player window (`音楽プレイヤー`; Settings row `プレイヤー`). |
| fold / unfold | 折りたたむ / 展開 | Fold or unfold a game family in the game list. |
| favorites | お気に入り | Favorite games (`お気に入り`). |
| new game / resume / quit | 新しいゲーム / 再開 / 終了 | Main menu actions. |

## Game families and variants

### Families

| English | Japanese | Notes |
|---|---|---|
| Klondike family | クロンダイク系 | |
| Spider family | スパイダー系 | |
| FreeCell family | フリーセル系 | |
| Pyramid family | ピラミッド系 | |
| Yukon family | ユーコン系 | |
| Scorpion family | スコーピオン系 | |
| Golf family | ゴルフ系 | |
| TriPeaks family | トライピークス系 | |
| Canfield family | キャンフィールド系 | |
| La Belle Lucie family | ラ・ベル・ルーシー系 | |

### Variants (all 23)

| English | Japanese | Notes |
|---|---|---|
| Klondike, Draw 1 | クロンダイク、1枚引き | `klondike_one` |
| Klondike, Draw 3 | クロンダイク、3枚引き | `klondike_three` |
| Spider, 1 suit | スパイダー、1スート | `spider_one` |
| Spider, 2 suits | スパイダー、2スート | `spider_two` |
| Spider, 4 suits | スパイダー、4スート | `spider_four` |
| FreeCell | フリーセル | `free_cell` |
| Baker's Game | ベーカーズゲーム | `bakers_game` |
| Eight Off | エイトオフ | `eight_off` |
| Seahaven Towers | シーヘブン・タワーズ | `seahaven_towers` |
| Pyramid, Relaxed | ピラミッド、リラックス | `pyramid_relaxed` |
| Pyramid, Classic | ピラミッド、クラシック | `pyramid_classic` |
| Yukon | ユーコン | `yukon_classic` |
| Russian Solitaire | ロシアン・ソリティア | `yukon_russian` |
| Alaska | アラスカ | `yukon_alaska` |
| Moosehide | ムースハイド | `yukon_moosehide` |
| Australian Patience | Australian Patience | `yukon_australian` (English kept for 100-column table fit; katakana is 30 cells) |
| Scorpion | スコーピオン | `scorpion_classic` |
| Wasp | ワスプ | `scorpion_wasp` |
| Three Blind Mice | Three Blind Mice | `scorpion_three_blind_mice` (English kept for 100-column table fit; katakana is 26 cells) |
| Golf | ゴルフ | `golf` |
| TriPeaks | トライピークス | `tri_peaks` |
| Canfield | キャンフィールド | `canfield` |
| La Belle Lucie | ラ・ベル・ルーシー | `belle_lucie` |

## Short board pile codes

Localized to one kanji plus the number (compact, 3–4 cells):

| English | Japanese | Key |
|---|---|---|
| tableau | 列{number} | `board.name.tableau_short` |
| foundation | 組{number} | `board.name.foundation_short` |
| free cell | 空{number} | `board.name.free_cell_short` |
| reserve | 予{number} | `board.name.reserve_short` |
| pyramid cell | 行{row}.{position} | `board.name.pyramid_short` |

The full board names are `列 {number}`, `組札 {number}`, `空きセル {number}`, `予備 {number}`, and
`{row}行目 {position}番`.

## Sources

Sources for the Japanese game, pile, and card names:

- Japanese Wikipedia, "ソリティア" (genre name `ソリティア` and standard Japanese variant names):
  <https://ja.wikipedia.org/wiki/ソリティア>
- Japanese Wikipedia, "クロンダイク (トランプゲーム)" (`組札`, `場札`, `山札`, `捨て札`,
  `クロンダイク`): <https://ja.wikipedia.org/wiki/クロンダイク_(トランプゲーム)>
- Japanese Wikipedia, "フリーセル" (`フリーセル`, `空きセル`, `組札`, `場札`):
  <https://ja.wikipedia.org/wiki/フリーセル>
- Japanese Wikipedia, "スパイダーソリティア" (`スパイダー`, 1/2/4 スート):
  <https://ja.wikipedia.org/wiki/スパイダーソリティア>
- Japanese Wikipedia, "トランプ" (suits `クラブ`, `ダイヤ`, `ハート`, `スペード`; ranks `エース`,
  `ジャック`, `クイーン`, `キング`): <https://ja.wikipedia.org/wiki/トランプ>
- Microsoft Solitaire Collection Japanese localization (`1枚引き` / `3枚引き`, `ディール`,
  `山札`, `組札`, `ヒント`, `元に戻す`): Microsoft Store, Solitaire Collection ja-JP
- GNOME AisleRiot Japanese translation (`ヒント`, `ヘルプ`, `元に戻す`, `やり直す`, `山札`):
  <https://raw.githubusercontent.com/GNOME/aisleriot/master/po/ja.po>
- KDE KPatience Japanese translation (`クロンダイク`, `スパイダー`, `フリーセル`, `ユーコン`,
  `ゴルフ`): <https://raw.githubusercontent.com/KDE/kpat/master/po/ja/kpat.po>
