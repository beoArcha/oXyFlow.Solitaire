[English](../install.md) · **Polski** · [Deutsch](../de/install.md) · [Español](../es/install.md) · [Français](../fr/install.md) · [Italiano](../it/install.md) · [Nederlands](../nl/install.md) · [Português (Brasil)](../pt-br/install.md) · [Українська](../uk/install.md)

# Instalacja

## Pobierz gotową wersję

Najnowsza wersja to [{{VERSION}}]({{RELEASE_URL}}) (łącznie z przedpremierowymi). Wszystkie wersje są na
[stronie wydań](https://github.com/beoArcha/oXyFlow.Solitaire/releases).

| System | Archiwum |
|---|---|
| Windows (x86-64) | `oxysol-<version>-windows-x64-setup.exe`, `oxysol-<version>-x86_64-pc-windows-msvc-portable.zip` |
| Windows (ARM64) | `oxysol-<version>-windows-arm64-setup.exe`, `oxysol-<version>-aarch64-pc-windows-msvc-portable.zip` |
| Linux (x86-64) | `oxysol_<version>_amd64.deb`, `oxysol-<version>-1.x86_64.rpm`, `oxysol-<version>-x86_64-unknown-linux-musl-portable.tar.gz` |
| Linux (ARM64) | `oxysol_<version>_arm64.deb`, `oxysol-<version>-1.aarch64.rpm`, `oxysol-<version>-aarch64-unknown-linux-musl-portable.tar.gz` |
| macOS (Apple silicon) | `oxysol-<version>-macos-arm64.pkg`, `oxysol-<version>-aarch64-apple-darwin-portable.tar.gz` |

Rozpakuj archiwum i uruchom `oxysol` (w systemie Windows `oxysol.exe`) w terminalu. Archiwa z dopiskiem `-portable`
trzymają pliki gry w folderze `data` obok programu. Na Linuksie pakiety `.deb` i `.rpm` mają dźwięk ALSA (Ubuntu 22.04+, Debian 12+, Fedora 44+); statyczne archiwa `-portable.tar.gz` nie mają dźwięku. Plik `SHA256SUMS` na stronie
wydania pozwala sprawdzić pobrany plik. W systemie macOS plik `.pkg` nie jest podpisany i Gatekeeper blokuje go przy dwukrotnym kliknięciu; kliknij prawym przyciskiem › Otwórz albo zezwól w Ustawieniach systemowych › Prywatność i ochrona.

Każde archiwum zawiera też folder `fonts` z czcionką kart oXySol Mono i jej licencją. Gra działa bez niej;
strona wiki [Card font](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/docs/wiki/card-font.md)
(po angielsku) mówi, jak ją zainstalować i włączyć.

## Zbuduj ze źródeł

Budujesz gałąź `release`, czyli ostatni commit, który przeszedł pełną kontrolę w systemach Linux, Windows i macOS.

### Przez skrypt instalacyjny (zalecane)

Skrypty w katalogu `build/` najpierw sprawdzają wszystkie wymagane zależności, a dopiero potem budują i instalują
`oxysol` w `~/.cargo/bin` (`%USERPROFILE%\.cargo\bin` w systemie Windows):

- `--check` — zatrzymuje się przy pierwszej brakującej zależności z niezerowym kodem wyjścia.
- `--list` — wypisuje wszystkie brakujące zależności wraz z dokładnym poleceniem instalacji dla tego systemu.
- `--install` — pyta o zgodę przed instalacją brakujących zależności przez menedżer pakietów, sprawdza ponownie i
  buduje dopiero wtedy, gdy drugie sprawdzenie przejdzie.
- `--no-audio` — pomija sprawdzanie ALSA i `pkg-config` w systemie Linux i buduje z `--no-default-features`.

Bez flagi trybu interaktywny terminal pyta, którego trybu użyć; uruchomienie nieinteraktywne działa jak `--list`.

**Linux i macOS** (tryby `--check` i `--list` sprawdzone w CI; `--install` jeszcze niesprawdzone):

```sh
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/main/build/install.sh | sh -s -- --list
```

**Windows (PowerShell)** (tryby `--check` i `--list` sprawdzone w systemie Windows; `--install` jeszcze niesprawdzone):

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/main/build/install.ps1))) --list
```

Zamień `--list` na `--install`, aby zainstalować brakujące zależności i zbudować grę.

### Ręcznie

**Potrzebny jest Rust.** Zainstaluj go przez [rustup](https://rustup.rs). Dokładna wersja narzędzi jest przypięta w
pliku `rust-toolchain.toml`; rustup sam ją znajdzie i zainstaluje przy pierwszej kompilacji, więc nic więcej nie
trzeba ustawiać. Kompilacja buduje też odrobinę kodu w C (SQLite), więc potrzebny jest kompilator C:

- **Windows:** Visual Studio Build Tools (lub Visual Studio) z pakietem „Programowanie aplikacji klasycznych w
  języku C++” (ang. „Desktop development with C++”). rustup proponuje ich instalację.
- **macOS:** narzędzia wiersza poleceń Xcode: `xcode-select --install`.
- **Linux:** kompilator C (`gcc` lub `cc`), `curl` i `tar`. Dla dźwięku także `pkg-config` i nagłówki ALSA, na przykład
  `sudo apt install build-essential pkg-config libasound2-dev` w Debianie i Ubuntu. Bez nich zbuduj program poleceniem
  `cargo build --release --no-default-features`, które pomija dźwięk.

Pierwsza kompilacja trwa kilka minut.

### Windows (PowerShell)

Sprawdzone w systemie Windows 10 dnia 2026-11-19.

```powershell
curl.exe -L -o oxysol-source.zip https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.zip
Expand-Archive oxysol-source.zip -DestinationPath oxysol-source
cd oxysol-source\oXyFlow.Solitaire-release
cargo build --release
.\target\release\oxysol.exe
```

### Linux

Jeszcze niesprawdzone: polecenia są napisane, ale nie uruchomione.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

### macOS

Jeszcze niesprawdzone: polecenia są napisane, ale nie uruchomione.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

### Gdzie ląduje program

Kompilacja zapisuje program w `target/release/oxysol` (w systemie Windows `target\release\oxysol.exe`) wewnątrz
rozpakowanego folderu. Uruchom go stamtąd albo skopiuj do folderu z listy `PATH`.

### Inaczej: cargo install

Jeśli wolisz, cargo może pobrać, zbudować i zainstalować program jednym poleceniem. Obowiązują te same wymagania
co wyżej.

```sh
cargo install --git https://github.com/beoArcha/oXyFlow.Solitaire --branch release --locked oxysol
```

Polecenie umieszcza `oxysol` w folderze `bin` cargo (`~/.cargo/bin`, a w systemie Windows
`%USERPROFILE%\.cargo\bin`), który rustup dodaje do `PATH`. Potem uruchom `oxysol`. Sprawdzone w systemie
Windows 10 dnia 2026-11-19; w systemach Linux i macOS jeszcze niesprawdzone.

Aby zaktualizować, powtórz kroki: pobrane archiwum zawsze zawiera najnowszą gałąź `release`.
