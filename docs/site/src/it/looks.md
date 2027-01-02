# Carte, temi e suono

Tutto in questa pagina è in **Impostazioni**. La scheda **Popolari** raccoglie ciò che si cambia più spesso. Nelle schede con immagini un'anteprima mostra l'effetto della tua scelta.

Ogni modifica vale subito e viene salvata subito. Il segno `•` compare accanto a ogni impostazione che hai cambiato. Per tornare al
valore predefinito, premi <kbd>Backspace</kbd> su quella riga o fai clic sul segno. **Ripristina tutte le impostazioni**, nella scheda
**Sistema**, lo fa per tutte. Restano la lingua, l'ipovisione, i preferiti, le statistiche, gli obiettivi e la partita salvata.

## Carte

- **Nove stili di faccia:** internazionale, francese, tedesco, italiano, spagnolo, portoghese, svizzero, ungherese e russo, ciascuno con i suoi segni di seme o lettere sui fanti, le dame e i re.
- **Cinque stili di dorso:** Reticolo, Carnevale, Ornamento, Pupazzi di neve e Lettere d'amore. Il **Colore dei dorsi** è una scelta a parte.
- **Colore delle facce:** il colore del tema, bianco, avorio, grigio chiaro o scuro.
- **Mazzo a quattro colori:** picche nere, cuori rossi, quadri blu e fiori verdi.
- **Dimensione carte:** `]` rende le carte più grandi, `[` più piccole e `0` lascia che il gioco scelga la dimensione
  che sta nella finestra.
- **Tavolo:** il suo colore (quello del tema, feltro verde, blu, rosso, grigio, marrone o nero) e la sua trama (liscia,
  feltro o rigata).

## Temi

Un tema è un insieme di colori per tutto il gioco. Ce ne sono quindici: Scuro, Chiaro, Contrasto elevato, Monokai, Dracula,
Nord, Gruvbox, Feste innevate, Notte di fuochi d'artificio, Tokyo Night, Giorno di Miami, Rio di giorno, Venezia di notte, Giardino di rose e Scatola di cioccolatini. Li trovi tutti nelle
[immagini](gallery.md#themes).

Puoi anche farne uno tuo: metti un file chiamato `theme.toml` nella
[cartella del gioco](questions.md#files). Apparirà nell'elenco come **Personalizzato**, se i suoi colori sono abbastanza
leggibili.

## Il carattere delle carte {#card-font}

Il gioco non ha bisogno di un carattere speciale. Se vuoi immagini di carte più fini, il gioco porta due caratteri:
**oXySol Mono**, un carattere completo per un terminale che ne ha uno solo, e **oXySol Symbols**, solo le immagini
delle carte, da mettere dietro un carattere che hai già.

1. **Installa i caratteri.** Se hai installato il gioco, è già fatto. Se lo usi senza installare, apri la cartella
   `fonts` accanto al gioco e installa i file `oXySolMono-Regular.ttf` e `oXySolSymbols-Regular.ttf`.
2. **Impostali nel terminale.** Nella console classica di Windows, imposta **Carattere oXySol** su Sì in Impostazioni,
   Aspetto; usa `oXySol Mono`. In qualsiasi altro terminale, scegli `oXySol Mono` come carattere completo oppure tieni
   il tuo carattere e metti `oXySol Symbols` dietro di esso.
3. **Imposta Simboli su carattere oXySol** in Impostazioni, Aspetto. Il gioco mostra alcuni segni di carte e chiede se sembrano corretti.
   Se rispondi No, niente cambia.

## Suono e musica

La scheda **Audio** ha un interruttore e un volume per la musica di gioco, la musica del menu, la musica di vittoria
e gli effetti, e un volume massimo che vale per tutti.

- **Stile del suono:** Dolce o Retro. Cambia il modo in cui suonano tutti i suoni e i brani.
- **Musica:** jazz, pop, electro, calma, feste d'inverno e carnevale. Gli ultimi due appartengono a una
  [stagione](#seasons) e restano disattivati finché non li attivi.
- **Celebrazione:** un rullo di tamburo, fanfare, feste d'inverno, carnevale o una scelta casuale.
- **Finestra del lettore:** ascolta ogni brano per intero, vai avanti o indietro, cambiane la velocità e regola
  l'equalizzatore.

Non c'è suono nella versione Linux senza installazione, o quando giochi su una connessione remota (SSH).

## Stagioni {#seasons}

Una stagione veste il gioco per qualche settimana: il tema, il dorso delle carte, la musica e la celebrazione cambiano
insieme. Ogni stagione è spenta finché non la attivi. Quando cominciano i suoi giorni, il menu principale te lo chiede.
In Impostazioni, Stagioni, puoi attivarla e spegnerla in qualsiasi giorno, o lasciare che cominci e finisca da sola.
Quando si spegne, tornano le tue scelte.

- **Feste d'inverno**, 7 dicembre – 6 gennaio: neve, canti di Natale e fuochi d'artificio a mezzanotte.
- **Carnevale**, 28 gennaio – 10 febbraio: i tamburi di Rio de Janeiro e le maschere di Venezia.
