# Zbuduj ze źródeł

Większość osób nie potrzebuje tej strony: na [stronie pobierania](install.md) jest gotowa gra dla Windows, Maca
i Linuksa. Skrypty i wszystkie ich opcje opisano w pełni w
[`build/README.md`](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/build/README.md).

Budujesz gałąź `release`, czyli ostatni commit, który przeszedł pełne sprawdzenie w systemach Linux, Windows i macOS.

## Skrypty instalacyjne (zalecane)

Skrypty w katalogu `build/` sprawdzają każdą wymaganą zależność, zanim zbudują i zainstalują `oxysol`
w `~/.cargo/bin` (`%USERPROFILE%\.cargo\bin` w systemie Windows):

- `--check` — sprawdza wszystkie zależności, wypisuje każdy brakujący element wraz z jego poleceniem instalacji i kończy się kodem `1`, jeśli czegoś brakuje.
- `--list` — wypisuje wszystkie brakujące zależności i polecenie instalacji dla Twojego systemu.
- `--install` — pyta przed instalacją brakujących zależności przez menedżer pakietów, sprawdza ponownie i
  buduje tylko wtedy, gdy drugie sprawdzenie przejdzie.
- `--no-audio` — pomija sprawdzanie ALSA i `pkg-config` w systemie Linux i buduje z `--no-default-features`.

Bez flagi trybu interaktywny terminal pyta, którego trybu użyć; uruchomienie nieinteraktywne działa jak `--list`.

**Linux i macOS** (tryby `--check` i `--list` sprawdzone w CI; tryb `--install` jeszcze niesprawdzony):

```sh
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.sh | sh -s -- --list
```

**Windows (PowerShell)** (tryby `--check` i `--list` sprawdzone w systemie Windows; tryb `--install` jeszcze
niesprawdzony):

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.ps1))) --list
```

Zamień `--list` na `--install`, aby zainstalować brakujące zależności i zbudować grę.

## Ręczne kroki

**Potrzebny jest Rust.** Zainstaluj go przez [rustup](https://rustup.rs). Dokładna wersja narzędzi jest zapisana w `rust-toolchain.toml`; rustup sam ją znajdzie i zainstaluje przy pierwszej kompilacji, więc nic więcej nie trzeba ustawiać. Kompilacja buduje też trochę kodu w C (SQLite), więc potrzebny jest kompilator C:

- **Windows:** Visual Studio Build Tools (albo Visual Studio) z pakietem „Programowanie aplikacji klasycznych w języku
  C++” (ang. „Desktop development with C++”). rustup proponuje ich instalację.
- **macOS:** narzędzia wiersza poleceń Xcode: `xcode-select --install`.
- **Linux:** kompilator C (`gcc` lub `cc`), `curl` i `tar`. Do dźwięku potrzebne są też `pkg-config` i nagłówki ALSA, na
  przykład `sudo apt install build-essential pkg-config libasound2-dev` w Debianie i Ubuntu. Bez nich zbuduj program
  poleceniem `cargo build --release --no-default-features`, które pomija dźwięk.

Pierwsza kompilacja trwa kilka minut.

## Windows (PowerShell)

Sprawdzone w systemie Windows 10 dnia 2026-11-19.

```powershell
curl.exe -L -o oxysol-source.zip https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.zip
Expand-Archive oxysol-source.zip -DestinationPath oxysol-source
cd oxysol-source\oXyFlow.Solitaire-release
cargo build --release
.\target\release\oxysol.exe
```

## Linux

Jeszcze niesprawdzone: polecenia są napisane, ale nie uruchomione.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## macOS

Jeszcze niesprawdzone: polecenia są napisane, ale nie uruchomione.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## Gdzie trafia program

Kompilacja zapisuje program w `target/release/oxysol` (w systemie Windows `target\release\oxysol.exe`) w środku
rozpakowanego folderu. Uruchom go stamtąd albo skopiuj do folderu z listy `PATH`.

## Alternatywa: cargo install

Jeśli wolisz, cargo może pobrać, zbudować i zainstalować program jednym krokiem. Potrzebuje tych samych wymagań co
wyżej.

```sh
cargo install --git https://github.com/beoArcha/oXyFlow.Solitaire --branch release --locked oxysol
```

Polecenie umieszcza `oxysol` w folderze `bin` cargo (`~/.cargo/bin`, a w systemie Windows
`%USERPROFILE%\.cargo\bin`), który rustup dodaje do `PATH`. Potem uruchom `oxysol`. Sprawdzone w systemie Windows 10
dnia 2026-11-19; w systemach Linux i macOS jeszcze niesprawdzone.

Aby zaktualizować, powtórz kroki: pobrane archiwum zawsze zawiera najnowszą gałąź `release`.
