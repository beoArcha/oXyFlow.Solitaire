# Bouwen vanuit de broncode

De meeste mensen hebben deze pagina niet nodig: op de [downloadpagina](install.md) staat een kant-en-klaar spel voor
Windows, Mac en Linux. De scripts en hun opties staan volledig beschreven in
[`build/README.md`](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/build/README.md).

Je bouwt de branch `release`, met de laatste commit die de volledige controle op Linux, Windows en macOS heeft
doorstaan.

## Met de installatiescripts (aanbevolen)

De scripts in `build/` controleren elke vereiste afhankelijkheid voordat ze bouwen en `oxysol` installeren in `~/.cargo/bin`
(`%USERPROFILE%\.cargo\bin` op Windows):

- `--check` — controleert alle afhankelijkheden, toont elk ontbrekend onderdeel met het bijbehorende installatiecommando en eindigt met code `1` als er iets ontbreekt.
- `--list` — somt elke ontbrekende afhankelijkheid op, met het installatiecommando voor jouw systeem.
- `--install` — vraagt voordat ontbrekende afhankelijkheden via je pakketbeheerder worden geïnstalleerd, controleert
  opnieuw en bouwt alleen als
  de tweede controle slaagt.
- `--no-audio` — slaat de ALSA/`pkg-config`-controle op Linux over en bouwt met `--no-default-features`.

Zonder modusvlag vraagt een interactieve terminal welke modus je wilt; een niet-interactieve run gedraagt zich als `--list`.

**Linux en macOS** (`--check` en `--list` gecontroleerd in CI; `--install` nog niet gecontroleerd):

```sh
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.sh | sh -s -- --list
```

**Windows (PowerShell)** (`--check` en `--list` gecontroleerd op Windows; `--install` nog niet gecontroleerd):

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.ps1))) --list
```

Vervang `--list` door `--install` om ontbrekende afhankelijkheden te installeren en te bouwen.

## Handmatige stappen

**Rust is nodig.** Installeer het met [rustup](https://rustup.rs). De exacte toolchain staat vast in
`rust-toolchain.toml`; rustup pakt die zelf op en installeert hem bij de eerste build, dus verder hoef je niets in te
stellen. De build compileert ook een beetje C-code (SQLite), dus je hebt een C-toolchain nodig:

- **Windows:** de Visual Studio Build Tools (of Visual Studio) met de workload „Desktopontwikkeling met C++”.
  rustup biedt aan ze te installeren.
- **macOS:** de Xcode-opdrachtregeltools: `xcode-select --install`.
- **Linux:** een C-compiler (`gcc` of `cc`), `curl` en `tar`. Voor geluid ook `pkg-config` en de ALSA-headers, bijvoorbeeld
  `sudo apt install build-essential pkg-config libasound2-dev` op Debian en Ubuntu. Zonder die bouw je met
  `cargo build --release --no-default-features`, dan zonder geluid.

De eerste build duurt een paar minuten.

## Windows (PowerShell)

Gecontroleerd op Windows 10 op 19-11-2026.

```powershell
curl.exe -L -o oxysol-source.zip https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.zip
Expand-Archive oxysol-source.zip -DestinationPath oxysol-source
cd oxysol-source\oXyFlow.Solitaire-release
cargo build --release
.\target\release\oxysol.exe
```

## Linux

Nog niet gecontroleerd: de opdrachten zijn opgeschreven, niet uitgevoerd.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## macOS

Nog niet gecontroleerd: de opdrachten zijn opgeschreven, niet uitgevoerd.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## Waar het programma terechtkomt

De build schrijft het programma naar `target/release/oxysol` (`target\release\oxysol.exe` op Windows) in de uitgepakte
map. Start het vanaf daar, of kopieer het naar een map op je `PATH`.

## Alternatief: cargo install

Als je dat liever hebt, kan cargo het programma in één stap ophalen, bouwen en installeren. Het heeft dezelfde
vereisten als hierboven.

```sh
cargo install --git https://github.com/beoArcha/oXyFlow.Solitaire --branch release --locked oxysol
```

Dit zet `oxysol` in de `bin`-map van cargo (`~/.cargo/bin`, of `%USERPROFILE%\.cargo\bin` op Windows), die rustup
aan je `PATH` toevoegt. Start daarna `oxysol`. Gecontroleerd op Windows 10 op 19-11-2026; op Linux en macOS nog niet.

Om bij te werken herhaal je de stappen: de download bevat altijd de nieuwste stand van de branch `release`.
