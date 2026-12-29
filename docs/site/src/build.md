# Build from source

Most people do not need this page: the [download page](install.md) has a ready game for Windows, Mac and Linux. The scripts
and their options are described in full in
[`build/README.md`](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/build/README.md).

You build the `release` branch, which holds the last commit that passed the full check on Linux, Windows and macOS.

## Using the install scripts (recommended)

The scripts in `build/` check every required dependency before building and installing `oxysol` into `~/.cargo/bin`
(`%USERPROFILE%\.cargo\bin` on Windows):

- `--check` — checks every dependency, prints every missing part with its install command, and exits with code `1` if anything is missing.
- `--list` — lists every missing dependency and the install command for your system.
- `--install` — asks before installing missing dependencies via your package manager, re-checks, and builds only if
  the second check passes.
- `--no-audio` — skips the ALSA/`pkg-config` check on Linux and builds with `--no-default-features`.

Without a mode flag, an interactive terminal asks which mode to use; a non-interactive run behaves like `--list`.

**Linux and macOS** (`--check` and `--list` verified in CI; `--install` not verified yet):

```sh
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.sh | sh -s -- --list
```

**Windows (PowerShell)** (`--check` and `--list` verified on Windows; `--install` not verified yet):

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.ps1))) --list
```

Replace `--list` with `--install` to install missing dependencies and build.

## Manual steps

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

## Windows (PowerShell)

Verified on Windows 10 on 2026-11-19.

```powershell
curl.exe -L -o oxysol-source.zip https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.zip
Expand-Archive oxysol-source.zip -DestinationPath oxysol-source
cd oxysol-source\oXyFlow.Solitaire-release
cargo build --release
.\target\release\oxysol.exe
```

## Linux

Not verified yet: the commands are written, not run.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## macOS

Not verified yet: the commands are written, not run.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## Where the program ends up

The build writes the program to `target/release/oxysol` (`target\release\oxysol.exe` on Windows) inside the unpacked
folder. Run it from there, or copy it to a folder on your `PATH`.

## Alternative: cargo install

If you prefer, cargo can fetch, build and install the program in one step. It needs the same requirements as above.

```sh
cargo install --git https://github.com/beoArcha/oXyFlow.Solitaire --branch release --locked oxysol
```

This puts `oxysol` in cargo's `bin` folder (`~/.cargo/bin`, or `%USERPROFILE%\.cargo\bin` on Windows), which rustup
adds to your `PATH`. Then run `oxysol`. Verified on Windows 10 on 2026-11-19; on Linux and macOS it is not verified yet.

To update, repeat the steps: the download always holds the newest `release` branch.
