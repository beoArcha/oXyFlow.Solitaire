# Building oXySol from source

If you only want to play oXySol, download the ready-made installer or portable archive from the GitHub Releases page. You only need these scripts if:

- there is no release for your computer (for example Intel Mac, 32-bit Windows, or FreeBSD),
- you want to check that your computer can build oXySol before compiling, or
- you are developing oXySol or building release packages.

## Which script should I use?

| What you want to do | Linux / macOS / FreeBSD | Windows (PowerShell) |
|---|---|---|
| Check your computer, install missing tools, and install `oxysol` for yourself | [`install.sh`](install.sh) | [`install.ps1`](install.ps1) |
| Create a self-contained portable archive (`.tar.gz` or `.zip`) | [`portable.sh`](portable.sh) | [`portable.ps1`](portable.ps1) |
| Build developer tools (`oxysol-mcp` and `dev-bridge`) without installing | [`build-dev.sh`](build-dev.sh) | [`build-dev.ps1`](build-dev.ps1) |
| Build release installers/packages (maintainers) | [`linux-package.sh`](linux-package.sh), [`macos-package.sh`](macos-package.sh) | [`windows-installer.ps1`](windows-installer.ps1) |

## Quick start (for beginners)

Open a terminal and run the check command for your system. Nothing is installed yet — it only looks at what you have and tells you what is missing.

**Linux, macOS, or FreeBSD:**

```sh
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.sh | sh -s -- --list
```

**Windows (PowerShell):**

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.ps1))) --list
```

If you already downloaded this repository, run `sh build/install.sh --check` or `.\build\install.ps1 --check` instead.

### Modes and options

- `--list` — shows every missing tool (Rust version, Rust target, C compiler/linker, `musl-gcc`, `pkg-config`, ALSA headers) and the exact command to install it, then exits with code `0`.
- `--check` — performs the same full check, prints every missing part with its install command, and exits with code `1` if anything is missing.
- `--install` — lists anything missing, asks before installing it with your system package manager (`apt`, `dnf`, `pacman`, `zypper`, `pkg`, Xcode CLT/Homebrew, or `winget`), checks again, and then compiles and installs `oxysol`.
- `--target <triple>` — checks a specific Rust target instead of your computer's default target (for example `--target x86_64-unknown-linux-musl` or `-Target i686-pc-windows-msvc`).
- `--no-audio` — skips ALSA/`pkg-config` checks on Linux and builds without sound (`--no-default-features`).

Without a mode flag, an interactive terminal asks which mode to run; a non-interactive run behaves like `--list`.

### What the check prints

When everything is ready:

```text
All build dependencies are present (Rust 1.99.1, target x86_64-pc-windows-msvc).
```

When something is missing (example on Ubuntu without ALSA headers and with a Rust version that is too old):

```text
Missing build dependencies:
  - pkg-config
  - ALSA development headers (alsa.pc)
  - Rust 1.99.1 or newer (found 1.98.0)

Install commands:
  sudo apt-get update && sudo apt-get install -y pkg-config libasound2-dev
  rustup toolchain install 1.99.1 && rustup default 1.99.1

Alternative without sound: re-run with --no-audio (builds with --no-default-features).
```

## How long it takes and where the result goes

- **First build:** roughly 5–15 minutes depending on your processor and internet speed (downloading dependencies and compiling Rust crates from scratch). Subsequent builds are much faster because Cargo caches compiled crates.
- **`install.sh` / `install.ps1 --install`:** installs the program into `~/.cargo/bin/oxysol` (`%USERPROFILE%\.cargo\bin\oxysol.exe` on Windows).
- **`portable.sh` / `portable.ps1`:** writes the archive into `dist/` (override with `--out-dir` / `-OutDir`), containing the binary, `README.md`, `LICENSE`, `THIRD-PARTY-LICENSES.md`, `oxysol.portable`, and the `fonts/` folder.
- **`build-dev.sh` / `build-dev.ps1`:** writes developer binaries into `target/mcp-server/` and `target/mcp/` and installs nothing outside the checkout.

## All eight targets

oXySol ships official releases for five platforms (seven Rust target triples, because Linux ships both sound-enabled glibc packages and static sound-free musl portable archives). The other three targets are not released, but can be built with the portable scripts.

| Target platform | Rust target triple | Released? | Sound? | How to build | CI testing status |
|---|---|---|---|---|---|
| Windows x86-64 | `x86_64-pc-windows-msvc` | Yes (`.exe` installer + `-portable.zip`) | Yes | `build/windows-installer.ps1` or `build/portable.ps1` on Windows | Built, installed, upgraded, uninstalled, and data survival checked on `windows-latest` |
| Windows ARM64 | `aarch64-pc-windows-msvc` | Yes (`.exe` installer + `-portable.zip`) | Yes | `build/windows-installer.ps1` or `build/portable.ps1` on Windows | Built, installed, upgraded, uninstalled, and data survival checked on `windows-11-arm` |
| Windows 32-bit x86 | `i686-pc-windows-msvc` | No | Yes | `build/portable.ps1 -Target i686-pc-windows-msvc` on Windows | Not built in CI: the script is the only way, and nobody here has tested it on that system |
| Linux x86-64 | `x86_64-unknown-linux-gnu` (`.deb`/`.rpm`), `x86_64-unknown-linux-musl` (static portable) | Yes (`.deb`, `.rpm`, musl `-portable.tar.gz`) | gnu: Yes (ALSA), musl: No | `build/linux-package.sh` or `build/portable.sh` on Linux | gnu packages installed/verified/removed in `ubuntu:22.04`, `ubuntu:24.04`, `debian:12`, `debian:13`, `fedora:44`, `fedora:45`; musl archive built on `ubuntu-latest` |
| Linux ARM64 | `aarch64-unknown-linux-gnu` (`.deb`/`.rpm`), `aarch64-unknown-linux-musl` (static portable) | Yes (`.deb`, `.rpm`, musl `-portable.tar.gz`) | gnu: Yes (ALSA), musl: No | `build/linux-package.sh` or `build/portable.sh` on Linux | gnu packages installed/verified/removed in `ubuntu:22.04`, `ubuntu:24.04`, `debian:12`, `debian:13`, `fedora:44`, `fedora:45`; musl archive built on `ubuntu-24.04-arm` |
| macOS ARM64 | `aarch64-apple-darwin` | Yes (unsigned `.pkg` + `-portable.tar.gz`) | Yes | `build/macos-package.sh` or `build/portable.sh` on macOS | `.pkg` installed, `/Applications/oXySol.app` (`plutil -lint`, icon, launcher), `codesign -dv` and `--version` checked, and removed on `macos-latest` |
| macOS x86-64 (Intel) | `x86_64-apple-darwin` | No | Yes | `build/portable.sh --target x86_64-apple-darwin` on macOS | Not built in CI: the script is the only way, and nobody here has tested it on that system |
| FreeBSD x86-64 | `x86_64-unknown-freebsd` | No | No (`--no-default-features`) | `build/portable.sh --target x86_64-unknown-freebsd --no-default-features` on FreeBSD | Not built in CI: the script is the only way, and nobody here has tested it on that system |

## Common errors and fixes

- **`Rust 1.99.1 or newer (found X.Y.Z)`:** your Rust is older than the project needs; a newer one, such as 1.100, is accepted. Run `rustup toolchain install 1.99.1 && rustup default 1.99.1` (or on Windows, run those as two lines). The version lives in `rust-toolchain.toml`; inside the checkout `rustup` uses exactly that one.
- **`Missing Rust target: <triple>`:** run `rustup target add <triple>` (for example `rustup target add i686-pc-windows-msvc` or `rustup target add x86_64-apple-darwin`).
- **`Missing dependency: ALSA development headers` / `pkg-config` (Linux):** install `pkg-config libasound2-dev` (Debian/Ubuntu), `pkgconf-pkg-config alsa-lib-devel` (Fedora), `pkgconf alsa-lib` (Arch), or `pkg-config alsa-devel` (openSUSE). If you do not need sound, pass `--no-audio` (and `--no-default-features` to `portable.sh`).
- **`Missing required tool: musl-gcc` (Linux musl):** install `musl-tools` (Debian/Ubuntu), `musl-gcc` (Fedora/openSUSE), or `musl` (Arch).
- **`Missing dependency: MSVC Build Tools` (Windows):** install Visual Studio Build Tools with the "Desktop development with C++" workload (`Microsoft.VisualStudio.Component.VC.Tools.x86.x64` for x86-64 and 32-bit x86, or `Microsoft.VisualStudio.Component.VC.Tools.ARM64` for ARM64).
- **`Missing required tool: cargo-about` (or `cargo-cyclonedx`):** run `cargo install cargo-about --version 0.9.3 --locked --features cli` (and `cargo install cargo-cyclonedx --version 0.5.10 --locked` when using `--with-sbom`).
- **`Target ... requires macOS / FreeBSD / Linux / Windows`:** each script only compiles targets for its own operating system. Run `portable.sh` on Linux/macOS/FreeBSD, or `portable.ps1` on Windows.

## Building portable archives

- [`portable.sh`](portable.sh) (Linux, macOS, FreeBSD; POSIX `sh`) and [`portable.ps1`](portable.ps1) (Windows PowerShell 5.1+ and `pwsh`) build and pack a portable archive using the shared `cargo xtask release` subcommands and system `tar`/`zip` tools (on Windows, `zip` if installed or built-in `tar.exe` / bsdtar).
- Both scripts verify the host OS matches the requested target, check that the target is installed in `rustup`, and check required tools (`cargo`, `cargo-about`, `cargo-cyclonedx` with `--with-sbom`, `musl-gcc` for musl, `pkg-config` for Linux gnu with sound, and `tar`/`zip`). Missing items are named with install commands and exit non-zero.
- Common flags: `--target` / `-Target` (required), optional `--tag` / `-Tag`, `--no-default-features` / `-NoDefaultFeatures`, `--with-normal` / `-WithNormal`, `--with-sbom` / `-WithSbom`, `--out-dir` / `-OutDir` (default `dist`), and `--skip-build` / `-SkipBuild`. Both work from any current folder and write generated licenses to a temporary folder so the checkout stays clean.

## Packaging scripts (maintainers)

- **Linux (`linux-package.sh`, `test-linux-package.sh`):** builds `oxysol` with sound enabled for `x86_64-unknown-linux-gnu` or `aarch64-unknown-linux-gnu`, reuses `cargo xtask release`, and creates `.deb` and `.rpm` packages using `packaging/linux/nfpm.yaml` and a checksum-verified nFPM `v2.49.2` download (unless `--nfpm` or `nfpm` on `PATH` is supplied). `test-linux-package.sh` installs a package in a clean container, verifies dependencies, `ldd`, `oxysol --version`, all installed paths, starts `oxysol` in a bounded PTY without a sound device, and removes the package.
- **Windows (`windows-installer.ps1`, `test-windows-installer.ps1`):** builds `oxysol.exe` with sound enabled for `x86_64-pc-windows-msvc` or `aarch64-pc-windows-msvc`, installs pinned checksum-verified Inno Setup `7.1.1` into a temp directory if `ISCC.exe` is missing, and builds the per-user installer `oxysol-<tag>-windows-{x64,arm64}-setup.exe` from `packaging/windows/oxysol.iss` (no admin rights; Start menu entry, Installed apps entry, user `PATH`, and the `oXySol Mono` and `oXySol Symbols` card fonts on by default, plus an optional desktop shortcut off by default; never includes `oxysol.portable`). `test-windows-installer.ps1` tests silent install (with and without the desktop shortcut), upgrade-in-place, uninstall, and saved-data survival.
- **macOS (`macos-package.sh`, `test-macos-package.sh`):** builds `oxysol` for `aarch64-apple-darwin`, creates an unsigned `.pkg` (`oxysol-<tag>-macos-arm64.pkg`) via `pkgbuild` (with `packaging/macos/component.plist`, `BundleIsRelocatable=false`) and `productbuild` from `packaging/macos/distribution.xml`, including `/Applications/oXySol.app` (an arm64 Mach-O launcher compiled from `packaging/macos/launcher.rs` that opens `launch-oxysol.command` in Terminal via `open -b com.apple.Terminal`, `Info.plist` with `LSMinimumSystemVersion` taken as the higher `minos` of the game and launcher binaries via `otool -l`, and `oXySol.icns` generated at package time from `assets/icon/generated/oxysol-256.png` via `sips` and `iconutil`), and optionally packs `-portable.tar.gz`. `test-macos-package.sh` installs the `.pkg`, checks installed paths, `/Applications/oXySol.app`, `plutil -lint`, the icon format, the launcher architecture (`lipo -archs`), its ad-hoc signature, and `launch-oxysol.command`, runs `oxysol --version` and `codesign -dv`, and verifies removal leaves nothing behind (it cannot open a Terminal window).

## Developer build

[`build-dev.ps1`](build-dev.ps1) (Windows) and [`build-dev.sh`](build-dev.sh) (Linux/macOS, POSIX `sh`) build the developer version in a checkout and install nothing to `~/.cargo/bin`. Each script checks for `cargo` and `git` (and `cc` on Linux/macOS), names everything missing in one message pointing to `--list`, and builds `oxysol-mcp` into `target/mcp-server` and the game with `dev-bridge` into `target/mcp`. Both work from any current folder.

## Scripts the workflows run

The workflows hold only their steps; what a step does lives here, so it can be run on a computer too. `check-no-audio.sh`
runs Clippy and the tests without the audio feature, the way the static Linux archives are built. `check-docs.js` runs
the conflict-marker, decision-ID and relative-link checks on documentation without compiling Rust. `site-tag.sh` prints
the release tag the player site links to.
`lint-scripts.sh` and `lint-scripts.ps1` lint the build scripts with ShellCheck and PSScriptAnalyzer, and
`test-build-dev.sh` and `test-build-dev.ps1` run the developer build with a stand-in `cargo`.
