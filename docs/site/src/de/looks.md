# Karten, Designs und Ton

Alles auf dieser Seite findest du in den **Einstellungen**. Der Reiter **Beliebt** sammelt, was am häufigsten geändert
wird. Auf den Reitern mit Bildern zeigt eine Vorschau, wie deine Wahl aussieht.

Jede Änderung gilt sofort und wird sofort gespeichert. Das Zeichen `•` steht neben jeder Einstellung, die du geändert hast.
Den Standard holst du zurück, indem du in dieser Zeile <kbd>Backspace</kbd> drückst oder das Zeichen anklickst. **Alle Einstellungen
zurücksetzen** auf dem Reiter **System** erledigt das für alle. Sprache, Sehhilfemodus, Favoriten, Statistik, Erfolge und
gespeichertes Spiel bleiben.

## Karten

- **Neun Vorderseiten-Stile:** International, Französisch, Deutsch, Italienisch, Spanisch, Portugiesisch, Schweizer,
  Ungarisch und Russisch, jeder mit eigenen Farbzeichen oder Buchstaben auf Buben, Damen und Königen.
- **Fünf Rückseiten-Stile:** Gitter, Karneval, Ornament, Schneemänner und Liebesbriefe. Die **Rückseitenfarbe** ist eine eigene Wahl.
- **Vorderseitenfarbe:** die Farbe des Designs, Weiß, Elfenbein, Hellgrau oder Dunkel.
- **Vierfarbiges Deck:** Pik schwarz, Herz rot, Karo blau und Kreuz grün.
- **Kartengröße:** `]` macht die Karten größer, `[` macht sie kleiner und `0` lässt das Spiel die Größe wählen, die
  ins Fenster passt.
- **Tisch:** seine Farbe (die des Designs, Grünfilz, Blau, Rot, Grau, Braun oder Schwarz) und seine Struktur
  (Schlicht, Filz oder Linien).

## Designs

Ein Design ist eine Sammlung von Farben für das ganze Spiel. Es gibt fünfzehn: Dunkel, Hell, Hoher Kontrast, Monokai,
Dracula, Nord, Gruvbox, Schneefeiertage, Feuerwerksabend, Tokyo Night, Miami-Tag, Rio bei Tag, Venedig bei Nacht, Rosengarten und Pralinenschachtel. Alle siehst du in den
[Bildern](gallery.md#themes).

Du kannst auch ein eigenes erstellen: Lege eine Datei namens `theme.toml` in den
[Ordner des Spiels](questions.md#files). Sie erscheint dann in der Liste als **Benutzerdefiniert**, wenn ihre Farben
gut lesbar sind.

## Die Kartenschrift {#card-font}

Das Spiel braucht keine besondere Schrift. Wenn du feinere Kartenbilder möchtest, bringt es zwei Schriften mit:
**oXySol Mono**, eine ganze Schrift für ein Terminal mit nur einer Schrift, und **oXySol Symbols**, nur die
Kartenbilder, die hinter eine Schrift kommen, die du schon hast.

1. **Installiere die Schriften.** Wenn du das Spiel installiert hast, ist das schon erledigt. Wenn du es ohne Installation
   nutzt, öffne den Ordner `fonts` neben dem Spiel und installiere die Dateien `oXySolMono-Regular.ttf` und
   `oXySolSymbols-Regular.ttf`.
2. **Lass dein Terminal sie nutzen.** In der klassischen Windows-Konsole stellst du in den Einstellungen, Anzeige,
   **oXySol-Schrift** auf Ein; dabei wird `oXySol Mono` verwendet. In jedem anderen Terminal wählst du entweder
   `oXySol Mono` als ganze Schrift oder behältst deine Schrift und legst `oXySol Symbols` dahinter.
3. **Stelle Symbole auf oXySol-Schrift** in den Einstellungen, Anzeige. Das Spiel zeigt einige Kartenzeichen und fragt, ob sie richtig
   aussehen. Wenn du mit Nein antwortest, ändert sich nichts.

## Ton und Musik

Der Reiter **Ton** hat einen Schalter und eine Lautstärke für die Spielmusik, die Menümusik, die Gewinnmusik und die
Effekte sowie eine maximale Lautstärke als Obergrenze für alle.

- **Klangstil:** Sanft oder Retro. Er ändert, wie jeder Ton und jedes Musikstück gespielt wird.
- **Musik:** Jazz, Pop, Elektro, Ruhig, Winterfeiertage und Karneval. Die letzten beiden gehören zu einer
  [Saison](#seasons) und bleiben aus, bis du sie einschaltest.
- **Gewinnfeier:** ein Trommelwirbel, Fanfaren, Winterfeiertage, Karneval oder eine zufällige Wahl.
- **Player-Fenster:** jedes Stück in voller Länge hören, darin vor- und zurückspringen, seine Geschwindigkeit ändern und den
  Equalizer einstellen.

Keinen Ton gibt es in der Linux-Version ohne Installation und bei einer entfernten Verbindung (SSH).

## Saisons {#seasons}

Eine Saison kleidet das Spiel für ein paar Wochen ein: Design, Kartenrücken, Musik und Gewinnfeier wechseln zusammen.
Jede Saison ist aus, bis du sie einschaltest. Wenn ihre Tage beginnen, fragt dich das Hauptmenü. In den Einstellungen,
Saisons, kannst du sie an jedem Tag ein- und ausschalten oder von selbst beginnen und enden lassen. Geht sie aus, kommt
deine eigene Auswahl zurück.

- **Winterfeiertage**, 7. Dezember – 6. Januar: Schnee, Weihnachtslieder und Feuerwerk um Mitternacht.
- **Karneval**, 28. Januar – 10. Februar: die Trommeln von Rio de Janeiro und die Masken von Venedig.
