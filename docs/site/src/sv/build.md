# Bygg från källkod

De flesta behöver inte den här sidan: på [nedladdningssidan](install.md) finns ett färdigt spel för Windows, Mac och
Linux. Skripten
och deras alternativ beskrivs utförligt i
[`build/README.md`](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/build/README.md).

Du bygger grenen `release`, som innehåller den senaste committen som klarade hela kontrollen på Linux, Windows och macOS.

## Använd installationsskripten (rekommenderat)

Skripten i `build/` kontrollerar varje nödvändigt beroende innan de bygger och installerar `oxysol` i `~/.cargo/bin`
(`%USERPROFILE%\.cargo\bin` på Windows):

- `--check` — kontrollerar alla beroenden, skriver ut varje saknad del med dess installationskommando och avslutar med kod `1` om något saknas.
- `--list` — listar varje saknat beroende och installationskommandot för ditt system.
- `--install` — frågar innan den installerar saknade beroenden via din pakethanterare, kontrollerar igen och bygger bara om
  den andra kontrollen godkänns.
- `--no-audio` — hoppar över ALSA/`pkg-config`-kontrollen på Linux och bygger med `--no-default-features`.

Utan en lägesflagga frågar en interaktiv terminal vilket läge som ska användas; en icke-interaktiv körning beter sig
som `--list`.

**Linux och macOS** (`--check` och `--list` verifierade i CI; `--install` inte verifierat ännu):

```sh
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.sh | sh -s -- --list
```

**Windows (PowerShell)** (`--check` och `--list` verifierade på Windows; `--install` inte verifierat ännu):

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.ps1))) --list
```

Ersätt `--list` med `--install` för att installera saknade beroenden och bygga.

## Manuella steg

**Rust krävs.** Installera det med [rustup](https://rustup.rs). Den exakta verktygskedjan är låst i
`rust-toolchain.toml`; rustup plockar upp den själv och installerar den vid första bygget, så du behöver ingen annan
installation. Bygget kompilerar också lite C-kod (SQLite), så en C-verktygskedja behövs:

- **Windows:** Visual Studio Build Tools (eller Visual Studio) med arbetsbelastningen ”Desktop development with C++”.
  rustup erbjuder att installera dem.
- **macOS:** Xcode kommandoradsverktyg: `xcode-select --install`.
- **Linux:** en C-kompilator (`gcc` eller `cc`), `curl` och `tar`. För ljud behövs också `pkg-config` och ALSA:s
  headerfiler, till
  exempel `sudo apt install build-essential pkg-config libasound2-dev` på Debian och Ubuntu. Utan dem, bygg med
  `cargo build --release --no-default-features`, då utan ljud.

Första bygget tar några minuter.

## Windows (PowerShell)

Verifierat på Windows 10 den 2026-11-19.

```powershell
curl.exe -L -o oxysol-source.zip https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.zip
Expand-Archive oxysol-source.zip -DestinationPath oxysol-source
cd oxysol-source\oXyFlow.Solitaire-release
cargo build --release
.\target\release\oxysol.exe
```

## Linux

Inte verifierat ännu: kommandona är skrivna, inte körda.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## macOS

Inte verifierat ännu: kommandona är skrivna, inte körda.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## Var programmet hamnar

Bygget skriver programmet till `target/release/oxysol` (`target\release\oxysol.exe` på Windows) inuti den uppackade
mappen. Kör det därifrån, eller kopiera det till en mapp på din `PATH`.

## Alternativ: cargo install

Om du föredrar det kan cargo hämta, bygga och installera programmet i ett steg. Samma krav som ovan gäller.

```sh
cargo install --git https://github.com/beoArcha/oXyFlow.Solitaire --branch release --locked oxysol
```

Det lägger `oxysol` i cargos `bin`-mapp (`~/.cargo/bin`, eller `%USERPROFILE%\.cargo\bin` på Windows), som rustup
lägger till din `PATH`. Kör sedan `oxysol`. Verifierat på Windows 10 den 2026-11-19; på Linux och macOS är det inte
verifierat ännu.

För att uppdatera, upprepa stegen: nedladdningen innehåller alltid den senaste versionen av grenen `release`.
