[English](../features.md) · [Polski](../pl/features.md) · [Deutsch](../de/features.md) · [Español](../es/features.md) · [Français](../fr/features.md) · **Italiano** · [Nederlands](../nl/features.md) · [Português (Brasil)](../pt-br/features.md) · [Українська](../uk/features.md)

# Funzionalità

## Giochi

Ventitré giochi in dieci famiglie, un solo programma, un solo insieme di tasti:

- **Klondike**: pescare 1 o pescare 3.
- **Spider**: 1, 2 o 4 semi.
- **Famiglia FreeCell**: FreeCell, Baker's Game, Eight Off e Seahaven Towers.
- **Piramide**: rilassata o classica.
- **Famiglia Yukon**: Yukon, Solitario russo, Alaska, Moosehide e Australiano.
- **Famiglia Scorpione**: Scorpione, Vespa e Tre topolini ciechi.
- **Golf**: svuotare sette colonne sugli scarti, un grado più alto o più basso alla volta.
- **TriPeaks**: svuotare tre picchi sugli scarti, un grado più alto o più basso alla volta.
- **Canfield**: costruire quattro fondazioni a partire da un grado base; una riserva di 13 carte riempie le colonne vuote.
- **La Belle Lucie**: ordinare diciotto ventagli scoperti in ordine decrescente per seme, con due ridistribuzioni.

Il menu dei giochi elenca i giochi sotto intestazioni di famiglia che si chiudono e si aprono, mette una stella ai più
popolari, tiene i preferiti in un elenco a parte e trova un gioco mentre digiti il suo nome. Le regole di ogni gioco sono
nella finestra di aiuto (`i`, "Come giocare") e, più in dettaglio, nella
[wiki](https://github.com/beoArcha/oXyFlow.Solitaire/tree/main/docs/wiki/rules) (in inglese).

### Opzioni delle regole

Dieci righe in Impostazioni, scheda Gioco, cambiano le regole della partita successiva: Klondike: passaggi del mazzo
(Illimitati, 3 o 1) e Klondike: colonna vuota (Solo Re o Qualsiasi carta), la regola di distribuzione di Spider (Prima
riempi le colonne o Anche con colonna vuota), le celle libere di FreeCell (da 1 a 4, per FreeCell e Baker's Game), Golf:
Re e Asso, Golf: su un Re, TriPeaks: Re e Asso, Canfield: pesca dal mazzo, Canfield: mosse di colonna e La Belle Lucie:
merci. Una regola cambiata è mostrata sul tavolo. La ricerca di distribuzioni risolvibili e la verifica di
risolvibilità funzionano con ogni opzione delle regole; le distribuzioni selezionate sono valutate per le regole
predefinite.

## Distribuzioni: seed, distribuzioni risolvibili e difficoltà

Ogni distribuzione ha un **seed**. Copialo con `c` per rigiocare la distribuzione o condividerla.

- **Solo distribuzioni risolvibili.** Una nuova partita può attendere una distribuzione che il risolutore integrato ha
  dimostrato risolvibile. Il risolutore conosce ogni carta, quindi "risolvibile" significa che la distribuzione si può
  vincere, non che sia facile. Si attiva e si disattiva con `w` nel menu dei giochi o nelle impostazioni, scheda Gioco.
  Il menu dei giochi segna ogni gioco che non ha questa ricerca.
- **È vincibile?** Durante una partita, `w` pone al risolutore due domande insieme e mostra entrambe le risposte sul
  tavolo: se questa distribuzione si può vincere (`La mano:`) e se si può ancora vincere da dove sei (`Da qui:`). Ogni
  risposta è vincibile, non vincibile o ignoto, con un segno oltre che con un colore.
- **Nuova partita da seed.** Scegli prima il gioco, poi da dove viene il seed: digitarne uno, scegliere una delle
  distribuzioni che hai già giocato (la più recente per prima, con esito e tempo), lasciare che il gioco ne scelga una a
  caso oppure prendere una delle **distribuzioni selezionate**.
- **Cinque livelli di difficoltà.** Ogni gioco tranne La Belle Lucie offre tre distribuzioni selezionate per
  livello, da molto facile a molto difficile. Tutte sono dimostrate risolvibili. I livelli derivano da misurazioni:
  quanto lavoro ha richiesto il risolutore, quanto è lunga la linea vincente e se basta seguire soltanto i suggerimenti
  per vincere la distribuzione.

Le distribuzioni risolvibili, la verifica di risolvibilità e le distribuzioni selezionate funzionano in tutti i giochi
tranne La Belle Lucie.

## Aiuto durante il gioco

- **Pannello guida** (`g`): i dati della partita, lo scopo, i tasti (con l'indicazione di quelli attivi ora) e le azioni
  del mouse. A 130 colonne o più sta accanto al tavolo, con un pulsante **Nuova partita** in alto; sui terminali più
  stretti si apre in una finestra.
- **Pannello mosse possibili** (`v`): le azioni del gioco con i loro tasti, segnate quando funzionano ora, e il motivo
  quando non funzionano (se lo spazio verticale lo consente, o nella sua finestra). Qui l'azione del mazzo si chiama
  "Gira mazzo", come nella guida e nella riga `Fai:` sotto il tavolo.
- **Suggerimenti** (`h`): il gioco segna una mossa sul tavolo e la nomina. Per impostazione predefinita i suggerimenti
  usano solo ciò che il giocatore può vedere; **Conoscenza dei suggerimenti** può consentire la conoscenza completa.
  **Mossa migliore (coperte)** (`b`) è la mossa vincente che trova il risolutore: guarda le carte coperte e conta come
  suggerimento.
- **Mosse rapide**: `a` manda le carte sotto il cursore alla loro meta migliore, `e` fa lo stesso per la carta in cima
  agli scarti da qualsiasi punto del tavolo, e un doppio clic funziona come `a`. Le mosse rapide si possono disattivare
  nelle impostazioni o nelle opzioni rapide (`o`) se preferisci posare ogni carta da solo.
- **Tasto scarti (`e`)**: Automatico (la meta migliore, come sopra), Semiautomatico (sulla pila sotto il cursore, se
  accetta la carta) o No. Si imposta nelle impostazioni, scheda Gioco, e nelle opzioni rapide.
- **Completamento auto**: quando la vittoria è certa, le mosse rimanenti vengono giocate per te. Si può disattivare; in
  quel caso `f` completa la partita quando la vittoria è certa.
- **Nessuna mossa rimasta**: quando una partita non ha nessuna mossa valida, una finestra offre annulla, riavvia e una
  nuova partita. Si può disattivare nelle impostazioni, scheda Gioco, e nelle opzioni rapide; il tavolo dice allora che
  la partita non può più essere vinta e nomina quei tasti, e un suggerimento (`h`) apre la finestra.
- **Annulla e ripeti** (`u`, `r`), con un'opzione per giocare senza annulla.
- **Esporta la partita** (`x`): salva la partita in corso come file che una persona o un'IA possono leggere, nella
  cartella `snapshots` accanto alla partita salvata. La riga sotto il tavolo indica il nome del file. La vista e il
  formato si scelgono nelle impostazioni, scheda Gioco. La vista Giocatore contiene solo quello che vedi sul tavolo; la
  vista Completa aggiunge le carte coperte, il mazzo in ordine, il seed e tutte le mosse. Il formato è JSON o TOML, con
  gli stessi dati.

## Tastiera e mouse

Ogni azione funziona con la tastiera e con il mouse. Clicca una carta per prenderla e una meta per posarla, fai doppio
clic per una mossa rapida, trascina una carta sulla sua meta e fai clic destro per rimetterla a posto. Le righe in fondo
e i pulsanti di scorciatoia come Nuova partita o Chiudi mostrano il loro tasto, e la scheda attiva di una finestra non
sembra mai il pulsante a fuoco. La finestra di aiuto (`?`) elenca ogni tasto; può anche restare ancorata al lato dello
schermo (`d`). `q` chiede se uscire, in ogni schermata.

## Impostazioni

Le impostazioni hanno cinque schede:

- **Popolari** si apre per prima e raccoglie le impostazioni cambiate più spesso: lingua, tema, ipovisione, dimensione
  delle carte, stile facce, audio, musica e completamento auto.
- **Carte** contiene tutto ciò che riguarda le carte: stile delle facce e dei dorsi, colore delle facce, mazzo a quattro
  colori, colore dei dorsi, dimensione delle carte, colore e trama del tavolo, ambito dell'aura e indicatori di
  destinazione.
- **Schermo** contiene tutto ciò che riguarda la finestra: lingua, ipovisione, tema, visione dei colori, dimensione
  interfaccia, moto ridotto, simboli, profondità colore, schermo intero e dimensione finestra, il carattere oXySol, il
  carattere e la sua dimensione e la priorità del processo.
- **Audio** contiene il timbro, l'audio generale, un interruttore e un livello per musica, effetti di gioco, effetti
  vittoria ed effetti menu, i generi musicali, dove suona la musica, se la musica sfuma alla vittoria e le celebrazioni
  di vittoria. Il timbro cambia il suono di ogni effetto e di ogni brano; i generi scelgono quali brani suonano. Il
  pulsante alla fine di una riga riproduce un estratto e un secondo clic lo ferma; `p` fa lo stesso per la riga scelta.
- **Gioco** contiene gli aiuti: i pannelli guida e mosse possibili, completamento auto, mossa rapida, il tasto scarti,
  la finestra senza mosse, la conoscenza dei suggerimenti, la memoria del mazzo, solo smazzate vincibili, la vista e il formato della partita esportata, le dieci
  [opzioni delle regole](#opzioni-delle-regole) e la cancellazione di cronologia e statistiche.

Un'anteprima accanto all'elenco mostra una modifica prima che tu la tenga, su Popolari, Carte e Schermo. L'elenco resta
al suo posto mentre cambi un valore. Audio e Gioco non hanno anteprima e centrano il loro elenco.

## Carte e tavolo

- **Nove stili di facce**: Internazionale, Francese, Tedesco, Italiano, Spagnolo, Portoghese, Svizzero, Ungherese e Russo, ognuno
  con i propri segni di seme o i nomi delle figure.
- **Due stili di dorsi** (Reticolo e Ornamento) e il **colore dei dorsi** dal tema, Monokai o Dracula.
- **Colore delle facce**: quello del tema, bianco, avorio, grigio chiaro o scuro.
- **Colore del tavolo**: quello del tema, feltro verde, blu, rosso, grigio, marrone o nero. **Trama del tavolo**: liscia,
  di feltro o rigata.
- **Dimensione delle carte**: ingrandisci le carte con `]` e rimpicciolisci con `[`; `0` torna alla dimensione automatica
  che sta nella finestra. Le colonne lunghe si stringono perché la loro ultima carta resti sempre completamente visibile,
  e le carte si riducono solo quando stringere non basta.

## Temi e accessibilità

Sette temi: **Scuro** e **Chiaro** per il gioco di ogni giorno, **Contrasto elevato** per l'ipovisione, **Monokai**,
**Dracula**, **Nord** e **Gruvbox**. Ognuno è mostrato qui nella stessa posizione.

![Il tema Scuro](../img/it/theme-dark.svg)

![Il tema Chiaro](../img/it/theme-light.svg)

![Il tema Contrasto elevato](../img/it/theme-high-contrast.svg)

![Il tema Monokai](../img/it/theme-monokai.svg)

![Il tema Dracula](../img/it/theme-dracula.svg)

![Il tema Nord](../img/it/theme-nord.svg)

![Il tema Gruvbox](../img/it/theme-gruvbox.svg)

- **Ipovisione.** Un unico interruttore, offerto al primo avvio e nelle impostazioni: contrasto del testo di almeno 7:1 in
  ogni tema, le carte più grandi che entrano, un'aura spessa, grado e seme in grassetto, indicatori di cursore e di meta
  più grandi e, nella console classica di Windows, un carattere più grande. Ogni parte resta regolabile, e disattivare la
  modalità ripristina le impostazioni precedenti.
- **Visione dei colori.** Modalità per protanopia, deuteranopia, tritanopia e monocromatico cambiano i colori perché ciò
  che devi distinguere resti distinguibile. Il **mazzo a quattro colori** dà a ogni seme il suo colore: picche nere,
  cuori rossi, quadri blu e fiori verdi.
- **Il colore non è mai l'unico segnale.** I semi sono segni (♠ ♥ ♦ ♣) accanto al grado, l'elemento a fuoco è segnato
  da un simbolo, le carte prese e le mete hanno segni propri, i risultati di risolvibilità portano √, × o ?, e due righe
  sotto il tavolo dicono a parole dove si trova il cursore (`Ora:`) e che cosa puoi fare lì (`Fai:`). La
  [pagina sull'accessibilità](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/docs/wiki/accessibility.md) della
  wiki ha i dettagli.

## Statistiche

La schermata delle statistiche mostra i risultati di ogni gioco (vittorie, serie, tempo record e meno mosse) e una
cronologia di ogni distribuzione, dalla più recente e nell'orario locale. Dalla cronologia puoi rigiocare un seed,
copiarlo o far verificare al risolutore se una distribuzione era risolvibile.

## Obiettivi

Ci sono 23 obiettivi da ottenere: la prima partita, la prima vittoria, il primo riavvio, la vittoria dopo riavvio, dieci
vittorie, la vittoria in ogni variante di una famiglia, l’avvio di ogni variante, le vittorie di fila e in totale, e una
vittoria senza suggerimenti né annulla. Quando ne ottieni uno, un avviso con la sua icona e il suo nome appare per qualche secondo in fondo allo schermo, e l’ultimo compare nell’angolo in alto a destra del menu principale e del tavolo quando c’è spazio. La schermata
Obiettivi del menu principale li elenca tutti con la condizione e la data in cui ciascuno è stato ottenuto; uno non ancora
ottenuto mostra `·` e "Non ancora", così la differenza non dipende dal colore.

## Console di Windows

Su Windows, una partita avviata con un doppio clic, o con `oxysol -n`, possiede la propria finestra di console. Si apre a
schermo intero per impostazione predefinita, e in modalità finestra puoi sceglierne la dimensione nelle impostazioni:
Piccola (130x40), Media (195x60) o Grande (260x80). Una partita avviata in una console già aperta lascia quella console
com'è. Nella console classica di Windows, Ctrl+Più, Ctrl+Meno e Ctrl+0 cambiano la dimensione del carattere della console;
gli altri terminali usano i propri tasti di zoom.

## Lingue

Il gioco è disponibile in nove lingue: inglese, polacco, tedesco, spagnolo, francese, italiano, olandese, portoghese
brasiliano e ucraino. Scegline una con il selettore di bandiere nell'angolo in alto a sinistra del menu principale,
oppure nelle impostazioni; si applica subito. Questo sito è disponibile nelle stesse nove lingue.

## Cosa non è ancora

oXySol è una versione preliminare. Aspettati qualche spigolo vivo e segnalacelo nel
[tracciatore dei problemi](https://github.com/beoArcha/oXyFlow.Solitaire/issues).
