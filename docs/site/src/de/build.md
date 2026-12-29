# Aus dem Quellcode bauen

Die meisten brauchen diese Seite nicht: Die [Download-Seite](install.md) hat ein fertiges Spiel für Windows,
Mac und Linux. Die Skripte und ihre Optionen sind vollständig in
[`build/README.md`](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/build/README.md) beschrieben.

Du baust den Branch `release`. Er enthält den letzten Commit, der die vollständige Prüfung unter Linux, Windows und
macOS bestanden hat.

## Mit den Installationsskripten (empfohlen)

Die Skripte in `build/` prüfen jede benötigte Abhängigkeit, bevor sie `oxysol` bauen und nach `~/.cargo/bin`
(`%USERPROFILE%\.cargo\bin` unter Windows) installieren:

- `--check` — prüft alle Abhängigkeiten, gibt alle fehlenden Teile mit ihrem Installationsbefehl aus und endet mit Code `1`, wenn etwas fehlt.
- `--list` — listet alle fehlenden Abhängigkeiten und den Installationsbefehl für dein System auf.
- `--install` — fragt vor der Installation fehlender Abhängigkeiten über deinen Paketmanager nach, prüft erneut und
  baut nur, wenn die zweite Prüfung besteht.
- `--no-audio` — überspringt unter Linux die Prüfung von ALSA/`pkg-config` und baut mit `--no-default-features`.

Ohne Modus-Flag fragt ein interaktives Terminal, welcher Modus verwendet werden soll; ein nicht interaktiver Lauf
verhält sich wie `--list`.

**Linux und macOS** (`--check` und `--list` in der CI geprüft; `--install` noch nicht geprüft):

```sh
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.sh | sh -s -- --list
```

**Windows (PowerShell)** (`--check` und `--list` unter Windows geprüft; `--install` noch nicht geprüft):

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.ps1))) --list
```

Ersetze `--list` durch `--install`, um fehlende Abhängigkeiten zu installieren und zu bauen.

## Manuelle Schritte

**Rust wird benötigt.** Installiere es mit [rustup](https://rustup.rs). Die genaue Toolchain ist in
`rust-toolchain.toml` festgelegt; rustup erkennt sie von selbst und installiert sie beim ersten Build, du brauchst
also keine weitere Einrichtung. Der Build kompiliert auch etwas C-Code (SQLite), daher wird eine C-Toolchain
benötigt:

- **Windows:** die Visual Studio Build Tools (oder Visual Studio) mit der Arbeitsauslastung „Desktopentwicklung mit
  C++“ („Desktop development with C++“). rustup bietet an, sie zu installieren.
- **macOS:** die Xcode-Befehlszeilentools: `xcode-select --install`.
- **Linux:** ein C-Compiler (`gcc` oder `cc`), `curl` und `tar`. Für Ton zusätzlich `pkg-config` und die ALSA-Header,
  zum Beispiel `sudo apt install build-essential pkg-config libasound2-dev` unter Debian und Ubuntu. Ohne sie baust du
  mit `cargo build --release --no-default-features`, dann ohne Ton.

Der erste Build dauert ein paar Minuten.

## Windows (PowerShell)

Geprüft unter Windows 10 am 19.11.2026.

```powershell
curl.exe -L -o oxysol-source.zip https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.zip
Expand-Archive oxysol-source.zip -DestinationPath oxysol-source
cd oxysol-source\oXyFlow.Solitaire-release
cargo build --release
.\target\release\oxysol.exe
```

## Linux

Noch nicht geprüft: Die Befehle sind aufgeschrieben, aber nicht ausgeführt.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## macOS

Noch nicht geprüft: Die Befehle sind aufgeschrieben, aber nicht ausgeführt.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## Wo das Programm landet

Der Build schreibt das Programm nach `target/release/oxysol` (unter Windows `target\release\oxysol.exe`) in den
entpackten Ordner. Starte es dort oder kopiere es in einen Ordner in deinem `PATH`.

## Alternative: cargo install

Wenn du magst, kann cargo das Programm in einem Schritt holen, bauen und installieren. Es braucht dieselben
Voraussetzungen wie oben.

```sh
cargo install --git https://github.com/beoArcha/oXyFlow.Solitaire --branch release --locked oxysol
```

Damit landet `oxysol` im `bin`-Ordner von cargo (`~/.cargo/bin`, unter Windows `%USERPROFILE%\.cargo\bin`), den
rustup zu deinem `PATH` hinzufügt. Starte dann `oxysol`. Geprüft unter Windows 10 am 19.11.2026; unter Linux und macOS
noch nicht geprüft.

Zum Aktualisieren wiederholst du die Schritte: Der Download enthält immer den neuesten Stand des Branches `release`.
