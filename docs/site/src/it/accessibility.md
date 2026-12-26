# Accessibilità

Ogni azione funziona con la tastiera e quasi tutte anche con il mouse, e il colore non è mai l'unico segno di qualcosa.
Questa pagina dice cosa aiuta, dove trovarlo, e cosa il gioco non può fare.

## Ipovisione

**Ipovisione** è un interruttore. Il gioco lo offre al primo avvio, ed è sempre in Impostazioni, nelle schede Popolari e
Aspetto. Imposta:

- il tema **Contrasto elevato**, con un contrasto di almeno 7:1 per tutto il testo in qualsiasi tema tu scelga dopo,
- le carte più grandi che entrano nella finestra, con grado e semi in grassetto,
- un alone spesso e segni più grandi per la carta scelta e le sue mete,
- testo più grande, nella console classica di Windows. In altri terminali usa il loro zoom, di solito <kbd>Ctrl</kbd>+<kbd>+</kbd>
  (su un Mac <kbd>Command</kbd>+<kbd>+</kbd>).

Puoi ancora cambiare ciascuno di questi. Quando disattivi l'interruttore, tornano le tue impostazioni precedenti.

## Visione dei colori

- **Visione dei colori** in Impostazioni, Aspetto ha modalità per protanopia, deuteranopia, tritanopia e monocromatico. Sostituiscono i
  colori che portano un significato con colori che si distinguono bene.
- Il **Mazzo a quattro colori** dà a ogni seme un colore proprio.

## Segni e parole accanto ai colori

- I semi sono segni (♠ ♥ ♦ ♣) accanto al grado.
- L'elemento scelto ha un segno (`►`), e così hanno le carte prese e i posti dove possono andare.
- La risposta a "Si può vincere?" ha anche un segno: `√` sì, `×` no, `?` ignoto.
- Due righe sotto il tavolo dicono a parole cosa sta succedendo. `Ora:` nomina la carta sotto il cursore, per esempio
  `Ora: Colonna 1: quattro di quadri`. `Fai:` elenca i tasti che fanno qualcosa in questo momento.

## Tastiera e mouse

- `?` o <kbd>F1</kbd> apre l'elenco di tutti i tasti. Sono anche sulla pagina [Comandi](controls.md).
- `v` elenca ogni azione, dice quali funzionano ora e perché le altre no.
- Con il mouse, clicca su una carta e poi sulla sua meta, o trascinala. Un doppio clic la manda nel posto migliore.
- Niente richiede velocità. L'orologio si limita a contare, e `u` annulla una mossa.

## Meno movimento

**Moto ridotto** in Impostazioni, Aspetto ferma le animazioni. **Completamento auto** gioca comunque una per una le
ultime mosse di una partita vinta. Qualsiasi tasto lo ferma, e puoi disattivarlo in Impostazioni, Gioco.

## Cosa non può fare

- **Screen reader:** non abbiamo provato il gioco con nessuno screen reader, quindi non possiamo promettere che funzioni. Le righe `Ora:` e `Fai:`
  sono testo semplice, ma il tavolo è un'immagine fatta di caratteri.
- **Voce e braille:** il gioco non ha un supporto proprio.
- **Tasti personalizzati:** i tasti non si possono cambiare.
- **Una finestra piccola:** il gioco ha bisogno di 100 colonne e 30 righe. Testo molto grande potrebbe non lasciare
  abbastanza spazio. In una finestra più piccola, premi `q` per uscire.
- **Qualsiasi livello audio con il mouse:** il cursore si muove a passi del 5%. Per un livello intermedio, scrivi il
  numero in Impostazioni, Audio.
- **Contrasto pieno con 16 colori:** sulle carte chiare solo i semi neri hanno il contrasto pieno, anche in Ipovisione.
  Gli altri si leggono peggio con il colore delle facce Grigio chiaro. Il gioco controlla i colori RGB del tuo tema, non
  i 16 colori con nome.

Se qualcosa ti impedisce di giocare, [scrivici](https://github.com/beoArcha/oXyFlow.Solitaire/issues).
