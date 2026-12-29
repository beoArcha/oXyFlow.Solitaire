# Compilare din codul sursă

Majoritatea oamenilor nu au nevoie de această pagină: pe [pagina de descărcare](install.md) există un joc gata făcut pentru
Windows, Mac și Linux. Scripturile și opțiunile lor sunt descrise în detaliu în
[`build/README.md`](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/build/README.md).

Compilezi ramura `release`, care conține ultimul commit ce a trecut de verificarea completă pe Linux, Windows și macOS.

## Folosind scripturile de instalare (recomandat)

Scripturile din `build/` verifică fiecare dependență necesară înainte de a compila și de a instala `oxysol` în
`~/.cargo/bin` (`%USERPROFILE%\.cargo\bin` pe Windows):

- `--check` — verifică toate dependențele, afișează fiecare parte lipsă cu comanda ei de instalare și se încheie cu codul `1` dacă lipsește ceva.
- `--list` — afișează fiecare dependență lipsă și comanda de instalare pentru sistemul tău.
- `--install` — cere confirmarea înainte de a instala dependențele lipsă prin managerul tău de pachete, verifică din
  nou și compilează doar dacă a doua verificare trece.
- `--no-audio` — sare peste verificarea ALSA/`pkg-config` pe Linux și compilează cu `--no-default-features`.

Fără o opțiune de mod, un terminal interactiv întreabă ce mod să folosească; o rulare neinteractivă se comportă ca `--list`.

**Linux și macOS** (`--check` și `--list` verificate în CI; `--install` încă neconfirmat):

```sh
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.sh | sh -s -- --list
```

**Windows (PowerShell)** (`--check` și `--list` verificate pe Windows; `--install` încă neconfirmat):

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.ps1))) --list
```

Înlocuiește `--list` cu `--install` ca să instalezi dependențele lipsă și să compilezi.

## Pași manuali

**Ai nevoie de Rust.** Instalează-l cu [rustup](https://rustup.rs). Versiunea exactă a setului de instrumente este
stabilită în
`rust-toolchain.toml`; rustup o preia singur și o instalează la prima compilare, așa că nu trebuie să configurezi
nimic altceva.
Compilarea folosește și puțin cod C (SQLite), deci ai nevoie și de un set de instrumente C:

- **Windows:** Visual Studio Build Tools (sau Visual Studio) cu componenta „Desktop development with C++” (dezvoltare
  pentru desktop cu C++). rustup oferă să le instaleze.
- **macOS:** instrumentele de linie de comandă Xcode: `xcode-select --install`.
- **Linux:** un compilator C (`gcc` sau `cc`), `curl` și `tar`. Pentru sunet ai nevoie și de `pkg-config` și de fișierele
  header ALSA, de exemplu `sudo apt install build-essential pkg-config libasound2-dev` pe Debian și Ubuntu. Fără ele,
  compilează cu `cargo build --release --no-default-features`, dar fără sunet.

Prima compilare durează câteva minute.

## Windows (PowerShell)

Verificat pe Windows 10 la 19.11.2026.

```powershell
curl.exe -L -o oxysol-source.zip https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.zip
Expand-Archive oxysol-source.zip -DestinationPath oxysol-source
cd oxysol-source\oXyFlow.Solitaire-release
cargo build --release
.\target\release\oxysol.exe
```

## Linux

Încă neconfirmat: comenzile sunt scrise, dar nu au fost rulate.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## macOS

Încă neconfirmat: comenzile sunt scrise, dar nu au fost rulate.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## Unde ajunge programul

Compilarea scrie programul în `target/release/oxysol` (`target\release\oxysol.exe` pe Windows), în interiorul folderului
dezarhivat. Rulează-l de acolo sau copiază-l într-un folder din `PATH`.

## Alternativă: cargo install

Dacă preferi, cargo poate descărca, compila și instala programul într-un singur pas. Cerințele sunt aceleași ca mai sus.

```sh
cargo install --git https://github.com/beoArcha/oXyFlow.Solitaire --branch release --locked oxysol
```

Aceasta pune `oxysol` în folderul `bin` al cargo (`~/.cargo/bin`, sau `%USERPROFILE%\.cargo\bin` pe Windows), pe care rustup
îl adaugă în `PATH`. Apoi rulează `oxysol`. Verificat pe Windows 10 la 19.11.2026; pe Linux și macOS încă neconfirmat.

Pentru a actualiza, repetă pașii: descărcarea conține întotdeauna cea mai nouă ramură `release`.
