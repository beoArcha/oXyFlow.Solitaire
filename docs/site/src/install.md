**English** · [Polski](pl/install.md) · [Deutsch](de/install.md) · [Español](es/install.md) · [Français](fr/install.md) · [Italiano](it/install.md) · [Nederlands](nl/install.md) · [Português (Brasil)](pt-br/install.md) · [Українська](uk/install.md)

# Install

## Download a build

The newest build is [{{VERSION}}]({{RELEASE_URL}}) (pre-releases included). Every build is on the
[releases page](https://github.com/beoArcha/oXyFlow.Solitaire/releases).

| System | Archive |
|---|---|
| Windows (x86-64) | `oxysol-<version>-windows-x64-setup.exe`, `oxysol-<version>-x86_64-pc-windows-msvc-portable.zip` |
| Windows (ARM64) | `oxysol-<version>-windows-arm64-setup.exe`, `oxysol-<version>-aarch64-pc-windows-msvc-portable.zip` |
| Linux (x86-64) | `oxysol_<version>_amd64.deb`, `oxysol-<version>-1.x86_64.rpm`, `oxysol-<version>-x86_64-unknown-linux-musl-portable.tar.gz` |
| Linux (ARM64) | `oxysol_<version>_arm64.deb`, `oxysol-<version>-1.aarch64.rpm`, `oxysol-<version>-aarch64-unknown-linux-musl-portable.tar.gz` |
| macOS (Apple silicon) | `oxysol-<version>-macos-arm64.pkg`, `oxysol-<version>-aarch64-apple-darwin-portable.tar.gz` |

Unpack the archive and run `oxysol` (`oxysol.exe` on Windows) in a terminal. The archives named `-portable` keep
the game's files in a `data` folder next to the program. On Linux, the `.deb` and `.rpm` packages include ALSA sound (Ubuntu 22.04+, Debian 12+, Fedora 44+); the static `-portable.tar.gz` archives have no sound. `SHA256SUMS` on the release
page lets you check a download. On macOS, the `.pkg` is unsigned, so Gatekeeper blocks it on double-click ("cannot be opened because Apple cannot check it for malicious software"); right-click the file and choose Open, or allow it in System Settings › Privacy & Security.

Every archive also holds a `fonts` folder with the oXySol Mono card font and its license. The game runs without it;
the [Card font](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/docs/wiki/card-font.md) page of the wiki
(English) says how to install and turn it on.

## Build from source

You build the `release` branch, which holds the last commit that passed the full check on Linux, Windows and macOS.

### Using the install scripts (recommended)

The scripts in `build/` check every required dependency before building and installing `oxysol` into `~/.cargo/bin`
(`%USERPROFILE%\.cargo\bin` on Windows):

- `--check` — stops at the first missing dependency with a non-zero exit code.
- `--list` — lists every missing dependency and the install command for your system.
- `--install` — asks before installing missing dependencies via your package manager, re-checks, and builds only if
  the second check passes.
- `--no-audio` — skips the ALSA/`pkg-config` check on Linux and builds with `--no-default-features`.

Without a mode flag, an interactive terminal asks which mode to use; a non-interactive run behaves like `--list`.

**Linux and macOS** (`--check` and `--list` verified in CI; `--install` not verified yet):

```sh
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/main/build/install.sh | sh -s -- --list
```

**Windows (PowerShell)** (`--check` and `--list` verified on Windows; `--install` not verified yet):

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/main/build/install.ps1))) --list
```

Replace `--list` with `--install` to install missing dependencies and build.

### Manual steps

**Rust is required.** Install it with [rustup](https://rustup.rs). The exact toolchain is pinned in
`rust-toolchain.toml`; rustup picks it up by itself and installs it on the first build, so you need no other setup.
The build also compiles a little C code (SQLite), so a C toolchain is needed:

- **Windows:** the Visual Studio Build Tools (or Visual Studio) with the "Desktop development with C++" workload.
  rustup offers to install them.
- **macOS:** the Xcode command line tools: `xcode-select --install`.
- **Linux:** a C compiler (`gcc` or `cc`), `curl` and `tar`. For sound, `pkg-config` and the ALSA headers too, for example
  `sudo apt install build-essential pkg-config libasound2-dev` on Debian and Ubuntu. Without them, build with
  `cargo build --release --no-default-features`, which leaves the sound out.

The first build takes a few minutes.

### Windows (PowerShell)

Verified on Windows 10 on 2026-11-19.

```powershell
curl.exe -L -o oxysol-source.zip https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.zip
Expand-Archive oxysol-source.zip -DestinationPath oxysol-source
cd oxysol-source\oXyFlow.Solitaire-release
cargo build --release
.\target\release\oxysol.exe
```

### Linux

Not verified yet: the commands are written, not run.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

### macOS

Not verified yet: the commands are written, not run.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

### Where the program ends up

The build writes the program to `target/release/oxysol` (`target\release\oxysol.exe` on Windows) inside the unpacked
folder. Run it from there, or copy it to a folder on your `PATH`.

### Alternative: cargo install

If you prefer, cargo can fetch, build and install the program in one step. It needs the same requirements as above.

```sh
cargo install --git https://github.com/beoArcha/oXyFlow.Solitaire --branch release --locked oxysol
```

This puts `oxysol` in cargo's `bin` folder (`~/.cargo/bin`, or `%USERPROFILE%\.cargo\bin` on Windows), which rustup
adds to your `PATH`. Then run `oxysol`. Verified on Windows 10 on 2026-11-19; on Linux and macOS it is not verified yet.

To update, repeat the steps: the download always holds the newest `release` branch.
