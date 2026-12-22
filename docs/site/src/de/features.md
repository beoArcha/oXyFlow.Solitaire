[English](../features.md) · [Polski](../pl/features.md) · **Deutsch** · [Español](../es/features.md) · [Français](../fr/features.md) · [Italiano](../it/features.md) · [Nederlands](../nl/features.md) · [Português (Brasil)](../pt-br/features.md) · [Українська](../uk/features.md)

# Funktionen

## Spiele

Dreiundzwanzig Spiele in zehn Familien, ein Programm, ein Satz Tasten:

- **Klondike**: 1 oder 3 Karten ziehen.
- **Spider**: 1, 2 oder 4 Farben.
- **FreeCell-Familie**: FreeCell, Baker's Game, Eight Off und Seahaven Towers.
- **Pyramide**: Entspannt oder Klassisch.
- **Yukon-Familie**: Yukon, Russisches Solitaire, Alaska, Moosehide und Australisch.
- **Skorpion-Familie**: Skorpion, Wespe und Drei blinde Mäuse.
- **Golf**: sieben Spalten auf den Ablagestapel abräumen, jeweils einen Rang höher oder tiefer.
- **TriPeaks**: drei Gipfel auf den Ablagestapel abräumen, jeweils einen Rang höher oder tiefer.
- **Canfield**: vier Fundamente ab einem Startrang aufbauen; eine Reserve aus 13 Karten füllt leere Spalten.
- **La Belle Lucie**: achtzehn offene Fächer absteigend in Farbe bauen, mit zwei Neuausteilungen.

Das Spielmenü listet die Spiele unter Familienüberschriften, die sich ein- und ausklappen lassen, markiert die
beliebten mit einem Stern, hält deine Favoriten in einer eigenen Liste und findet ein Spiel, sobald du seinen Namen
eintippst. Die Regeln jedes Spiels stehen im Hilfefenster (`i`, „Spielanleitung“) und ausführlicher im
[Wiki](https://github.com/beoArcha/oXyFlow.Solitaire/tree/main/docs/wiki/rules) (auf Englisch).

### Regeloptionen

Zehn Zeilen im Reiter Spielablauf der Einstellungen ändern die Regeln des nächsten Spiels: Klondike:
Stapeldurchgänge (Unbegrenzt, 3 oder 1) und Klondike: leere Spalte (Nur König oder Jede Karte), die Spider-Austeilregel
(Erst Spalten füllen oder Auch mit leerer Spalte), FreeCell: freie Zellen (1 bis 4, für FreeCell und Baker's Game), Golf:
König und Ass, Golf: auf einen König, TriPeaks: König und Ass, Canfield: Karten ziehen, Canfield: Spaltenzüge und
La Belle Lucie: Merci. Eine geänderte Regel wird auf dem Spielfeld angezeigt. Die Suche nach lösbaren Austeilungen und
die Lösbarkeitsprüfung funktionieren mit jeder Regeloption; die ausgewählten Austeilungen sind für die Standardregeln
bewertet.

## Austeilungen: Seeds, lösbare Austeilungen und Schwierigkeit

Jede Austeilung hat einen **Seed**. Kopiere ihn mit `c`, um die Austeilung noch einmal zu spielen oder sie zu teilen.

- **Nur lösbare Austeilungen.** Ein neues Spiel kann auf eine Austeilung warten, die der eingebaute Löser als lösbar
  nachgewiesen hat. Der Löser kennt jede Karte, „lösbar“ heißt also: Die Austeilung lässt sich gewinnen, nicht: sie ist
  leicht. Mit `w` im Spielmenü oder in den Einstellungen im Reiter Spielablauf schaltest du das um. Das Spielmenü
  markiert jedes Spiel ohne diese Suche.
- **Ist sie lösbar?** Während eines Spiels fragt `w` den Löser zwei Dinge auf einmal und zeigt beide Antworten auf dem
  Spielfeld: ob sich diese Austeilung gewinnen lässt (`Das Spiel:`) und ob sie von deiner Stelle aus noch zu gewinnen
  ist (`Von hier:`). Jede Antwort lautet lösbar, nicht lösbar oder unbekannt und trägt ein Zeichen und nicht nur eine
  Farbe.
- **Neues Spiel aus Seed.** Wähle zuerst das Spiel, dann die Herkunft des Seeds: einen eintippen, eine der Austeilungen
  wählen, die du schon gespielt hast (die neueste zuerst, mit Ergebnis und Zeit), das Spiel eine davon zufällig wählen
  lassen oder eine der **ausgewählten Austeilungen** nehmen.
- **Fünf Schwierigkeitsstufen.** Jedes Spiel außer La Belle Lucie bietet für jede Stufe drei ausgewählte
  Austeilungen, von sehr einfach bis sehr schwer. Alle sind nachweislich lösbar. Die Stufen beruhen auf Messungen: wie
  viel Arbeit der Löser brauchte, wie lang die Gewinnlinie ist und ob allein das Befolgen der Hinweise die Austeilung
  gewinnt.

Lösbare Austeilungen, die Lösbarkeitsprüfung und die ausgewählten Austeilungen funktionieren in jedem Spiel außer in
La Belle Lucie.

## Hilfe während des Spiels

- **Leitfaden-Leiste** (`g`): die Angaben zum Spiel, das Ziel, die Tasten (mit Markierung derer, die jetzt funktionieren)
  und die Mausgesten. Ab 130 Spalten steht sie neben dem Spielfeld, oben mit einem Knopf **Neues Spiel**; auf
  schmaleren Terminals öffnet sie sich in einem Fenster.
- **Züge-Leiste** (`v`): die Aktionen des Spiels mit ihren Tasten, markiert, wenn sie jetzt funktionieren, und mit dem
  Grund, wenn nicht (sofern die Höhe reicht, sonst in ihrem Fenster). Die Talon-Aktion heißt hier und im Leitfaden
  „Vom Talon ziehen“, in der Zeile `Möglich:` unter dem Spielfeld „Talon“.
- **Hinweise** (`h`): Das Spiel markiert einen Zug auf dem Spielfeld und benennt ihn. Standardmäßig nutzen Hinweise
  nur, was der Spieler sehen kann; **Hinweiswissen** kann volles Wissen erlauben. **Bester Zug (Verdeckte)** (`b`) ist
  der Gewinnzug, den der Löser findet: Er sieht verdeckte Karten an und zählt als Hinweis.
- **Schnelle Züge**: `a` schickt die Karten unter dem Cursor zu ihrem besten Ziel, `e` tut dasselbe für die oberste Karte
  des Ablagestapels, von überall auf dem Spielfeld, und ein Doppelklick wirkt wie `a`. Schnelle Züge lassen sich in den
  Einstellungen oder in den Schnelloptionen (`o`) abschalten, wenn du jede Karte selbst ablegen willst.
- **Ablage-Taste (`e`)**: Automatisch (das beste Ziel, wie oben), Halbautomatisch (auf den Stapel unter dem Cursor, wenn
  er die Karte annimmt) oder Aus. Eingestellt wird sie in den Einstellungen im Reiter Spielablauf und in den
  Schnelloptionen.
- **Automatisches Beenden**: Sobald der Gewinn sicher ist, werden die restlichen Züge für dich gespielt. Es lässt sich
  abschalten; `f` stellt das Spiel dann fertig, sobald der Gewinn sicher ist.
- **Keine Züge mehr**: Wenn ein Spiel keinen gültigen Zug mehr hat, bietet ein Dialog Rückgängig, einen Neustart und ein
  neues Spiel an. Er lässt sich in den Einstellungen im Reiter Spielablauf und in den Schnelloptionen abschalten; das
  Spielfeld sagt dann, dass das Spiel nicht mehr zu gewinnen ist, und nennt diese Tasten, und ein Hinweis (`h`) öffnet
  den Dialog.
- **Rückgängig und Wiederholen** (`u`, `r`), mit einer Option, ohne Rückgängig zu spielen.
- **Spiel exportieren** (`x`): speichert das laufende Spiel als Datei, die ein Mensch oder eine KI lesen kann, im
  Ordner `snapshots` neben dem gespeicherten Spiel. Die Zeile unter dem Spielfeld nennt die Datei. Ansicht und Format wählst
  du in den Einstellungen im Reiter Spielablauf. Die Ansicht „Spieler“ enthält nur, was du am Tisch siehst, „Voll“ auch
  die verdeckten Karten, den Talon in seiner Reihenfolge, den Seed und alle Züge. Das Format ist JSON oder TOML, die
  Daten sind dieselben.

## Tastatur und Maus

Jede Aktion funktioniert mit der Tastatur und mit der Maus. Klicke eine Karte an, um sie aufzunehmen, und klicke ein Ziel
an, um sie abzulegen, mache einen Doppelklick für einen schnellen Zug, ziehe eine Karte auf ihr Ziel oder klicke mit der
rechten Taste, um sie zurückzulegen. Fußzeilen und Knöpfe wie Neues Spiel oder Schließen zeigen ihre Taste, und der
aktive Reiter eines Fensters sieht nie wie der fokussierte Knopf aus. Das Hilfefenster (`?`) listet jede Taste auf; es
kann auch seitlich am Bildschirm angedockt bleiben (`d`). `q` fragt auf jedem Bildschirm, ob du beenden willst.

## Einstellungen

Die Einstellungen haben fünf Reiter:

- **Beliebt** öffnet sich zuerst und sammelt die Einstellungen, die am häufigsten geändert werden: Sprache, Design,
  Sehhilfemodus, Kartengröße, Vorderseiten-Stil, Ton, Musik und Automatisches Beenden.
- **Karten** enthält alles rund um die Karten: Vorder- und Rückseiten-Stil, die Vorderseitenfarbe, das vierfarbige Deck,
  die Rückseitenfarbe, die Kartengröße, den Tisch, den Leuchtbereich und die Zielmarkierungen.
- **Bildschirm** enthält alles rund um das Fenster: Sprache, Sehhilfemodus, Design, Farbsehen, Oberflächengröße,
  reduzierte Bewegung, Symbole, Farbtiefe, Vollbild und Fenstergröße, die oXySol-Schrift, die Schrift und ihre Größe
  sowie die Prozesspriorität.
- **Ton** enthält die Klangfarbe, den Ton insgesamt, je einen Schalter und Pegel für Musik, Spiel-, Gewinn- und
  Menüeffekte, die Musikgenres, wo sie spielt, ob die Musik bei einem Gewinn leiser wird und die Gewinnfeiern. Die
  Klangfarbe ändert, wie jeder Effekt und jedes Stück klingt; die Genres wählen, welche Stücke spielen. Der Knopf am
  Ende einer Zeile spielt eine Hörprobe, ein zweiter Klick stoppt sie; `p` tut dasselbe für die gewählte Zeile.
- **Spielablauf** enthält die Hilfen: die Leitfaden- und Züge-Leiste, Automatisches Beenden, den schnellen Zug, die
  Ablage-Taste, den Kein-Zug-Dialog, das Hinweiswissen, das Talon-Gedächtnis, nur gewinnbare Spiele, Ansicht und Format des exportierten
  Spiels, die zehn [Regeloptionen](#regeloptionen) und das Löschen von Verlauf und Statistik.

Eine Vorschau neben der Liste zeigt eine Änderung, bevor du sie behältst, auf Beliebt, Karten und Bildschirm. Die Liste
bleibt an Ort und Stelle, während du einen Wert änderst. Ton und Spielablauf haben keine Vorschau und zentrieren ihre
Liste.

## Karten und Tisch

- **Neun Vorderseiten-Stile**: International, Französisch, Deutsch, Italienisch, Spanisch, Portugiesisch, Schweizer,
  Ungarisch und Russisch, jeweils mit eigenen Farbzeichen oder Bildkarten-Emblemen.
- **Zwei Rückseiten-Stile** (Gitter und Ornament) und die **Rückseitenfarbe** aus dem Design, Monokai oder Dracula.
- **Vorderseitenfarbe**: die des Designs, Weiß, Elfenbein, Hellgrau oder Dunkel.
- **Tischfarbe**: die Farbe des Designs, Grünfilz, Blau, Rot, Grau, Braun oder Schwarz. **Tischstruktur**: Schlicht,
  Filz oder Linien.
- **Kartengröße**: Mit `]` werden die Karten größer, mit `[` kleiner; `0` stellt die automatische Größe wieder her, die
  in das Fenster passt. Lange Spalten rücken enger zusammen, damit ihre letzte Karte immer ganz sichtbar bleibt, und die
  Karten werden nur kleiner, wenn das Zusammenrücken nicht reicht.

## Designs und Barrierefreiheit

Sieben Designs: **Dunkel** und **Hell** für den Alltag, **Hoher Kontrast** für Sehschwächen, **Monokai**,
**Dracula**, **Nord** und **Gruvbox**.
Jedes wird hier an derselben Position gezeigt.

![Das Design Dunkel](../img/de/theme-dark.svg)

![Das Design Hell](../img/de/theme-light.svg)

![Das Design Hoher Kontrast](../img/de/theme-high-contrast.svg)

![Das Design Monokai](../img/de/theme-monokai.svg)

![Das Design Dracula](../img/de/theme-dracula.svg)

![Das Design Nord](../img/de/theme-nord.svg)

![Das Design Gruvbox](../img/de/theme-gruvbox.svg)

- **Sehhilfemodus.** Ein Schalter, angeboten beim ersten Start und in den Einstellungen: Textkontrast von mindestens 7:1
  in jedem Design, die größten Karten, die passen, ein dickes Leuchten, fetter Rang und fette Farbe, größere Fokus- und
  Zielmarkierungen und in der klassischen Windows-Konsole eine größere Schrift. Jeder Teil bleibt einstellbar, und wenn
  du den Modus ausschaltest, kehren deine früheren Einstellungen zurück.
- **Farbsehen.** Die Modi für Protanopie, Deuteranopie, Tritanopie und Monochrom ändern die Farben so, dass Dinge, die du
  unterscheiden musst, unterscheidbar bleiben. Das **vierfarbige Deck** gibt jeder Farbe ihre eigene Farbe: Pik schwarz,
  Herz rot, Karo blau und Kreuz grün.
- **Farbe ist nie das einzige Signal.** Die Farben stehen als Zeichen (♠ ♥ ♦ ♣) neben dem Rang, das fokussierte Element
  trägt ein Symbol, aufgenommene Karten und Ziele haben eigene Markierungen, Ergebnisse der Lösbarkeitsprüfung tragen √,
  × oder ?, und zwei Zeilen unter dem Spielfeld sagen in Worten, wo der Cursor steht (`Jetzt:`) und was du dort tun
  kannst (`Möglich:`). Die
  [Seite zur Barrierefreiheit](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/docs/wiki/accessibility.md) im
  Wiki hat die Einzelheiten.

## Statistik

Der Statistikbildschirm zeigt die Ergebnisse für jedes Spiel (Siege, Serien, Bestzeit und die wenigsten Züge) und einen
Verlauf jeder Austeilung, die neueste zuerst und in deiner Ortszeit. Aus dem Verlauf kannst du einen Seed erneut
spielen, ihn kopieren oder den Löser prüfen lassen, ob eine Austeilung lösbar war.

## Erfolge

Es gibt 23 Erfolge zu holen: das erste Spiel, den ersten Sieg und Neustart, jede Variante einer Familie gewonnen, jede
Variante begonnen, Siege in Folge und insgesamt sowie einen Sieg ohne Hinweise oder Rückgängig. Wenn du einen holst,
erscheint einige Sekunden lang unten am Bildschirm ein Hinweis mit seinem Symbol und Namen, und der neueste steht oben
rechts im Hauptmenü und auf dem Spielfeld, wenn dort Platz ist. Der Bildschirm
Erfolge im Hauptmenü listet alle mit ihrer Bedingung und dem Datum, an dem du sie geholt hast; einen noch nicht
erreichten zeigt er mit `·` und „Noch nicht“, damit der Unterschied nicht von der Farbe abhängt.

## Windows-Konsole

Unter Windows besitzt ein Spiel, das per Doppelklick oder mit `oxysol -n` gestartet wird, sein eigenes Konsolenfenster.
Es öffnet sich standardmäßig im Vollbild, und im Fenstermodus kannst du seine Größe in den Einstellungen wählen:
130 × 40, 195 × 60 oder 260 × 80. Ein Spiel, das in einer bereits geöffneten Konsole startet, lässt diese Konsole, wie
sie ist. In der klassischen Windows-Konsole ändern Strg+Plus, Strg+Minus und Strg+0 die Schriftgröße der Konsole; andere
Terminals zoomen mit ihren eigenen Tasten.

## Sprachen

Das Spiel gibt es in neun Sprachen: Englisch, Polnisch, Deutsch, Spanisch, Französisch, Italienisch, Niederländisch,
brasilianisches Portugiesisch und Ukrainisch. Wähle eine mit der Flaggenauswahl oben links im Hauptmenü oder in den
Einstellungen; sie gilt sofort. Diese Website gibt es in denselben neun Sprachen.

## Was noch fehlt

oXySol ist eine Vorabversion. Rechne mit Ecken und Kanten und sag uns davon in der
[Fehlerliste](https://github.com/beoArcha/oXyFlow.Solitaire/issues).
