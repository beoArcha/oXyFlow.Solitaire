# Simplified Chinese Glossary (zh-CN)

Simplified Chinese texts in oXySol must follow this glossary for consistency. The translation uses
mainland Simplified Chinese (简体中文) software and game wording. Simplified Chinese nouns do not
inflect for plural (the `OtherOnly` rule), so a counted key has only the `_other` form — there is
no `_one`, `_few` or `_many` (for example `{count} 个目标`, `{count} 张牌`). The translation follows
`locales/en-US` at commit `be341e8fdeac5ff35dc14b845c5a32a15c30a4cf` (`be341e8f`).

## Contents

1. [Tone and style](#tone-and-style)
2. [Punctuation and spacing](#punctuation-and-spacing)
3. [Card names, suits and colors](#card-names-suits-and-colors)
4. [Main glossary table](#main-glossary-table)
5. [Game families and variants](#game-families-and-variants)
6. [Short board pile codes](#short-board-pile-codes)
7. [Sources](#sources)

## Tone and style

- **Concise mainland software and game Chinese.** Use the register of a modern desktop or game UI
  in mainland China, with simplified characters only: `设置` (not `設定`), `撤销` (not `復原` or
  `撤消`), `默认` (not `預設`), `屏幕` (not `螢幕`).
- **Natural Chinese, not word-for-word English.** Translate the meaning of the sentence and keep
  the tone of the English value (short and direct on buttons, explanatory in descriptions). For
  example, `Stuck? Press {hint} for a hint.` becomes `卡住了？按 {hint} 获取提示。`, not a literal
  rendering of "Stuck?".
- **Short action labels.** Labels, buttons, headers and footers are verb-first or noun-only and fit
  the terminal width. **Each CJK character and each full-width punctuation mark takes 2 terminal
  cells; ASCII characters take 1 cell.** A 30-column panel fits about 15 Chinese characters, so
  keep header answers short (`可解`, `不可解`, `未知`) and shorten the rest of a sentence if a
  value does not fit; never shorten a glossary term.
- **Omit the subject in instructions.** Write `按 {key} 获取提示。` rather than adding `你` or `您`
  everywhere. When a pronoun is unavoidable, use `你`; do not mix `你` and `您` in the same screen.
  In confirmations, `要放弃本局并开始新游戏吗？` is preferred over a literal "Give up...?".
- **Classifiers for counted nouns.** Chinese nouns never change for plural; express the count with
  a classifier: `个` for targets (`1 个目标`), `张` for cards (`{count} 张牌`), `局` for deals and
  games, `步` for moves, `轮` for stock passes, `种` for suits, `座` for peaks, `列` for columns.
- **One term per concept.** Use the values of the tables below everywhere; do not swap synonyms
  (`提示` is never `帮助`, `基础牌堆` is never `目标`, `抽牌堆` is never used for the action of
  turning it).

## Punctuation and spacing

- **Prose and sentences use full-width Chinese punctuation:** `，。：；？！（）` and `“”`. No space
  before or after a full-width punctuation mark. Full sentences end with `。`; labels, buttons,
  headings, menu items and footers do not take a final period.
  Example: `本局可解。按 {key} 查看提示。`
- **Compact UI keeps ASCII punctuation where the source is a key hint or footer.** Key hints of the
  form `{key}: action` keep the ASCII colon and one space: `{key}: 提示`, `{up}/{down}: 选择`,
  `{page_up}/{page_down}: 滚动`. Headers and labels with a placeholder or a number keep the compact
  ASCII colon and space of the source: `步数: {moves}`, `本局: {answer}`, `剩余发牌: {count}`.
  This avoids double-width colons in tight cells and keeps the layout of the English screen.
- **Chinese punctuation in notices and explanations.** Dialog text, status lines, guide prose,
  settings descriptions and errors use full-width punctuation even when the English uses ASCII:
  `无法移动：这张牌背面朝上。`, `搜索可解牌局？`
- **Parentheses.** Use full-width `（）` in prose: `（搜索可能较慢）`. In a compact label built
  around a placeholder and a short tag, ASCII `()` may stay as in the source: `纸牌: {size} (自动)`,
  `{variant} (搜索可能较慢)`.
- **Quotation marks.** Mainland standard `“”` (double) and `‘’` (nested single). Never use `「」` or
  `『』`; do not put spaces inside quotation marks. Example: `打开“设置”，然后选择“屏幕”。`
- **Ellipsis.** In prose use the Chinese six-dot ellipsis `……`. In a compact menu item or button
  that opens a dialog, a single `…` may be used (`清除…`, `打开…`). Never write three ASCII dots
  `...` in Chinese text.
- **Middle dot.** Use `·` (U+00B7). In metadata separators keep one space on each side, as in the
  source: `{when} · {result} · 种子 {seed}`. In transliterated foreign names write it without
  spaces, following Chinese usage (`拉海尔·德·桑西`).
- **Spacing between Chinese and ASCII, digits and placeholders.** Put one ASCII space where a
  Chinese word meets a Latin word, a digit or a `{placeholder}` as a separate token:
  `共 52 张牌`, `从 A 到 K`, `有 {count} 个目标`, `按 {key} 键`, `第 {pass}/{total} 轮`.
  Do not put a space inside a compact card name (`黑桃A`), a short pile code (`列1`), or between a
  Chinese character and full-width punctuation. Key hints have exactly one space after the ASCII
  colon (`{key}: 提示`). Do not add double spaces except where the English uses several spaces to
  align footer columns.
- **Pairs and ranges.** Join paired UI concepts with ASCII `/` and no spaces: `撤销/重做`,
  `PgUp/PgDn`, `拿起/放下`. Use `或` in prose where it reads more naturally than a slash. Keep the
  en dash `–` for ranges such as `K–A` (`K–A 相邻`).
- **Variant labels.** Use the full-width comma `，` between the game name and its qualifier:
  `克朗代克，抽 1 张`, `蜘蛛纸牌，2 种花色`, `金字塔，休闲`.

## Card names, suits and colors

### Ranks

Ranks stay as ASCII symbols in card names and in the `board.rank.*` and `board.word.*` values:
`A`, `2`–`10`, `J`, `Q`, `K`. Do not translate `J`, `Q`, `K` in card names (no `杰克`, `皇后`,
`国王` there), and write ten as `10`, not `T`. In prose the set is called `点数`; the court cards
are `J、Q、K`, and the ace is `A`.

| English | zh-CN | Notes |
|---|---|---|
| A / ace | A | In prose: `A 牌` or simply `A` |
| 2–10 | 2–10 | Digits, no leading zero; ten is `10` |
| J / jack | J | Kept as a letter |
| Q / queen | Q | Kept as a letter |
| K / king | K | Kept as a letter |

### Standard suits

The four standard suits use the mainland Chinese names:

| English | zh-CN | Symbol | Notes |
|---|---|---|---|
| clubs | 梅花 | ♣ | Common regional variant `草花` is understood but the glossary uses `梅花` |
| diamonds | 方块 | ♦ | Common regional variants `方片`/`钻石` are avoided |
| hearts | 红桃 | ♥ | Common regional variant `红心` is understood but the glossary uses `红桃` |
| spades | 黑桃 | ♠ | — |

### Card display format

- The board card name `board.name.card = "{rank} of {suit}"` becomes `{suit}{rank}` with **no
  space**: `黑桃A`, `红桃K`, `方块10`, `梅花2`.
- The spoken suit words `board.word.clubs`, `diamonds`, `hearts`, `spades` are `梅花`, `方块`,
  `红桃`, `黑桃`; the spoken rank words `board.word.ace` … `king` are `A`, `2`–`10`, `J`, `Q`, `K`.
- In prose the same order and the same lack of space are used: `黑桃A`, `红桃K`; do not write
  `A 的 黑桃` or put a space between suit and rank.

### Color and suit

`花色` (suit) and `颜色` (color: red or black) are different concepts. Red suits are `方块` and
`红桃` (`红色`); black suits are `梅花` and `黑桃` (`黑色`). "Alternating colors" is `红黑交替`
— never `交替花色`, which would mean alternating suits. "Same suit" is `同一花色` (or `同花色`);
"by suit" is `按花色`. The four-color deck option is described as `黑桃黑色、红桃红色、方块蓝色、
梅花绿色`.

### Traditional deck suits (from `cards.toml`)

The regional deck styles use other suit names. The `cards.suit.*` values are:

| Key | English | zh-CN | Deck style and notes |
|---|---|---|---|
| `rose` | roses | 玫瑰 | Swiss deck (Rosen) |
| `shield` | shields | 盾牌 | Swiss deck (Schilten) |
| `acorn` | acorns | 橡果 | Swiss and German decks; Chinese Wikipedia uses `栎果`, the everyday word is `橡果` |
| `bell` | bells | 铃铛 | Swiss and German decks (Schellen) |
| `leaf` | leaves | 绿叶 | German deck (Laub/Grün) |
| `baton` | batons | 棍棒 | Spanish deck (bastos) |
| `coin` | coins | 金币 | Spanish deck (oros) |
| `cup` | cups | 酒杯 | Spanish deck (copas) |
| `sword` | swords | 宝剑 | Spanish deck (espadas) |
| `kresti` | kresti | 十字 | Russian deck; the suit is clubs (`梅花`) |
| `bubny` | bubny | 铃鼓 | Russian deck; the suit is diamonds (`方块`) |
| `chervi` | chervi | 红心 | Russian deck; the suit is hearts (`红桃`) |
| `piki` | piki | 黑桃 | Russian deck; the suit is spades (`黑桃`) |

In prose, the Russian suits may be glossed with the equivalent standard suit on first mention:
`十字（梅花）、铃鼓（方块）、红心（红桃）、黑桃`. The deck style names follow the country names:
`国际` (International), `法国` (French), `德国` (German), `瑞士` (Swiss), `匈牙利` (Hungarian),
`意大利` (Italian), `俄罗斯` (Russian), `西班牙` (Spanish, `cards.style.spanish`), `葡萄牙`
(Portuguese).

## Main glossary table

| English | zh-CN | Notes |
|---|---|---|
| deal (A), one arrangement | 牌局 | One arrangement of the cards that a seed produces; the game played or variant is `游戏`. Examples: `本局可解。` (This deal is winnable.), `仅限可解牌局` (Winnable deals only), `本局: {answer}` (header), `三个精选牌局` (three curated deals). Plural unchanged. |
| deal (B), to deal / a deal of a row | 发牌 / 发一行 | Deal cards (`发牌`), and in Spider the deal of a new row (`发一行`). Examples: `发一行` (Deal a row), `剩余发牌: {count}` (Deals left), `发牌次数已用尽` (No deals left). Distinct from deal (A) `牌局`. |
| winnable | 可解的（短答：可解 / 不可解） | Adjective `可解的`; short answers `可解` / `不可解` in the header; question `可解？`; noun `可解性`. Status sentences: `本局可解。`, `本局不可解。`, `本局：尚未判定。`; `winnable deals only` = `仅限可解牌局`. |
| win (noun/verb) | 获胜 | The win sound, music and celebration: `获胜音效`, `获胜音乐`, `获胜庆祝`. |
| foundation | 基础牌堆 | Goal pile, built ace to king by suit. In Spider and Scorpion it takes a complete king-to-ace run; in Pyramid the removed cards go there. Board name `基础牌堆 {number}`, short `基{number}`; plural unchanged. |
| stock (the pile) | 抽牌堆 | The face-down draw pile (board name `抽牌堆`). Never use this noun alone for the action; see turn the stock. |
| turn the stock (action) | 翻抽牌堆 | Verb phrase, never the pile noun alone: `{key}: 翻抽牌堆`, moves label `翻抽牌堆`, guide legend `翻抽牌堆`. The hint "draw from the stock" is `提示：从抽牌堆抽牌`. |
| goal | 游戏目标 | What the player must reach to win; the heading of the guide and of the rules (`游戏目标`). |
| target | 目标 | A place a carried card or run can go to: `1 个目标`, `{count} 个目标` (only `_other`), `选择目标`, `目标标记`. Never used for the goal. |
| hint | 提示 | A suggested move: `{key}: 提示`, `提示：{what}`, `没有可用的提示。`. Best move is `最佳走法`; help is `帮助`. |
| help | 帮助 | The window of keys and rules (`帮助`). The achievement "Win without help" stays with this word: `不使用帮助获胜`; its condition names `提示` and `撤销`. |
| Settings (the screen) | 设置 | The settings screen and its title: `设置`. |
| restart | 重新开始（短：重开） | Replay the same deal from the beginning: button/action `重新开始`, header `重开: {count}`, status `游戏已重新开始。`. Distinct from redeal `重新发牌`. |
| solitaire (a game) | 单人纸牌 | The genre: `单人纸牌游戏`. Avoid `纸牌` alone for the genre, because it also means playing cards and is Microsoft's name for Klondike. |
| tableau / column | 牌列 | The playing columns on the board: board name `牌列 {number}`, short `列{number}`; in prose `列` (`空列`, `七列牌`, `整列`, `部分列`). |
| waste | 废牌堆 | The turned-over cards from the stock (board name `废牌堆`). |
| free cell | 空闲单元 | Temporary single-card place in FreeCell, Baker's Game, Eight Off and Seahaven Towers: board name `空闲单元 {number}`, short `空{number}`. |
| reserve | 储备区 | Reserve places in Three Blind Mice and the 13-card reserve in Canfield: board name `储备区 {number}`, short `储{number}`. |
| fan (La Belle Lucie) | 扇形牌堆 | One of the 18 fans of La Belle Lucie (17 of three cards and 1 of one card); short form `牌扇` if width is tight; `redeal the fans` = `重新发牌`. |
| peak (TriPeaks) | 山峰 | One of the three overlapping peaks: `三座山峰`; short form `峰` in compounds if needed. |
| base rank (Canfield) | 起始点数 | The rank set by the first foundation card, from which all four foundations build by suit. Not `基础点数`, which would read as "foundation rank". |
| merci (La Belle Lucie) | Merci（仁慈规则） | Named rule allowing one buried card to be extracted once after the last redeal. Keep `Merci` on the board badge and compact option labels (`Merci`, `开启 Merci`); explain it as `仁慈规则` in prose. |
| redeal | 重新发牌 | Gather, shuffle and deal the cards again: `重新发牌`, `剩余重新发牌: {count}`. Distinct from restart `重新开始`. |
| run | 序列 | An ordered sequence of cards building down or up: `同花序列`, `完整序列`. |
| run size | 序列长度 | Number of cards moved together: `+/-: 调整序列长度`. |
| pile (generic) | 牌堆 | Any pile on the board; with modifiers `基础牌堆`, `抽牌堆`, `废牌堆`. |
| best move (super hint) | 最佳走法 | A solver move found with hidden cards; counts as a hint: `最佳走法`, `{key}: 最佳走法`, `未找到，改为显示普通提示。` |
| win without a restart | 无重开 | Statistics column `无重开` (from short `重开`). |
| no undo | 无撤销 | Board header and statistics tag `无撤销`; status `本局已关闭撤销。`, `没有可撤销的步骤。`. |
| undo / redo | 撤销 / 重做 | Standard mainland software pair: `撤销`, `重做`; `Undo is off.` = `撤销已关闭。` |
| win rate | 胜率 | Statistics column `胜率`. |
| best time | 最佳时间 | Statistics column `最佳时间`. |
| fewest moves | 最少步数 | Statistics column `最少步数`. |
| unknown (solvable?) | 未知 | Short answer in the header `未知`; full status `尚未判定`; statistics legend `未知`. |
| not checked | 未检查 | Statistics legend `未检查`. |
| difficulty levels | 非常简单 / 简单 / 中等 / 困难 / 非常困难 | From Very easy to Very hard; `not rated` = `未评级`; menu levels easy/medium/hard = `简单 / 中等 / 困难`. |
| Page Up / Page Down | PgUp / PgDn | Key names unchanged; use the placeholders `{page_up}` / `{page_down}` in values. |
| rejected move prefix | 无法移动：… | Prefix of every `board.error.*` value, with a full-width colon: `无法移动：牌堆里没有牌了。` Keep the whole message short for the `当前: …` row. |
| hints and help | 提示与帮助 | Group in Settings (`提示与帮助`). |
| target marks | 目标标记 | Marks of valid target places (`目标标记`). |
| quick options | 快捷选项 | Options panel during a game (`快捷选项`). |
| face-up / face-down | 正面朝上 / 背面朝上 | Card state. In prose `正面朝上的牌` / `背面朝上的牌`; short board label for a face-down card `暗牌` (short for face-up card `明牌`); verb `翻开`. |
| pick up / drop / put back | 拿起 / 放下 / 放回 | Card actions. Pair selection uses `选中 / 移除`. |
| move (noun) | 移动（一步：步） | One card move: `一次移动`; counting uses `步`: `Moves: {moves}` = `步数: {moves}`, statistics column `步数`. |
| draw | 抽牌 | Draw from the stock (`从抽牌堆抽牌`); `Draw 1 / Draw 3` = `抽 1 张 / 抽 3 张`; noun `抽牌`. |
| seed | 种子 | Random seed: `种子 {seed}`, `输入种子`, `复制种子`. |
| quick move | 快速移动 | Send a card to its best target at once: `快速移动`, `{key}: 快速移动`, `快速移动已关闭。` |
| suit | 花色 | One of the four standard suits: `梅花、方块、红桃、黑桃`. |
| rank | 点数 | The value of a card: `点数大 1 或小 1` (one rank higher or lower); ranks are displayed `A, 2–10, J, Q, K`. |
| color (red or black) | 颜色 | `红黑交替` is alternating colors, never `交替花色`; `红色`/`黑色`. |
| pass (through the stock) | 轮 | One pass through the whole stock: `3 stock passes` = `抽牌堆翻 3 轮`; `Pass {pass} of {total}` = `第 {pass}/{total} 轮`; `Last pass ({pass} of {total})` = `最后一轮（{pass}/{total}）`; `No passes left` = `翻牌轮数已用尽`. |
| tab (UI) | 标签页 | Settings tabs: `热门` (Popular), `纸牌` (Cards), `显示` (Display), `声音` (Sound), `玩法` (Gameplay), `规则` (Rules), `系统` (System). The key name Tab stays `Tab`. |
| dock (help window) | 停靠 | Dock the help window to a side: `停靠`, `停靠：{side}`; sides `居中 / 右侧 / 左侧`. |
| pause | 暂停 | `暂停`, `已暂停`. |
| achievements | 成就 | Screen title `成就`. |
| statistics | 统计 | Screen title `统计`. |
| streak | 连胜 | Win streak: `连胜`, `最佳连胜`. |
| assisted | 有辅助 | Statistics tag and column `有辅助`; in prose `本局使用了辅助。` |
| low vision | 低视力 | Accessibility mode `低视力`. |
| guide panel | 指南面板 | Side panel with hints for the focused card and the keys (`指南`). |
| music player | 音乐播放器 | In-game music player (`音乐播放器`). |
| short board pile codes | 列{number} / 基{number} / 空{number} / 储{number} / 行{row}.{position} | Localized short codes for board announcements; no space between the Chinese character and the number. See the table below. |
| fold / unfold | 折叠 / 展开 | Fold or unfold a family group in game selection. |
| favorites | 收藏 | Favorite games and the filter label (`收藏`). |
| new game / resume / quit | 新游戏 / 继续 / 退出 | Main menu actions (`新游戏`, `继续`, `退出`). |
| sound / music | 声音 / 音乐 | Settings and quick options (`声音`, `音乐`). |

## Game families and variants

### Families

| English | zh-CN | Notes |
|---|---|---|
| Klondike family | 克朗代克家族 | Family of Klondike variants |
| Spider family | 蜘蛛纸牌家族 | Family of Spider variants |
| FreeCell family | 空当接龙家族 | Family of FreeCell variants |
| Pyramid family | 金字塔家族 | Family of Pyramid variants |
| Yukon family | 育空家族 | Family of Yukon variants |
| Scorpion family | 蝎子家族 | Family of Scorpion variants |
| Golf family | 高尔夫家族 | Golf has one variant |
| TriPeaks family | 三峰家族 | TriPeaks has one variant |
| Canfield family | 坎菲尔德家族 | Canfield has one variant |
| La Belle Lucie family | 美丽露西家族 | La Belle Lucie has one variant |

### Variants (all 23)

| English | zh-CN | Notes |
|---|---|---|
| Klondike, Draw 1 | 克朗代克，抽 1 张 | `klondike_one`. Microsoft's Windows Solitaire calls Klondike `纸牌`; `克朗代克` (GNOME AisleRiot zh_CN) is used here because `纸牌` alone is ambiguous with playing cards and with the genre. |
| Klondike, Draw 3 | 克朗代克，抽 3 张 | `klondike_three` |
| Spider, 1 suit | 蜘蛛纸牌，1 种花色 | `spider_one`; `蜘蛛纸牌` is the standard mainland name (Windows, GNOME, KDE, Chinese Wikipedia). |
| Spider, 2 suits | 蜘蛛纸牌，2 种花色 | `spider_two` |
| Spider, 4 suits | 蜘蛛纸牌，4 种花色 | `spider_four` |
| FreeCell | 空当接龙 | `free_cell`; standard mainland name (Windows, GNOME, KDE, Chinese Wikipedia). |
| Baker's Game | 贝克游戏 | `bakers_game`; GNOME AisleRiot zh_CN uses `贝克游戏`; the game is named after C. L. Baker. |
| Eight Off | Eight Off | `eight_off`; English proper name kept, as no established Chinese name exists (GNOME's literal `关闭八` is not used). |
| Seahaven Towers | Seahaven Towers | `seahaven_towers`; English proper name kept. |
| Pyramid, Relaxed | 金字塔，休闲 | `pyramid_relaxed`; Microsoft calls the game `金字塔纸牌`, the short name `金字塔` is used in the variant labels. |
| Pyramid, Classic | 金字塔，经典 | `pyramid_classic` |
| Yukon | 育空 | `yukon_classic`; transliteration used by GNOME and KDE (`育空`). |
| Russian Solitaire | 俄罗斯单人纸牌 | `yukon_russian`; avoids confusion with the Russian deck style (`俄罗斯`). |
| Alaska | 阿拉斯加 | `yukon_alaska`; Chinese name of the place. |
| Moosehide | Moosehide | `yukon_moosehide`; English proper name kept. |
| Australian Patience | 澳大利亚单人纸牌 | `yukon_australian`; `Patience` is the British name of solitaire and is rendered `单人纸牌`. GNOME's literal `澳大利亚耐心` is not used. |
| Scorpion | 蝎子纸牌 | `scorpion_classic`; `蝎子` is the animal name used in the game name. |
| Wasp | 黄蜂纸牌 | `scorpion_wasp`; `黄蜂` is the usual Chinese word for wasp. |
| Three Blind Mice | 三只瞎老鼠 | `scorpion_three_blind_mice`; the nursery-rhyme name known in Chinese as `三只瞎老鼠`. |
| Golf | 高尔夫 | `golf`; GNOME and KDE zh_CN both use `高尔夫`. |
| TriPeaks | 三峰纸牌 | `tri_peaks`; named after the three peaks (`三座山峰`); `三峰` also appears as the short app-menu label in Chinese. |
| Canfield | 坎菲尔德 | `canfield`; standard mainland transliteration; GNOME's older `甘菲德` is not used. |
| La Belle Lucie | 美丽露西 | `belle_lucie`; common Chinese rendering of the French name. |

### Variant qualifiers

| English | zh-CN | Notes |
|---|---|---|
| Draw 1 / Draw 3 | 抽 1 张 / 抽 3 张 | Stock draw mode in Klondike and Canfield; matches `draw` = `抽牌`. |
| 1 suit / 2 suits / 4 suits | 1 种花色 / 2 种花色 / 4 种花色 | Spider suit count. |
| Relaxed / Classic | 休闲 / 经典 | Pyramid variants. |

## Short board pile codes

The short codes are shown in the board's action/status line, where cells are tight. They are
localized to one Chinese character plus the number, with no space between them:

| English | zh-CN | Key |
|---|---|---|
| tableau | 列{number} | `board.name.tableau_short` |
| foundation | 基{number} | `board.name.foundation_short` |
| free cell | 空{number} | `board.name.free_cell_short` |
| reserve | 储{number} | `board.name.reserve_short` |
| pyramid cell | 行{row}.{position} | `board.name.pyramid_short` |

The full board names are `牌列 {number}`, `基础牌堆 {number}`, `空闲单元 {number}`, `储备区 {number}` and `第 {row} 行第 {position} 张`.

## Sources

Sources for the Simplified Chinese game, pile and card terms:

- Chinese Wikipedia, "扑克牌" (the four suits 黑桃, 红心/红桃, 梅花/草花, 方块/方片; German suits
  红心, 铃铛, 栎果, 绿叶; ranks A, 2–10, J, Q, K): <https://zh.wikipedia.org/wiki/扑克牌>
- Chinese Wikipedia, "微软纸牌合集" (Microsoft's Chinese names 纸牌 for Klondike, 微软空当接龙,
  蜘蛛纸牌, 金字塔纸牌; settings = 设置): <https://zh.wikipedia.org/wiki/微软纸牌合集>
- Chinese Wikipedia, "微软空当接龙" (deal = 牌局, 无解牌局, 提示, 撤回, 重新开始, foundations =
  本位栏框, free cells = 自由存储区, columns = 栏): <https://zh.wikipedia.org/wiki/微软空当接龙>
- Chinese Wikipedia, "纸牌 (电子游戏)" (Windows Klondike = 纸牌; one or three cards turned at a
  time = 一次翻一张牌或三张牌; 牌局): <https://zh.wikipedia.org/wiki/纸牌_(电子游戏)>
- Chinese Wikipedia, "连环新接龙" (Spider = 蜘蛛纸牌 / 连环新接龙; ten columns; 发一列新牌):
  <https://zh.wikipedia.org/wiki/蜘蛛纸牌>
- GNOME AisleRiot Simplified Chinese translation (Klondike = 克朗代克, FreeCell = 空当接龙,
  Spider = 蜘蛛纸牌, Yukon = 育空, Golf = 高尔夫, Baker's Game = 贝克游戏, Canfield = 甘菲德,
  Australian Patience = 澳大利亚耐心, solitaire = 单人纸牌, hint = 提示, restart = 重新开始,
  undo/redo = 撤消移动/重做移动, waste = 废牌堆, foundation = 收牌区, reserve = 保留区, tableau =
  排列区, suits = 梅花/方片/红桃/黑桃, ranks = A/2–10/J/Q/K):
  <https://raw.githubusercontent.com/GNOME/aisleriot/master/po/zh_CN.po>
- KDE KPatience Simplified Chinese translation (Klondike = 纸牌接龙, Spider = 蜘蛛, Spider (1 suit)
  = 蜘蛛(1 种花色), FreeCell = 空当接龙, Golf = 高尔夫, Yukon = 育空, deal = 牌局, redeal/restart
  = 重新发牌, statistics = 统计, deal a row = 发一列牌):
  <https://raw.githubusercontent.com/KDE/kpat/master/po/zh_CN/kpat.po>
