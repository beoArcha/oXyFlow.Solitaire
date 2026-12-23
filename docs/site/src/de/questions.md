# Fragen und Antworten

## Installieren, aktualisieren und entfernen

### Wie installiere, aktualisiere oder entferne ich das Spiel?

Auf der [Download-Seite](install.md) stehen die Schritte für Windows, Mac und Linux.

### Windows oder macOS warnt mich vor der Datei. Ist sie sicher?

Die Warnung erscheint, weil die Datei nicht signiert ist: Ein Zertifikat kostet Geld, und das Spiel ist kostenlos. Um
sicherzugehen, dass deine Datei die ist, die wir veröffentlicht haben, vergleiche sie mit der Liste der Prüfsummen auf der
[Download-Seite](install.md#good-to-know). Der ganze
[Quellcode](https://github.com/beoArcha/oXyFlow.Solitaire) ist öffentlich.

### Warum gibt es unter Linux keinen Ton?

Die Version ohne Installation hat keinen. Installiere stattdessen das Paket `.deb` oder `.rpm`. Auch über eine
entfernte Verbindung (SSH) gibt es keinen Ton.

### Braucht das Spiel das Internet?

Nein. Es verbindet sich nie mit irgendetwas, und es gibt weder Werbung noch ein Konto.

## Das Fenster

### Das Spiel meldet „Terminal zu klein“

Das Spiel braucht 100 Spalten und 30 Zeilen. Mache das Fenster größer oder den Text kleiner mit
<kbd>Strg</kbd>+<kbd>-</kbd> (auf einem Mac <kbd>Command</kbd>+<kbd>-</kbd>).

### Ich sehe Quadrate oder Fragezeichen statt Kartenzeichen

Deiner Schrift fehlen diese Zeichen. Stelle in den Einstellungen, Bildschirm, **Symbole** auf **ASCII**, oder starte
das Spiel mit `oxysol --ascii`. Dann nutzt es nur einfache Buchstaben und Zeichen.

### Die Farben wirken falsch

Stelle in den Einstellungen, Bildschirm, **Farbtiefe** auf 256 oder 16 Farben. Das Spiel funktioniert auch mit 16
Farben. In einem Terminal ganz ohne Farben haben wir es nicht getestet.

### Wie ändere ich die Sprache?

Klicke oben links im Hauptmenü auf die Flagge oder nutze die Einstellungen. Die Sprache ändert sich sofort.

## Spiele {#deals}

### Wie spiele ich dasselbe Spiel noch einmal oder schicke es jemandem?

Jedes Spiel hat eine Nummer, den **Seed**. Drücke während eines Spiels `c`, um ihn zu kopieren. Dein Gegenüber wählt
im Hauptmenü **Neues Spiel mit Seed**, nimmt dasselbe Spiel und tippt die Nummer ein. Dann liegen die Karten auf jedem
Computer gleich. Wenn du die Regeln in den Einstellungen geändert hast, muss dein Gegenüber sie genauso ändern.

Um eines deiner früheren Spiele noch einmal zu spielen, wähle **Neues Spiel mit Seed** und dann **Gespielte Seeds**,
oder suche es in der Statistik.

### Was bedeutet „lösbar“?

Das Programm hat Zug für Zug einen Weg gefunden, dieses Spiel zu gewinnen. Es kennt jede Karte, auch die verdeckten. Ein
lösbares Spiel kann also trotzdem schwer sein, wenn man die verdeckten Karten nicht sieht.

### Wie bekomme ich nur lösbare Spiele?

Drücke in der Liste der Spiele `w`, oder schalte in den Einstellungen, Spielablauf, **Nur lösbare Spiele** ein.
Während eines Spiels sagt `w`, ob sich dieses Spiel von Anfang an gewinnen ließ und ob du es jetzt noch gewinnen kannst.

### Warum steht manchmal „unentschieden“?

Manche Spiele sind zu schwer, um sie in angemessener Zeit zu prüfen. „Unentschieden“ bedeutet nur, dass die Antwort offen ist, nicht, dass das Spiel verloren ist. La Belle Lucie hat gar keine solche Prüfung.

### Schummeln Hinweise?

Nein, außer du erlaubst es. Ein Hinweis (`h`) kennt nur, was du siehst. **Hinweiswissen** in den Einstellungen,
Spielablauf, lässt ihn jede Karte kennen oder nur die Regeln. Die Taste `b` zeigt einen Gewinnzug und schaut immer auf
die verdeckten Karten.

## Deine Daten

### Wo sind meine Spiele und Einstellungen? {#files}

In einem Ordner auf deinem Computer:

- **Windows:** `%APPDATA%\oXyFlow\oXySol\data`
- **Mac:** `~/Library/Application Support/oXyFlow.oXySol`
- **Linux:** `~/.local/share/oxysol`
- **Ohne Installation, unter jedem System:** der Ordner `data` neben dem Spiel

### Wie ziehe ich meine Spiele auf einen anderen Computer um?

Schließe das Spiel auf beiden Computern und kopiere dann den ganzen Ordner.

### Wie lösche ich meine Statistiken?

Wähle in den Einstellungen, Spielablauf, **Verlauf und Statistik löschen**. Ein Spiel, das du noch nicht beendet hast,
bleibt erhalten.
