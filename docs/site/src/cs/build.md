# Sestavení ze zdrojového kódu

Většina lidí tuto stránku nepotřebuje: na [stránce ke stažení](install.md) je hotová hra pro Windows, Mac a Linux. Skripty
a všechny jejich možnosti jsou podrobně popsané v
[`build/README.md`](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/build/README.md).

Sestavujete větev `release`, ve které je poslední commit, jenž prošel úplnou kontrolou na Linuxu, Windows a macOS.

## Instalační skripty (doporučeno)

Skripty ve složce `build/` zkontrolují každou požadovanou závislost, než sestaví a nainstalují `oxysol` do `~/.cargo/bin`
(ve Windows do `%USERPROFILE%\.cargo\bin`):

- `--check` — zkontroluje všechny závislosti, vypíše každou chybějící položku s instalačním příkazem a skončí kódem `1`, pokud něco chybí.
- `--list` — vypíše každou chybějící závislost a instalační příkaz pro váš systém.
- `--install` — nejdřív se zeptá, než nainstaluje chybějící závislosti pomocí vašeho správce balíčků, zkontroluje je znovu
  a sestaví hru jen tehdy, když druhá kontrola projde.
- `--no-audio` — na Linuxu přeskočí kontrolu ALSA/`pkg-config` a sestaví hru s `--no-default-features`.

Bez příznaku režimu se interaktivní terminál zeptá, který režim použít; neinteraktivní spuštění se chová jako `--list`.

**Linux a macOS** (`--check` a `--list` ověřené v CI; `--install` zatím neověřeno):

```sh
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.sh | sh -s -- --list
```

**Windows (PowerShell)** (`--check` a `--list` ověřené ve Windows; `--install` zatím neověřeno):

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.ps1))) --list
```

Nahraďte `--list` za `--install`, aby se nainstalovaly chybějící závislosti a hra se sestavila.

## Ruční kroky

**Potřebujete Rust.** Nainstalujte ho pomocí [rustup](https://rustup.rs). Přesná sada nástrojů je určená v
`rust-toolchain.toml`; rustup ji sám najde a nainstaluje při prvním sestavení, takže nepotřebujete nic dalšího nastavovat.
Sestavení také zkompiluje trochu kódu v C (SQLite), proto potřebujete sadu nástrojů pro C:

- **Windows:** Visual Studio Build Tools (nebo Visual Studio) s úlohou „Vývoj desktopových aplikací v C++“ (anglicky
  „Desktop development with C++“). rustup je nabídne k instalaci.
- **macOS:** nástroje příkazového řádku Xcode: `xcode-select --install`.
- **Linux:** překladač C (`gcc` nebo `cc`), `curl` a `tar`. Pro zvuk navíc `pkg-config` a hlavičky ALSA, například
  `sudo apt install build-essential pkg-config libasound2-dev` v Debianu a Ubuntu. Bez nich sestavte hru s
  `cargo build --release --no-default-features`, což zvuk vynechá.

První sestavení trvá několik minut.

## Windows (PowerShell)

Ověřeno ve Windows 10 19. 11. 2026.

```powershell
curl.exe -L -o oxysol-source.zip https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.zip
Expand-Archive oxysol-source.zip -DestinationPath oxysol-source
cd oxysol-source\oXyFlow.Solitaire-release
cargo build --release
.\target\release\oxysol.exe
```

## Linux

Zatím neověřeno: příkazy jsou sepsané, ale nebyly spuštěny.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## macOS

Zatím neověřeno: příkazy jsou sepsané, ale nebyly spuštěny.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## Kam se program uloží

Sestavení zapíše program do `target/release/oxysol` (ve Windows do `target\release\oxysol.exe`) v rozbalené
složce. Spusťte ho odtud, nebo ho zkopírujte do složky ve svém `PATH`.

## Jiná možnost: cargo install

Pokud chcete, cargo může program stáhnout, sestavit a nainstalovat jedním krokem. Platí stejné požadavky jako výše.

```sh
cargo install --git https://github.com/beoArcha/oXyFlow.Solitaire --branch release --locked oxysol
```

Tím se `oxysol` umístí do složky `bin` nástroje cargo (`~/.cargo/bin`, ve Windows `%USERPROFILE%\.cargo\bin`), kterou rustup
přidá do vašeho `PATH`. Poté spusťte `oxysol`. Ověřeno ve Windows 10 19. 11. 2026; na Linuxu a macOS zatím ověřeno není.

Pro aktualizaci kroky zopakujte: stažený archiv vždy obsahuje nejnovější větev `release`.
