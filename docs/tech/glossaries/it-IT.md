# Italian Glossary (it-IT)

Italian texts in oXySol must use this glossary for consistency.

| English | Italian | Notes |
|---|---|---|
| deal (A), one arrangement | partita | Una partita con un seed; `Vincibile` significa che si può vincere |
| deal (B), to deal | distribuire / distribuzione | Distribuire carte, anche una nuova fila allo Spider |
| winnable | vincibile | Dimostrata vincibile; statistiche: `Vincibile` |
| solitaire (a game) | solitario | Nome italiano del genere; `Il solitario da ufficio definitivo per il terminale` |
| foundation | fondazione | Pila da asso a re (Plurale: fondazioni); locale still uses `base`/`basi` in `rules.toml`: `rules.canfield.goal`, `rules.canfield.layout_1`, `rules.canfield.layout_3`, `rules.canfield.moves_3`, `rules.canfield.tips_2`, `rules.belle_lucie.goal`, `rules.belle_lucie.layout_2`, `rules.belle_lucie.moves_2`; in `menu.toml`: `menu.game_hint.canfield` |
| tableau / column | colonna | Pila di gioco / colonna (Plurale: colonne) |
| stock | mazzo | Mazzo / riserva di pesca |
| turn the stock | girare | Girare il mazzo (`gira mazzo`) |
| waste | scarti | Carte scoperte pescate dal mazzo |
| free cell | cella libera | Spazio temporaneo in FreeCell (Plurale: celle libere) |
| reserve | riserva | Posti di riserva in Tre topolini ciechi (Nome: `Riserva {number}`, breve: `R{number}`; `posti di riserva` in `rules.toml`: `rules.scorpion.layout_4`) |
| run | sequenza | Sequenza ordinata di carte; locale still uses `serie` in `rules.toml`: `rules.golf.moves_3`, `rules.golf.tips_1`, `rules.golf.tips_2`, `rules.tripeaks.moves_3`, `rules.tripeaks.tips_2` |
| run size | sequenza | Lunghezza sequenza / carte spostate |
| pile (generic) | pila | Qualsiasi pila sul tavolo (`Questa pila`, `pila inesistente`) |
| goal | scopo | Titolo della guida e delle regole |
| target | meta | Posto dove può andare una carta presa |
| restart (a game) | riavvio / riavvia | Riavviare la partita (Intestazione: `Riavvii: {count}`, Pulsante: `Riavvia`); locale still uses `Ricominciare` in `board.toml`: `board.confirm.restart`, `board.confirm.restart_no_undo` |
| win without a restart | senza riavvii | Colonna statistiche: `No riavvii` |
| no undo | senza annulla | Statistiche: `senza annulla` (`stats.toml`: `stats.mode.no_undo`); intestazione: `No annulla`; stato: `Nulla da annullare`; locale still uses `No annulla` in `board.toml`: `board.header.no_undo` |
| undo / redo | annulla / ripeti | Annulla o ripeti mosse |
| win rate | % vinte | Colonna statistiche: `% vinte` |
| best time | tempo record | Colonna statistiche: `Tempo record`; locale still uses `Miglior tempo` in `help.toml`: `help.overlay.best_time` |
| fewest moves | meno mosse | Colonna statistiche: `Meno mosse`; `Meno mosse per {game}!` in `help.toml`: `help.overlay.best_moves` |
| unknown (solvable?) | ignoto | Solvibilità non decisa: intestazione `{sign} ignoto`, legenda `ignoto`; locale still uses `indecisa` in `board.toml`: `board.status.winnable_deal_unknown`, `board.status.winnable_here_unknown` |
| not checked | non verificato | Legenda statistiche: `non verificato` |
| Page Up / Page Down | Pag Su / Pag Giù | Tasti: `Pag Su`, `Pag Giù` (azioni: `Pagina su`, `Pagina giù`); nei piè di pagina `{up}/{down}/{page_up}/{page_down}: scorri` |
| Enter / Esc | Enter / Esc | Nomi dei tasti non tradotti, come nella tabella dei tasti e nelle Impostazioni |
| rejected move | Mossa non valida: … | Prefisso di ogni `board.error.*`; tenere il messaggio breve per la riga `Ora:` |
| hints and help | suggerimenti e aiuto | Gruppo nelle impostazioni |
| hint | suggerimento | Raccomandazione di mossa; aiuto resta per la finestra di aiuto |
| help | aiuto | Finestra di tasti e regole; il suggerimento è una raccomandazione di mossa |
| Settings (the screen) | Impostazioni | Schermata delle impostazioni |
| target marks | indicatori meta | Indicatori delle mete valide |
| quick options | opzioni rapide | Pannello delle opzioni in gioco |
| face-up / face-down | scoperta / coperta | Stato delle carte; girare / scoprire |
| pick up / drop / put back | prendi / posa / rimetti | Azioni sulle carte |
| move (noun) | mossa | Una mossa di carta (Plurale: mosse); intestazione `Mosse: {moves}` |
| draw | pescare | Pescare una carta dal mazzo: `Pesca una carta dal mazzo.`, `Pesca 1`, `Pesca 3` |
| seed | seed | Valore per la distribuzione casuale (seed) |
| quick move | mossa rapida | Spostamento diretto sulla meta migliore |
| suit | seme | Uno dei quattro semi (fiori, quadri, cuori, picche); `Spider, 1 seme` |
| rank | grado | Valore di una carta: `di un grado più basso`, `grado base`; locale still uses `valore` in `rules.toml`: `rules.spider.moves_1`, `rules.pyramid.layout_3`, `rules.yukon.layout_4`, `rules.yukon.layout_5` |
| color (red or black) | colore | Rosso o nero: `a colori alternati`, `un 6 rosso su un 7 nero`; distinto da `seme` |
| Spider | Spider | Invariato |
| Pyramid | Piramide | Con la -e finale in italiano |
| Scorpion | Scorpione | Nome italiano dell'animale e del gioco |
| Wasp | Vespa | Nome italiano dell'animale e del gioco |
| Three Blind Mice | Tre topolini ciechi | Tradotto, come nelle altre lingue |
| Russian Solitaire | Solitario russo | Nome italiano della variante |
| Australian | Australiano | Aggettivo da solo, come nelle altre lingue |
| Klondike | Klondike | Invariato |
| FreeCell | FreeCell | Invariato |
| Baker's Game | Baker's Game | Nome proprio invariato |
| Eight Off | Eight Off | Nome proprio invariato |
| Seahaven Towers | Seahaven Towers | Nome proprio invariato |
| Yukon | Yukon | Invariato |
| Alaska | Alaska | Stessa grafia in italiano |
| Moosehide | Moosehide | Invariato |
| Golf | Golf | Invariato |
| TriPeaks | TriPeaks | Invariato |
| Draw 1 / Draw 3 | 1 carta / 3 carte | Modalità di pesca in Klondike |
| Relaxed / Classic | rilassata / classica | Varianti di Piramide |
| tab (UI) | scheda | Scheda dell'interfaccia (Tasto: Tab) |
| dock (help window) | ancora | Ancorare la finestra laterale |
| achievement | obiettivo | Schermata: `Obiettivi`; avviso: `Obiettivo: {name}` |
| statistics | statistiche | Schermata: `Statistiche` |
| streak | serie | Colonna statistiche: `Serie`; locale still uses `vittorie di fila` in `achievements.toml`: `achievements.item.win_streak_3.name`, `achievements.item.win_streak_5.name`, `achievements.item.win_streak_10.name` |
| assisted | assistita | Colonna statistiche: `Assist.`; tag: `assistita` |
| low vision | ipovisione | Modalità di accessibilità: `Ipovisione`; richiesta `Modalità ipovisione?` |
| guide (panel) | guida | Pannello laterale con suggerimenti per la carta attiva e i tasti (titolo: `Guida`, impostazione: `Pannello guida`) |
