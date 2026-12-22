# German Glossary (de-DE)

German texts in oXySol must use this glossary for consistency.

| English | German | Notes |
|---|---|---|
| deal (A), one arrangement | Spiel | Ein Spiel mit einem Seed; `Lösbar` heißt: ein solches Spiel lässt sich gewinnen; locale still uses `Partie` in `rules.toml`: `rules.canfield.goal`, `rules.canfield.layout_3` |
| deal (B), to deal | austeilen / Austeilen | Karten ausgeben, auch eine neue Reihe in Spider |
| winnable | lösbar | Nachweislich lösbar; Statistik: `Lösbar` |
| solitaire (a game) | Solitaire | Übliche deutsche Bezeichnung; locale still uses `Patience` in `rules.toml`: `rules.yukon.layout_6` |
| foundation | Fundament | Zielfeld / Ablagestapel von Ass bis König (Plural: Fundamente); locale still uses `Ablage` in `rules.toml`: `rules.canfield.goal`, `rules.belle_lucie.goal` |
| tableau / column | Spalte | Spielstapel / Spalte (Plural: Spalten) |
| stock | Talon | Nachziehstapel |
| turn the stock | ziehen | Karte vom Talon ziehen (`Vom Talon ziehen`, `{key}: ziehen`) |
| waste | Ablagestapel | Vom Talon gezogene/aufgedeckte Karten |
| free cell | Freie Zelle | Reservierte Ablagezelle in FreeCell |
| reserve | Reserve | Reserveplätze in Drei blinde Mäuse (Brettname: `Reserve {number}`, kurz: `R{number}`) |
| run | Folge | Zusammenhängende Kartenfolge; locale still uses `Reihe` in `rules.toml`: `rules.canfield.moves_2_partial` |
| run size | Folgenlänge | Anzahl der zusammen bewegten Karten |
| pile (generic) | Stapel | Jeder Stapel auf dem Spielbrett (`Kein solcher Stapel.`) |
| goal | Spielziel | Überschrift in Leitfaden und Regeln |
| target | Ziel | Ort, auf den eine getragene Karte gelegt werden kann |
| restart (a game) | Neustart / neu starten | Neustart (Header: `Neustarts: N`, Spaltenkopf: `Neust.`, Button: `Neu starten`) |
| win without a restart | ohne Neustart | Statistik-Spalte: `Ohne Neustart` |
| no undo | ohne Rückg. | Kopfzeile des Spiels: `Ohne Rückg.` (Statistik: `ohne Rückgängig`) |
| undo / redo | rückgängig / wiederholen | Züge zurücknehmen / wiederherstellen |
| win rate | Gewinnquote | Statistik-Spalte: `Gewinnquote` |
| best time | Bestzeit | Statistik-Spalte: `Bestzeit` |
| fewest moves | Min. Züge | Statistik-Spalte, Kurzform wegen der Breite (100 Spalten) |
| unknown (solvable?) | unklar | Lösbarkeit nicht geprüft oder nicht entscheidbar: `Lösbar: unklar`; Legende `? unklar`; locale still uses `unentschieden` in `board.toml`: `board.status.winnable_deal_unknown`; `unbekannt` in `board.toml`: `board.header.answer_unknown` |
| not checked | ungeprüft | Lösbarkeit nicht geprüft: `· ungeprüft`; locale still uses `offen` in `help.toml`: `help.action.check_all_winnable` |
| Page Up / Page Down | Bild | Kurzform in Fußzeilen: `Hoch/Runter/Bild↑/Bild↓: Scrollen` |
| rejected move | Ungültiger Zug: … | Präfix aller `board.error.*`; ganze Meldung höchstens 40 Zeichen (Zeile „Jetzt“) |
| hints and help | Hinweise und Hilfe | Gruppe in Einstellungen |
| hint | Hinweis | Zug-Empfehlung; locale still uses `Tipp` in `board.toml`: `board.guide.hint_best` |
| help | Hilfe | Fenster mit Tasten und Regeln; ein Hinweis ist eine Zug-Empfehlung |
| Settings (the screen) | Einstellungen | Bildschirm der Einstellungen |
| target marks | Zielmarkierungen | Markierungen möglicher Ablageorte |
| quick options | Schnelloptionen | Optionen-Panel im Spiel |
| face-up / face-down | offen / verdeckt | Kartenstatus; aufdecken = umdrehen |
| pick up / drop / put back | aufnehmen / ablegen / zurücklegen | Kartenaktionen |
| move (noun) | Zug | Ein Kartenzug (Mehrzahl: Züge; `Züge: {moves}`) |
| draw | ziehen | Karte vom Talon ziehen: `Ziehe eine Karte vom Talon.` |
| seed | Seed | Zufallswert für ein Spiel |
| quick move | schneller Zug | Direkt auf bestes Ziel legen |
| suit | Farbe | Eine der vier Kartenfarben (Kreuz, Karo, Herz, Pik); Bildkarten: Bube, Dame, König; Ass |
| rank | Rang | Der Wert einer Karte: `einen Rang höher oder niedriger` |
| color (red or black) | Farbe | Rot oder Schwarz (`in wechselnden Farben`, `rote 6 auf schwarze 7`); dasselbe Wort wie für `suit` |
| Spider | Spider | Unverändert |
| Pyramid | Pyramide | Eingedeutscht mit -e |
| Scorpion | Skorpion | Deutsche Schreibweise |
| Wasp | Wespe | Deutsch für Wasp |
| Three Blind Mice | Drei blinde Mäuse | Übersetzt wie in anderen Sprachen |
| Russian Solitaire | Russisches Solitaire | Name der Variante |
| Australian | Australisch | Adjektiv allein, wie in anderen Sprachen |
| Klondike | Klondike | Unverändert |
| FreeCell | FreeCell | Unverändert |
| Baker's Game | Baker's Game | Unverändert |
| Eight Off | Eight Off | Unverändert |
| Seahaven Towers | Seahaven Towers | Unverändert |
| Yukon | Yukon | Unverändert |
| Alaska | Alaska | Unverändert |
| Moosehide | Moosehide | Unverändert |
| Golf | Golf | Unverändert |
| TriPeaks | TriPeaks | Unverändert |
| Draw 1 / Draw 3 | 1 Karte / 3 Karten | Ziehmodus in Klondike |
| Relaxed / Classic | entspannt / klassisch | Spielarten von Pyramide |
| tab (UI) | Reiter | UI-Reiter (Tastatur-Taste: Tab) |
| dock (help window) | andocken | Hilfefenster an eine Seite andocken (`Andocken: {side} [{key}]`) |
| achievement | Erfolg | Bildschirm: `Erfolge`; `Erfolg: {name}` |
| statistics | Statistik | Bildschirm: `Statistik` |
| streak | Serie | Statistik-Spalte: `Serie`; im Text `Siege in Folge` |
| assisted | assistiert | Statistik-Spalte: `Assist.`, Tag: `assistiert` |
| low vision | Sehhilfemodus | Barrierefreiheitsmodus: `Sehhilfemodus` |
| guide (panel) | Leitfaden | Seitenleiste mit Hinweisen zur fokussierten Karte und den Tasten (`Leitfaden-Leiste`) |
