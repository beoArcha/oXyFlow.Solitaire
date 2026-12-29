# Indonesian Glossary (id-ID)

Indonesian texts in oXySol must use this glossary for consistency. Indonesian noun phrases put the modifier after the noun (`tumpukan fondasi`, `sel bebas`, `kartu tertutup`), and nouns do not change for number, so a counted text has only the `_other` form. The translation follows
`locales/en-US` at commit `be341e8fdeac5ff35dc14b845c5a32a15c30a4cf` (P9-29).

| English | Indonesian | Notes |
|---|---|---|
| deal (A), one arrangement | pembagian | Satu pembagian dengan satu seed; `Pembagian ini bisa dimenangkan` |
| deal (B), to deal | membagikan / pembagian | Membagikan kartu, juga satu baris baru di Laba-laba (`bagi satu baris`); `membagi` and `bagi` are forms of the same verb |
| winnable | bisa dimenangkan (short in answers: bisa menang) | Bisa dimenangkan? in prose and labels; the header answers keep the short `bisa menang` / `tak bisa menang` for the 30-column panel |
| solitaire (a game) | solitaire | The loanword Indonesian apps use for the game; `soliter` is the KBBI adjective spelling and is not the game name in Indonesian software (GNOME and KDE Indonesian keep Solitaire) |
| foundation | fondasi | Goal pile, ace to king by suit; in Spider and Scorpion it takes whole king-to-ace runs, in Pyramid the removed cards (`tumpukan fondasi` in prose; board name: `Fondasi {number}`, short: `F{number}`) |
| tableau / column | kolom | Playing columns on the board (board name: `Kolom {number}`, short: `K{number}`) |
| stock | stok | Draw pile (board name: `Stok`) |
| turn the stock | balik | Balik stok (`Balik stok`, `{key}: balik stok`) |
| waste | buangan | Turned-over cards from the stock (board name: `Buangan`) |
| free cell | sel bebas | Temporary place in FreeCell (board name: `Sel Bebas {number}`, short: `SB{number}`) |
| reserve | cadangan | Reserve places in Three Blind Mice (board name: `Cadangan {number}`, short: `C{number}`) |
| run | rangkaian | Ordered sequence of cards building down or up |
| run size | ukuran rangkaian | Number of cards moved together (`+/-: ukuran rangkaian`) |
| pile (generic) | tumpukan | Any pile on the board |
| goal | tujuan | Judul di panduan dan aturan |
| target | target | A place a carried card or run can go to (`1 target`, `{count} target` — the same form; `tujuan` is the goal, not the target) |
| restart (a game) | mulai ulang | Restart the same deal (header, short: `Ulang: {count}`, button: `Mulai ulang`, action: `{key}: mulai ulang`) |
| win without a restart | tanpa ulang | Statistics column: `Tanpa ulang` |
| no undo | tanpa undo | Board header and statistics tag, short: `Tanpa undo` / `tanpa undo` (status: `Tidak ada yang bisa diurungkan`) |
| undo / redo | urungkan / ulangi | Undo takes a move back; `ulangi` is for a move action, while restarting a game is `mulai ulang` |
| win rate | tingkat kemenangan | Statistics column, short: `% menang` |
| best time | waktu terbaik | Statistics column: `Tercepat` |
| fewest moves | min. langkah | Statistics column, short for the 100-column width |
| unknown (solvable?) | belum pasti | Solvability not decided: `Pembagian ini: belum pasti` |
| not checked | belum diperiksa | Solvability not checked (statistics legend) |
| Page Up / Page Down | PgUp/PgDn | Keys in footers, unchanged |
| rejected move | Langkah ilegal: … | Prefix of every `board.error.*`; keep the whole message short for the `Sekarang:` row |
| help | bantuan | The help screen and its actions |
| hint | petunjuk | Suggested move (`{key}: petunjuk`, `petunjuk / tba.`) |
| Settings (the screen) | Pengaturan | Screen of the settings |
| target marks | penanda target | Marks of valid target places |
| quick options | opsi cepat | Options panel during a game |
| face-up / face-down | terbuka / tertutup | Card state; a face-up card is `kartu terbuka`, face-down `kartu tertutup` |
| pick up / drop / put back | ambil / letakkan / kembalikan | Card actions |
| move (noun) | langkah | One card move |
| draw | ambil | Draw a card from the stock: `ambil kartu dari stok`; noun `pengambilan` |
| seed | seed | Loanword in Indonesian software, kept unchanged |
| quick move | langkah cepat | Send a card to its best target at once |
| suit | jenis | One of the four card suits (hati, wajik, keriting, sekop); face cards: jack, ratu, raja; ace: as |
| rank | tingkat | The value of a card: one rank higher or lower is `satu tingkat lebih tinggi atau lebih rendah` |
| color (red or black) | warna | `warna bergantian (merah, hitam)` is alternating colors, not suits |
| Spider | Laba-laba | Usual Indonesian name of the game (Solitaire Laba-laba) |
| Pyramid | Piramida | Natural Indonesian word |
| Scorpion | Kalajengking | Indonesian for scorpion |
| Wasp | Tawon | Indonesian for wasp |
| Three Blind Mice | Tiga Tikus Buta | Translated, as in other locales |
| Russian Solitaire | Solitaire Rusia | Modifier after the noun |
| Australian Patience | Australian Patience | Kept in English, as in rules.yukon.layout_6 |
| Klondike | Klondike | Unchanged |
| FreeCell | FreeCell | Unchanged proper name, as in other locales |
| Baker's Game | Baker's Game | Unchanged proper name, as in other locales |
| Eight Off | Eight Off | Unchanged proper name, as in other locales |
| Seahaven Towers | Seahaven Towers | Unchanged proper name, as in other locales |
| Yukon | Yukon | Unchanged |
| Alaska | Alaska | Same spelling in Indonesian |
| Moosehide | Moosehide | Unchanged |
| Golf | Golf | Unchanged |
| TriPeaks | TriPeaks | Unchanged |
| Draw 1 / Draw 3 | Ambil 1 / Ambil 3 | Draw mode in Klondike (variant label: `Klondike, Ambil 1`) |
| Relaxed / Classic | Santai / Klasik | Pyramid variants |
| tab (UI) | tab | Settings tab; the key is Tab — labels: `Populer`, `Kartu`, `Suara`, `Permainan`, `Tampilan`, `Aturan`, `Musim`, `Sistem` |
| dock (help window) | sematkan | Dock the help window to a side: `sematkan` |
| achievement | prestasi | Screen: `Prestasi` |
| statistics | statistik | — |
| streak | beruntun | A win streak is a win `beruntun` in prose; statistics column: `Deret` |
| assisted | dibantu | Statistics assist tag |
| low vision | penglihatan rendah | Accessibility mode |
| guide (panel) | panduan | Side panel with hints for the focused card and the keys |
| Canfield | Canfield | Unchanged proper name |
| La Belle Lucie | La Belle Lucie | Unchanged proper name |
| fan (La Belle Lucie pile) | kipas | La Belle Lucie fan; nouns do not change for number |
| merci | merci | Loanword kept unchanged: the buried-card extraction in La Belle Lucie |
| redeal | bagi ulang / pembagian ulang | `Bagi ulang kipas`; counter: `Pembagian ulang: {count}` |
| base rank | tingkat dasar | The rank a Canfield foundation starts from |
| best move | langkah terbaik | Solver move (`{key}: langkah terbaik`) |

Sources for the Indonesian game and pile names:

- PlaySolitaire Indonesian Klondike rules (foundation = tumpukan fondasi, stock = stok, waste = buangan, columns = kolom, free cells = sel bebas, suits = jenis with hati, wajik, keriting, sekop, run = rangkaian, move = langkah, hint = Petunjuk, undo = Urungkan, redeal/restart = Ulangi, deal = pembagian, draw = pengambilan, Spider = Solitaire Laba-laba): <https://playsolitaire.io/id>
- GNOME AisleRiot Indonesian translation (move/undo/redo = langkah / Batalkan Langkah / Jadi lagi, hint = petunjuk, help = bantuan, restart = Mulai Ulang, card names `as sekop`, `jack hati`, `ratu wajik`, `raja keriting`, face-down card = kartu tertutup): <https://raw.githubusercontent.com/GNOME/aisleriot/master/po/id.po>
- KDE KPatience Indonesian translation (winnable = bisa dimenangkan, statistics = statistik, Klondike and Golf and Yukon unchanged, draw = Bukaan in the older fuzzy strings): <https://raw.githubusercontent.com/KDE/kpat/master/po/id/kpat.po>
