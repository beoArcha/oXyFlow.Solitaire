# Compila dai sorgenti

Quasi nessuno ha bisogno di questa pagina: la [pagina di download](install.md) ha un gioco pronto per
Windows, Mac e Linux. Gli script e le loro opzioni sono descritti in dettaglio in
[`build/README.md`](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/build/README.md).

Compili il branch `release`, che contiene l'ultimo commit che ha passato il controllo completo su Linux, Windows e macOS.

## Con gli script di installazione (consigliato)

Gli script in `build/` controllano ogni dipendenza richiesta prima di compilare e installare `oxysol` in `~/.cargo/bin`
(`%USERPROFILE%\.cargo\bin` su Windows):

- `--check` — controlla tutte le dipendenze, stampa ogni parte mancante con il suo comando di installazione ed esce con il codice `1` se manca qualcosa.
- `--list` — elenca ogni dipendenza mancante e il comando di installazione per il tuo sistema.
- `--install` — chiede prima di installare le dipendenze mancanti tramite il tuo gestore di pacchetti, ricontrolla, e
  compila solo se il secondo controllo passa.
- `--no-audio` — salta il controllo di ALSA/`pkg-config` su Linux e compila con `--no-default-features`.

Senza un flag di modalità, un terminale interattivo chiede quale modalità usare; un'esecuzione non interattiva si
comporta come `--list`.

**Linux e macOS** (`--check` e `--list` verificati in CI; `--install` non ancora verificato):

```sh
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.sh | sh -s -- --list
```

**Windows (PowerShell)** (`--check` e `--list` verificati su Windows; `--install` non ancora verificato):

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.ps1))) --list
```

Sostituisci `--list` con `--install` per installare le dipendenze mancanti e compilare.

## Passaggi manuali

**Rust è richiesto.** Installalo con [rustup](https://rustup.rs). La toolchain esatta è fissata in
`rust-toolchain.toml`; rustup la sceglie da solo e la installa al primo build, quindi non serve altra configurazione.
Il build compila anche un po' di codice C (SQLite), quindi serve una toolchain C:

- **Windows:** i Build Tools di Visual Studio (o Visual Studio) con il workload "Desktop development with C++".
  rustup offre di installarli.
- **macOS:** gli strumenti da riga di comando di Xcode: `xcode-select --install`.
- **Linux:** un compilatore C (`gcc` o `cc`), `curl` e `tar`. Per il suono, anche `pkg-config` e gli header ALSA, per
  esempio `sudo apt install build-essential pkg-config libasound2-dev` su Debian e Ubuntu. Senza di essi, compila con
  `cargo build --release --no-default-features`, che lascia fuori il suono.

Il primo build richiede qualche minuto.

## Windows (PowerShell)

Verificato su Windows 10 il 2026-11-19.

```powershell
curl.exe -L -o oxysol-source.zip https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.zip
Expand-Archive oxysol-source.zip -DestinationPath oxysol-source
cd oxysol-source\oXyFlow.Solitaire-release
cargo build --release
.\target\release\oxysol.exe
```

## Linux

Non ancora verificato: i comandi sono scritti, non eseguiti.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## macOS

Non ancora verificato: i comandi sono scritti, non eseguiti.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## Dove finisce il programma

Il build scrive il programma in `target/release/oxysol` (`target\release\oxysol.exe` su Windows) dentro la cartella
decompattata. Avvialo da lì, o copialo in una cartella del tuo `PATH`.

## Alternativa: cargo install

Se preferisci, cargo può scaricare, compilare e installare il programma in un solo passo. Servono gli stessi requisiti indicati sopra.

```sh
cargo install --git https://github.com/beoArcha/oXyFlow.Solitaire --branch release --locked oxysol
```

Questo mette `oxysol` nella cartella `bin` di cargo (`~/.cargo/bin`, o `%USERPROFILE%\.cargo\bin` su Windows), che
rustup aggiunge al tuo `PATH`. Poi esegui `oxysol`. Verificato su Windows 10 il 2026-11-19; su Linux e macOS non è
ancora verificato.

Per aggiornare, ripeti i passi: il download contiene sempre il branch `release` più nuovo.
