# Barrierefreiheit

Jede Aktion funktioniert mit der Tastatur und fast jede auch mit der Maus, und die Farbe ist nie das einzige Zeichen für
etwas. Diese Seite sagt, was hilft, wo du es findest und was das Spiel nicht kann.

## Sehhilfemodus

**Sehhilfemodus** ist ein einziger Schalter. Das Spiel bietet ihn beim ersten Start an, und er ist immer in den
Einstellungen zu finden, auf den Reitern Beliebt und Bildschirm. Er stellt ein:

- das Design **Hoher Kontrast** mit einem Kontrast von mindestens 7:1 für den gesamten Text in jedem Design, das du
  später wählst,
- die größten Karten, die ins Fenster passen, mit fetten Rängen und Farbzeichen,
- ein dickes Leuchten und größere Markierungen für die gewählte Karte und ihre Ziele,
- größeren Text in der klassischen Windows-Konsole. In anderen Terminals nutzt du deren eigenen Zoom, meist
  <kbd>Strg</kbd>+<kbd>+</kbd> (auf einem Mac <kbd>Command</kbd>+<kbd>+</kbd>).

Du kannst jeden dieser Punkte weiterhin ändern. Wenn du den Schalter ausschaltest, kehren deine früheren Einstellungen
zurück.

## Farbsehen

- **Farbsehen** in den Einstellungen, Bildschirm, hat Modi für Protanopie, Deuteranopie, Tritanopie und Monochrom. Sie
  ersetzen die Farben, die eine Bedeutung tragen, durch Farben, die sich unterscheiden lassen.
- **Vierfarbiges Deck:** Pik, Herz, Karo und Kreuz bekommen je einen eigenen Farbton.

## Zeichen und Wörter neben den Farben

- Die Kartenfarben stehen als Zeichen (♠ ♥ ♦ ♣) neben dem Rang.
- Das gewählte Element hat eine Markierung (`►`), und aufgenommene Karten und ihre Ziele haben auch eine.
- Die Antwort auf „Lösbar?“ hat ebenfalls ein Zeichen: `√` ja, `×` nein, `?` unbekannt.
- Zwei Zeilen unter dem Spielfeld sagen in Worten, was gerade passiert. `Jetzt:` nennt die Karte unter dem Cursor, zum
  Beispiel `Jetzt: Spalte 1: Karo Vier`. `Möglich:` listet die Tasten auf, die gerade etwas bewirken.

## Tastatur und Maus

- `?` oder <kbd>F1</kbd> öffnet die Liste aller Tasten. Sie stehen auch auf der Seite [Steuerung](controls.md).
- `v` listet jede Aktion auf, sagt, welche gerade funktioniert, und warum die anderen nicht.
- Mit der Maus klickst du auf eine Karte und dann auf ihr Ziel, oder du ziehst sie. Ein Doppelklick schickt sie an den
  besten Platz.
- Nichts erfordert Eile. Die Uhr zählt nur mit, und `u` nimmt einen Zug zurück.

## Weniger Bewegung

**Reduzierte Bewegung** in den Einstellungen, Bildschirm, stoppt die Animationen. **Automatisches Beenden** spielt die
letzten Züge eines gewonnenen Spiels trotzdem nacheinander. Jede Taste hält es an, und du kannst es in den
Einstellungen, Spielablauf, ausschalten.

## Was es nicht kann

- **Screenreader:** Wir haben das Spiel mit keinem getestet und können daher nicht versprechen, dass es funktioniert.
  Die Zeilen `Jetzt:` und `Möglich:` sind reiner Text, aber das Spielfeld ist ein Bild aus Zeichen.
- **Sprachausgabe und Braille:** Das Spiel hat keine eigene Unterstützung dafür.
- **Eigene Tasten:** Die Tasten lassen sich nicht ändern.
- **Ein kleines Fenster:** Das Spiel braucht 100 Spalten und 30 Zeilen. Sehr großer Text lässt vielleicht nicht genug
  Platz. In einem kleineren Fenster beendest du das Spiel mit `q`.
- **Jede Lautstärke mit der Maus:** Der Regler bewegt sich in Schritten von 5 %. Für einen Wert dazwischen gib die Zahl
  in den Einstellungen, Ton, ein.
- **Voller Kontrast mit 16 Farben:** Auf hellen Karten haben nur die schwarzen Kartenfarben vollen Kontrast, auch im
  Sehhilfemodus. Die anderen sind bei der Vorderseitenfarbe Hellgrau am schwächsten. Das Spiel prüft die RGB-Farben deines
  eigenen Designs, nicht die 16 benannten Farben.

Wenn dich etwas am Spielen hindert, sag es uns bitte über
[die Fehlerliste](https://github.com/beoArcha/oXyFlow.Solitaire/issues).
