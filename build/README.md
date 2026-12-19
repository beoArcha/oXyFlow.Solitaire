# Build and install scripts

The scripts in this directory check build dependencies before compiling `oxysol` from the `release` branch into `~/.cargo/bin` (`%USERPROFILE%\.cargo\bin` on Windows).

- [`install.sh`](install.sh) — Linux (`apt`, `dnf`, `pacman`, `zypper`) and macOS (Xcode Command Line Tools, Homebrew if already present). POSIX `sh`.
- [`install.ps1`](install.ps1) — Windows (PowerShell 5.1+ and `winget`).

## Modes

- `--check` — stops at the first missing dependency with a non-zero exit code.
- `--list` — lists every missing dependency and the exact install command for this system.
- `--install` — asks before installing missing dependencies via the system package manager, re-checks, and builds and installs only if the second check passes.
- `--no-audio` — skips the ALSA/`pkg-config` check on Linux and builds with `--no-default-features`.

Without a mode flag, an interactive terminal asks which mode to use; a non-interactive run behaves like `--list`.

## One-line usage

Linux / macOS:

```sh
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/main/build/install.sh | sh -s -- --list
```

Windows (PowerShell):

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/main/build/install.ps1))) --list
```

Replace `--list` with `--install` to install dependencies and build.

## Portable archive build

- [`portable.sh`](portable.sh) (Linux/macOS, POSIX `sh`) and [`portable.ps1`](portable.ps1) (Windows PowerShell 5.1+ and `pwsh`) build and pack the portable archive for one named Rust target triple using the shared `cargo xtask release` subcommands and system `tar`/`zip` tools (on Windows, `zip` if installed or built-in `tar.exe` / bsdtar).
- Each script checks its required tools (`cargo`, `cargo-about`, `cargo-cyclonedx` when building an SBOM, and `tar`/`zip`), names anything missing with an install command, and exits non-zero if a tool is missing.
- Common flags: `--target` / `-Target` (required), optional `--tag` / `-Tag`, `--no-default-features` / `-NoDefaultFeatures`, `--with-normal` / `-WithNormal` (also build the non-portable archive), `--with-sbom` / `-WithSbom`, `--out-dir` / `-OutDir` (default `dist`), and `--skip-build` / `-SkipBuild`. Both work from any current folder and write generated licenses to a temporary folder so the checkout stays clean.

## Linux package build and test

- [`linux-package.sh`](linux-package.sh) (POSIX `sh`) builds `oxysol` with sound enabled for `x86_64-unknown-linux-gnu` or `aarch64-unknown-linux-gnu`, reuses `cargo xtask release` for the file list, single-target licenses, package names and optional SBOM, and creates `.deb` and `.rpm` packages using `packaging/linux/nfpm.yaml` and a checksum-verified nFPM `v2.49.2` download (unless `--nfpm` or `nfpm` on `PATH` is supplied). Missing tools or ALSA development headers (`libasound2-dev` / `pkg-config`) are named with install commands and exit non-zero.
- [`test-linux-package.sh`](test-linux-package.sh) (POSIX `sh`) installs a `.deb` or `.rpm` in a clean container, checks dependencies, `oxysol --version`, `ldd` (`libasound.so.2`), all installed paths, runs `oxysol` inside a bounded PTY without a sound device to verify it starts and reports no working audio device, and removes the package.

## Windows installer build and test

- [`windows-installer.ps1`](windows-installer.ps1) (PowerShell 5.1+ and `pwsh`) builds `oxysol.exe` with sound enabled (`CARGO_INCREMENTAL=0`) for `x86_64-pc-windows-msvc` or `aarch64-pc-windows-msvc`, installs pinned checksum-verified Inno Setup `7.1.1` into a temp directory if `ISCC.exe` is not available (and uninstalls it afterwards), builds the per-user installer `oxysol-<tag>-windows-{x64,arm64}-setup.exe` from `packaging/windows/oxysol.iss` (no admin rights; Start menu entry, Installed apps entry, user `PATH` and `oXySol Mono` card font on by default; never includes `oxysol.portable`), and optionally builds `-portable.zip` (`-WithPortable`) and the SBOM (`-WithSbom`).
- [`test-windows-installer.ps1`](test-windows-installer.ps1) seeds a sentinel file in `%APPDATA%\oXyFlow\oXySol\data`, silently installs the `.exe`, verifies installed files, absence of `oxysol.portable`, Installed apps entry, Start menu shortcut (`TargetPath` and non-app `WorkingDirectory`), `HKCU\Environment\Path`, per-user font registration and `oxysol.exe --version`, re-runs the installer silently (upgrade-in-place without duplicate `PATH` entries), silently uninstalls, verifies removal of app/shortcut/registry/`PATH`, verifies the sentinel data survived, and optionally checks `-portable.zip`.

## macOS package build and test

- [`macos-package.sh`](macos-package.sh) (POSIX `sh`, runs on macOS with Xcode Command Line Tools) builds `oxysol` for `aarch64-apple-darwin`, reuses `cargo xtask release` for the file list, single-target licenses, package name and SBOM, and creates an unsigned `.pkg` (`oxysol-<tag>-macos-arm64.pkg`) via `pkgbuild` and `productbuild` from `packaging/macos/distribution.xml`. It installs `oxysol` to `/usr/local/bin/`, docs and font licenses to `/usr/local/share/doc/oxysol/`, and `oXySolMono-Regular.ttf` to `/Library/Fonts/`. With `--with-portable` it also packs `-portable.tar.gz` via `build/portable.sh --skip-build`.
- [`test-macos-package.sh`](test-macos-package.sh) installs the `.pkg` via `sudo installer -pkg ... -target /`, checks all installed paths and absence of `oxysol.portable`, runs `/usr/local/bin/oxysol --version`, verifies the ad-hoc signature with `codesign -dv`, optionally checks `-portable.tar.gz`, uninstalls with `sudo pkgutil --forget com.oxyflow.oxysol` plus file removal, and verifies nothing is left.

## Developer build

`build-dev.ps1` (Windows) and `build-dev.sh` (Linux/macOS, POSIX `sh`) build the developer version in a checkout and install nothing: nothing is copied to `~/.cargo/bin`. Each script checks for `cargo` and `git` (and `cc` on Linux/macOS), names everything missing in one message pointing to `--list` above, and otherwise builds `oxysol-mcp` into `target/mcp-server` (the `.mcp.json` target folder) and the game with `dev-bridge` into `target/mcp` (the MCP server's target folder), so the first `new_game` compiles nothing. Both work from any current folder.
