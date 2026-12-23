# Domande

## Installare, aggiornare e rimuovere

### Come installo, aggiorno o rimuovo il gioco?

La [pagina di download](install.md) ha i passi per Windows, Mac e Linux.

### Windows o macOS mi avverte del file. È sicuro?

L'avviso compare perché il file non è firmato: un certificato costa soldi, e il gioco è gratuito. Per verificare che il tuo file sia quello che abbiamo pubblicato, confrontalo con l'elenco dei checksum nella [pagina di download](install.md#good-to-know).
Tutto il [codice sorgente](https://github.com/beoArcha/oXyFlow.Solitaire) è pubblico.

### Perché non c'è suono su Linux?

La versione senza installazione non ha suono. Installa invece il pacchetto `.deb` o `.rpm`. Non c'è suono nemmeno su una
connessione remota (SSH).

### Il gioco ha bisogno di internet?

No. Non si connette mai a niente, e non ci sono né pubblicità né account.

## La finestra

### Appare "Terminale troppo piccolo"

Il gioco ha bisogno di 100 colonne e 30 righe. Rendi la finestra più grande, o rimpiccisci il testo con <kbd>Ctrl</kbd>+<kbd>-</kbd> (su
un Mac <kbd>Command</kbd>+<kbd>-</kbd>).

### Vedo quadrati o punti di domanda invece dei segni delle carte

Il carattere del tuo terminale non ha questi segni. In Impostazioni, Schermo, imposta **Simboli** su **ASCII**, o avvia il gioco con
`oxysol --ascii`. Usa solo lettere e segni semplici.

### I colori sembrano sbagliati

In Impostazioni, Schermo, imposta **Profondità colore** su 256 o 16 colori. Il gioco funziona anche con 16 colori. Non l'abbiamo provato in un terminale senza alcun colore.

### Come cambio la lingua?

Clicca sulla bandiera nell'angolo in alto a sinistra del menu principale, o usa Impostazioni. La lingua cambia subito.

## Partite {#deals}

### Come rigioco la stessa partita o la mando a qualcuno?

Ogni partita ha un numero, il **seed**. Premi `c` durante una partita per copiarlo. L'altra persona sceglie **Nuova partita da
seed** nel menu principale, sceglie lo stesso gioco e digita il numero. Così le carte sono le stesse su ogni computer. Se hai
cambiato le regole in Impostazioni, l'altra persona deve cambiarle allo stesso modo.

Per rigiocare una delle tue vecchie partite, scegli **Nuova partita da seed** e poi **Seed giocati**, o trovala in Statistiche.

### Cosa significa "vincibile"?

Il gioco ha trovato un modo per vincere la partita, mossa per mossa. Conosce ogni carta, anche quelle coperte, quindi una
partita vincibile può comunque essere difficile per chi non le vede.

### Come ottengo solo partite vincibili?

Premi `w` nell'elenco dei giochi, o attiva **Solo partite vincibili** in Impostazioni, Gioco. Durante una partita, `w` dice se la partita si poteva vincere dall'inizio e se puoi ancora vincere dal punto in cui sei.

### Perché a volte dice "indecisa"?

Alcune partite sono troppo difficili da controllare in un tempo ragionevole. "Indecisa" significa che la risposta non si conosce, non che la partita è persa. Per La Belle Lucie questo controllo non esiste.

### I suggerimenti barano?

No, a meno che tu non lo permetta. Un suggerimento (`h`) sa solo ciò che puoi vedere. **Conoscenza dei suggerimenti** in
Impostazioni, Gioco gli permette di conoscere ogni carta, o solo le regole. Il tasto `b` mostra una mossa vincente e guarda
sempre le carte coperte.

## I tuoi dati

### Dove sono le mie partite e impostazioni? {#files}

In una cartella sul tuo computer:

- **Windows:** `%APPDATA%\oXyFlow\oXySol\data`
- **Mac:** `~/Library/Application Support/oXyFlow.oXySol`
- **Linux:** `~/.local/share/oxysol`
- **Senza installare, su ogni sistema:** la cartella `data` accanto al gioco

### Come sposto le mie partite su un altro computer?

Chiudi il gioco su entrambi i computer, poi copia tutta la cartella.

### Come elimino le mie statistiche?

Scegli **Cancella cronologia e statistiche** in Impostazioni, Gioco. Una partita non finita viene conservata.
