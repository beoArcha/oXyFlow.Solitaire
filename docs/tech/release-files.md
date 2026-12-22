# Release files and packaging tools

## Abstract

This document reviews the published assets of release `v0.7.269` (checked on 2026-12-19), recommends how to shorten and clarify the release file list for players, and selects the packaging, signing, and CI runner setup for the five release targets defined in [decisions.md](decisions.md) (`T-57`, `T-61`) and [phase-09.md](../task_list/phase-09.md) (`P8-18` to `P8-21`, `P8-24`, `P8-25`). It also confirms whether Linux with sound (`P8-20`) can run before Windows installers (`P8-19`) and whether GitHub's free runners can build and test Windows on ARM64.

The review below describes the state before the work. What was built is in [State after P8-19](#state-after-p8-19-2026-12-20).

All facts about released files were measured directly from the downloaded `v0.7.269` assets without executing any downloaded binary. All external tool, license, lifecycle, signing, and runner facts were checked on **2026-12-19**.

## Contents

- [State after P8-19 (2026-12-20)](#state-after-p8-19-2026-12-20)
- [Review of release v0.7.269](#review-of-release-v07269)
  - [Published files, sizes, checksums, and attestations](#published-files-sizes-checksums-and-attestations)
  - [Archive contents and normal vs portable diff](#archive-contents-and-normal-vs-portable-diff)
  - [Licenses, fonts, and SBOM findings](#licenses-fonts-and-sbom-findings)
- [How to make the release list shorter and clearer](#how-to-make-the-release-list-shorter-and-clearer)
- [Packaging tool choices and how players start the game](#packaging-tool-choices-and-how-players-start-the-game)
  - [Windows: Inno Setup vs WiX Toolset](#windows-inno-setup-vs-wix-toolset)
  - [Linux: nFPM vs cargo-deb and cargo-generate-rpm](#linux-nfpm-vs-cargo-deb-and-cargo-generate-rpm)
  - [macOS: unsigned pkg and optional Homebrew tap formula](#macos-unsigned-pkg-and-optional-homebrew-tap-formula)
- [Linux with sound: glibc baseline, containers, and card order](#linux-with-sound-glibc-baseline-containers-and-card-order)
  - [Supported Debian, Ubuntu, and Fedora versions](#supported-debian-ubuntu-and-fedora-versions)
  - [ALSA runtime dependency and clean container testing](#alsa-runtime-dependency-and-clean-container-testing)
  - [Can P8-20 run before P8-19?](#can-p8-20-run-before-p8-19)
- [Code signing at no cost](#code-signing-at-no-cost)
  - [Windows: SignPath Foundation and paid alternatives](#windows-signpath-foundation-and-paid-alternatives)
  - [macOS: unsigned experience and Homebrew quarantine behavior](#macos-unsigned-experience-and-homebrew-quarantine-behavior)
- [Windows on ARM64 on GitHub's free runners](#windows-on-arm64-on-githubs-free-runners)
- [Summary of choices](#summary-of-choices)
- [Open questions for the owner](#open-questions-for-the-owner)

## State after P8-19 (2026-12-20)

P8-19 carried out this review in six parts, merged on 2026-12-19 and 2026-12-20 (decision T-105). A release now holds
five systems in twelve builds, and only these are built and tested in GitHub CI:

| System | Files | Tested in CI |
|---|---|---|
| Windows x86-64, ARM64 | `oxysol-<tag>-windows-{x64,arm64}-setup.exe` (Inno Setup, per user, PATH and card font on), `-portable.zip` | silent install, update, removal, saved data kept, on `windows-latest` and `windows-11-arm` |
| Linux x86-64, ARM64 | `oxysol_<version>_{amd64,arm64}.deb`, `oxysol-<version>-1.{x86_64,aarch64}.rpm` (glibc 2.35, ALSA sound), static musl `-portable.tar.gz` without sound | install, `ldd`, start without a sound device, removal in Ubuntu 22.04 and 24.04, Debian 12 and 13, Fedora 44 and 45 |
| macOS ARM64 | `oxysol-<tag>-macos-arm64.pkg` (unsigned), `-portable.tar.gz` | install, `codesign -dv`, removal on `macos-latest` |

Beside them sit `SHA256SUMS` and `oxysol-<tag>-sboms.tar.gz`, and every file has an attestation. The normal archives are
gone, `THIRD-PARTY-LICENSES.md` and each SBOM list only the crates of their target, and the SBOM carries the version of
the release. macOS x86-64, Windows 32-bit x86 and FreeBSD x86-64 get only the scripts in `build/`, never a CI job.

The answers to the open questions at the end (owner, 2026-12-19): the Linux packages went first; the SBOM files are
bundled; no Homebrew tap and no SignPath application before 0.9; the maintainer is oXyFlow with the GitHub noreply
address; PATH and the card font are on by default; the licence leak was fixed in P8-19 part a. The release workflow has
a `dry_run` input that builds and tests every file without a tag or a release (`docs/tech/workflow.md`).

## Review of release v0.7.269

Release metadata from `gh release view v0.7.269` (checked 2026-12-19, [release page](https://github.com/beoArcha/oXyFlow.Solitaire/releases/tag/v0.7.269)):

- Tag: `v0.7.269`, title: `oXySol v0.7.269`, author: `github-actions[bot]`.
- Flags: `draft: false`, `prerelease: false`, `immutable: true`.
- Created: `2026-12-19T15:03:01Z`; published: `2026-12-19T15:21:21Z`.
- Total files: **13** (4 normal archives, 4 `-portable` archives, 4 CycloneDX SBOM JSON files, and `SHA256SUMS`).

### Published files, sizes, checksums, and attestations

Every file was downloaded with `gh release download v0.7.269` into a temporary directory outside the repository, hashed with `Get-FileHash -Algorithm SHA256`, compared with `SHA256SUMS`, and checked with `gh attestation verify <file> --repo beoArcha/oXyFlow.Solitaire`.

| File | Bytes | SHA-256 vs `SHA256SUMS` | Attestation (`gh attestation verify`) |
|---|---:|---|---|
| `oxysol-v0.7.269-aarch64-apple-darwin.tar.gz` | 4,170,745 | OK | OK (`exit=0`) |
| `oxysol-v0.7.269-aarch64-apple-darwin-portable.tar.gz` | 4,170,885 | OK | OK (`exit=0`) |
| `oxysol-v0.7.269-aarch64-apple-darwin.sbom.cdx.json` | 259,346 | OK | Missing (`exit=1`, HTTP 404) |
| `oxysol-v0.7.269-aarch64-unknown-linux-musl.tar.gz` | 4,253,076 | OK | OK (`exit=0`) |
| `oxysol-v0.7.269-aarch64-unknown-linux-musl-portable.tar.gz` | 4,253,192 | OK | OK (`exit=0`) |
| `oxysol-v0.7.269-aarch64-unknown-linux-musl.sbom.cdx.json` | 240,747 | OK | Missing (`exit=1`, HTTP 404) |
| `oxysol-v0.7.269-x86_64-pc-windows-msvc.zip` | 4,099,157 | OK | OK (`exit=0`) |
| `oxysol-v0.7.269-x86_64-pc-windows-msvc-portable.zip` | 4,099,607 | OK | OK (`exit=0`) |
| `oxysol-v0.7.269-x86_64-pc-windows-msvc.sbom.cdx.json` | 245,484 | OK | Missing (`exit=1`, HTTP 404) |
| `oxysol-v0.7.269-x86_64-unknown-linux-musl.tar.gz` | 4,393,010 | OK | OK (`exit=0`) |
| `oxysol-v0.7.269-x86_64-unknown-linux-musl-portable.tar.gz` | 4,393,188 | OK | OK (`exit=0`) |
| `oxysol-v0.7.269-x86_64-unknown-linux-musl.sbom.cdx.json` | 240,639 | OK | Missing (`exit=1`, HTTP 404) |
| `SHA256SUMS` | 1,417 | n/a (covers the 12 files above) | Not attested |

**Gap found:** [workflow.md](workflow.md) states that the release job "attests the build provenance of every archive and SBOM", but [release.yml](../../.github/workflows/release.yml) only passes `dist/*.zip` and `dist/*.tar.gz` to `actions/attest-build-provenance`. All four `.sbom.cdx.json` files returned HTTP 404 on SLSA provenance lookup.

### Archive contents and normal vs portable diff

Every archive unpacks into a single top-level directory matching the archive stem. All eight archives were listed without running any binary:

| Target | Binary path & size (unpacked) | Text files | Font folder | Extra in `-portable` |
|---|---|---|---|---|
| `aarch64-apple-darwin` | `oxysol` (10,365,888 B, mode `0755`) | `LICENSE` (1,091 B), `README.md` (14,700 B), `THIRD-PARTY-LICENSES.md` (136,313 B) | `oXySolMono-Regular.ttf` (576,196 B), `OFL.txt` (4,395 B), `NOTICE.md` (1,459 B) | `oxysol.portable` (161 B) |
| `aarch64-unknown-linux-musl` | `oxysol` (10,341,744 B, mode `0755`) | `LICENSE` (1,091 B), `README.md` (14,700 B), `THIRD-PARTY-LICENSES.md` (120,252 B) | `oXySolMono-Regular.ttf` (576,196 B), `OFL.txt` (4,395 B), `NOTICE.md` (1,459 B) | `oxysol.portable` (161 B) |
| `x86_64-unknown-linux-musl` | `oxysol` (10,731,232 B, mode `0755`) | `LICENSE` (1,091 B), `README.md` (14,700 B), `THIRD-PARTY-LICENSES.md` (120,252 B) | `oXySolMono-Regular.ttf` (576,196 B), `OFL.txt` (4,395 B), `NOTICE.md` (1,459 B) | `oxysol.portable` (161 B) |
| `x86_64-pc-windows-msvc` | `oxysol.exe` (9,299,456 B) | `LICENSE` (1,112 B), `README.md` (14,951 B), `THIRD-PARTY-LICENSES.md` (137,130 B) | `oXySolMono-Regular.ttf` (576,196 B), `OFL.txt` (4,489 B), `NOTICE.md` (1,485 B) | `oxysol.portable` (163 B) |

SHA-256 comparison of every shared file between each normal archive and its `-portable` twin showed **zero differing shared files** on all four targets. The only difference in every pair is the single marker file `oxysol.portable`, whose content is:

```text
This copy of oXySol is portable: it keeps its database and log in the "data" folder next to the program.
Delete this file to use the system data folder instead.
```

Minor line-ending difference: the Windows `.zip` text files use CRLF (`\r\n`), accounting for the small byte-size increase over the LF Unix `.tar.gz` files (for example `README.md` is 14,951 B vs 14,700 B, +251 bytes for 251 lines; `oxysol.portable` is 163 B vs 161 B).

### Licenses, fonts, and SBOM findings

1. **Project license:** `LICENSE` in every archive is the MIT License (`Copyright (c) 2026 Marcin "beoArcha" Stefan (oXyFlow)`).
2. **Fonts:** In all eight archives, `fonts/oXySolMono-Regular.ttf` is 576,196 B with SHA-256 `3eb757c77ff3daf60f11c695b054e86001d9c6219f10d5941e9b3e83a1147e72`, byte-identical to [`assets/fonts/oXySolMono-Regular.ttf`](../../assets/fonts/oXySolMono-Regular.ttf) in the repository. Every archive carries `fonts/OFL.txt` (SIL Open Font License 1.1, Cascadia Code base font copyright Microsoft Corporation) and `fonts/NOTICE.md` (matching [`assets/fonts/NOTICE.md`](../../assets/fonts/NOTICE.md)).
3. **Defect in `THIRD-PARTY-LICENSES.md`:** [release.yml](../../.github/workflows/release.yml) calls `cargo about generate --locked --fail $FEATURES about.hbs -o THIRD-PARTY-LICENSES.md` without overriding the target list in [`about.toml`](../../about.toml), which lists all four targets together. As a result:
   - Both the Windows and macOS `THIRD-PARTY-LICENSES.md` files (3,144 lines; `MIT (137)`, `Apache-2.0 (3)`, `BSL-1.0 (2)`, `MPL-2.0 (1)`, `Unicode-3.0 (1)`, `Unlicense (1)`, `Zlib (1)`) list **cross-platform crates that are not linked into that binary**: `alsa 0.11.0`, `alsa-sys 0.4.0`, `coreaudio-rs 0.14.2`, and `windows 0.62.2` appear in **both** the Windows and macOS files.
   - Both Linux musl `THIRD-PARTY-LICENSES.md` files (2,819 lines; `MIT (117)`, `Apache-2.0 (2)`, `BSL-1.0 (2)`, `MPL-2.0 (1)`, `Unicode-3.0 (1)`, `Unlicense (1)`, `Zlib (1)`) still list `windows-link 0.2.1` and `windows-sys 0.61.2` even though Linux builds do not use them.
   - The `BSL-1.0`, `MPL-2.0`, `Unicode-3.0`, `Unlicense`, and `Zlib` license groups match across all four targets; only the platform-filtered `MIT` and `Apache-2.0` counts differ, and the `--no-default-features` flag cleanly removes `cpal`/`alsa`/`coreaudio-rs` from Linux.
4. **SBOMs:** All four files are valid CycloneDX JSON (`bomFormat: CycloneDX`, `specVersion: 1.5`, generated by `CycloneDX/cargo-cyclonedx@0.5.10`, each with a `serialNumber`). Unlike `THIRD-PARTY-LICENSES.md`, `cargo-cyclonedx` receives `--target "$TARGET"`, so its component lists are target-accurate:

| Target SBOM | Components | `cpal` | `alsa` / `alsa-sys` | `coreaudio-rs` | `windows` | `metadata.component.version` |
|---|---:|---:|---:|---:|---:|---|
| `aarch64-apple-darwin` | 221 | 1 | 0 / 0 | 1 | 0 | `0.7.0` |
| `x86_64-pc-windows-msvc` | 212 | 1 | 0 / 0 | 0 | 1 | `0.7.0` |
| `aarch64-unknown-linux-musl` | 206 | 0 | 0 / 0 | 0 | 0 | `0.7.0` |
| `x86_64-unknown-linux-musl` | 206 | 0 | 0 / 0 | 0 | 0 | `0.7.0` |

Note that `metadata.component.version` is `0.7.0` (the workspace base version in `Cargo.toml`) rather than `0.7.269` (the git-derived tag).

## How to make the release list shorter and clearer

After `P8-19` to `P8-21` add the five targets (Windows x86-64/ARM64, Linux x86-64/ARM64, macOS ARM64) and drop the duplicate normal archives, a release will contain:

- **Windows (2 targets):** 2 installers + 2 portable `.zip` files = **4** player files.
- **Linux (2 targets):** 2 `.deb` + 2 `.rpm` + 2 static portable `.tar.gz` = **6** player files.
- **macOS (1 target):** 1 `.pkg` + 1 portable `.tar.gz` = **2** player files.
- **Verification:** `SHA256SUMS` = **1** file.

That is **13** files before SBOMs. Keeping one loose `.sbom.cdx.json` per package variant would push the GitHub Release asset list to **18–23** files (nearly doubling visual clutter for a player looking for one download).

Recommendations to keep the list short and clear:

1. **Drop the 4 duplicate normal archives** (already decided in `T-57`). A portable archive differs by one 161-byte file that tells players they can delete it to use the system data folder.
2. **Bundle the SBOMs into one archive** (`oxysol-<tag>-sboms.tar.gz`) attached to the release, **and** attach SLSA provenance + SBOM attestations via [`actions/attest-build-provenance`](https://github.com/actions/attest-build-provenance) and [`actions/attest-sbom`](https://github.com/actions/attest-sbom) (checked 2026-12-19; [GitHub Docs](https://docs.github.com/en/actions/how-tos/security-for-github-actions/using-artifact-attestations/using-artifact-attestations-to-establish-provenance-for-builds)). That turns 5–7 loose JSON files into **1** clearly named compliance archive while keeping cryptographic verification available through `gh attestation verify`.
3. **Avoid Rust target triples in player-facing text** (`P8-25` already requires this). On the release page notes and the download page, group downloads by OS in plain words ("Windows", "Linux", "macOS") with two labels ("Install" vs "Portable / without installing"), and put `oxysol-<tag>-sboms.tar.gz` and `SHA256SUMS` in a collapsed "For verification and compliance" section at the bottom of the release body.
4. **Fix the two `v0.7.269` metadata bugs alongside `P8-19`–`P8-21`:** pass target filtering to `cargo-about` (or inspect `cargo-about` flags) so `THIRD-PARTY-LICENSES.md` only lists crates linked into that binary, and ensure `actions/attest-build-provenance` covers every released artifact including installers, packages, and the SBOM bundle.

With those changes, the release asset list is **14 files total** across 5 targets (12 player downloads + `oxysol-<tag>-sboms.tar.gz` + `SHA256SUMS`), instead of 18–23.

## Packaging tool choices and how players start the game

### Windows: Inno Setup vs WiX Toolset

| Criterion | Inno Setup (recommended) | WiX Toolset |
|---|---|---|
| Current stable version (checked 2026-12-19) | **7.1.1** (2026-10-28, [downloads](https://jrsoftware.org/isdl.php), [release `is-7_1_1`](https://github.com/jrsoftware/issrc/releases/tag/is-7_1_1)); 6.7.4 legacy also published | **7.0.1** (2026-10-26, [releases](https://github.com/wixtoolset/wix/releases)); 6.0.2 (2025-08-28) |
| License (checked 2026-12-19) | [Inno Setup License](https://jrsoftware.org/files/is/license.txt): free for any purpose including commercial; commercial users are *requested* (not legally compelled for open source) to purchase a license ([info](https://jrsoftware.org/isinfo.php)) | Source under Ms-RL ([`LICENSE.TXT`](https://github.com/wixtoolset/wix/blob/main/LICENSE.TXT)), but official v6+/v7+ binaries carry an EULA enforcing the **Open Source Maintenance Fee (OSMF)** for revenue-generating orgs above threshold ([OSMF page](https://wixtoolset.org/osmf/)) |
| Per-user install without admin | Built in: `PrivilegesRequired=lowest` ([docs](https://jrsoftware.org/ishelp/index.php?topic=setup_privilegesrequired)) | Supported (`Scope="perUser"`), more verbose XML for optional tasks and UI |
| Per-user font install without admin | Built in (since 6.1, Windows 10 1803+): `{autofonts}` + `FontInstall` writes to `{userfonts}` and `HKCU` | Needs custom component/registry entries under `HKCU` |
| Optional `PATH` update | Built in: `[Tasks]` + `[Registry]` on `HKCU\Environment` + `ChangesEnvironment=yes` ([docs](https://jrsoftware.org/ishelp/index.php?topic=setup_changesenvironment)) | Built in via `<Environment>` |
| ARM64 support | Built in: `arm64`, `x64compatible` ([docs](https://jrsoftware.org/ishelp/index.php?topic=setup_architecturesallowed)) | Built in via `-arch arm64` |
| Silent CI test | `setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART` | `msiexec /i pkg.msi /qn` |

**Choice: Inno Setup 7.1.1.** It satisfies every `P8-19` requirement with one small `.iss` script, has zero OSMF licensing ambiguity, and handles per-user font registration and `PATH` notification natively. (Because oXySol is MIT open source and non-commercial, Inno Setup is free to use; note that WiX's OSMF threshold would also exempt a non-revenue OSS project, so the choice rests mainly on simplicity and zero EULA friction.)

**Key `.iss` directives for `P8-19`:**

- `PrivilegesRequired=lowest` (per-user install, no UAC prompt; `{autopf}` maps to `%LOCALAPPDATA%\Programs`, `{autoprograms}` to the user's Start menu, `{autofonts}` to `%LOCALAPPDATA%\Microsoft\Windows\Fonts`).
- Separate builds per architecture:
  - x86-64: `ArchitecturesAllowed=x64compatible`, `ArchitecturesInstallIn64BitMode=x64compatible`.
  - ARM64: `ArchitecturesAllowed=arm64`, `ArchitecturesInstallIn64BitMode=arm64`.
- `[Icons]`: `Name: "{autoprograms}\oXySol"; Filename: "{app}\oxysol.exe"` ([docs](https://jrsoftware.org/ishelp/index.php?topic=iconssection)). Because `oxysol.exe` is a console subsystem binary, launching it from the Start menu opens it in its own console window (see [`README.md`](../../README.md) on double-click behavior).
- `[Tasks]`: optional unchecked or checked tasks for adding `{app}` to the user `PATH` (`[Registry]` appending to `HKCU\Environment\Path` with `ChangesEnvironment=yes`) and installing the optional card font (`[Files]` with `DestDir: "{autofonts}"`, `FontInstall: "oXySol Mono"`, `Flags: onlyifdoesntexist uninsneveruninstall`, plus `OFL.txt` and `NOTICE.md` in `{app}\fonts`).
- Uninstaller: keeps `%APPDATA%\oXyFlow\oXySol\data` untouched (it is outside `{app}`), and adds a `UninstallDisplayName` / custom uninstaller message naming that path (`P8-19` requirement).
- **How the player starts it:** both **Start menu entry** (opens a terminal window running `oxysol.exe`) and **optional `PATH`** (`oxysol` from any CMD, PowerShell, or Windows Terminal).

### Linux: nFPM vs cargo-deb and cargo-generate-rpm

| Criterion | nFPM (recommended) | `cargo-deb` + `cargo-generate-rpm` |
|---|---|---|
| Current stable version (checked 2026-12-19) | **v2.49.2** (2026-12-12, [repo](https://github.com/goreleaser/nfpm)) | `cargo-deb` **v3.8.0** (2026-09-01, [repo](https://github.com/kornelski/cargo-deb)); `cargo-generate-rpm` **v0.21.1** (2026-10-17, [repo](https://github.com/cat-in-136/cargo-generate-rpm)) |
| License (checked 2026-12-19) | MIT ([`LICENSE.md`](https://github.com/goreleaser/nfpm/blob/main/LICENSE.md)) | Both MIT ([`cargo-deb/LICENSE`](https://github.com/kornelski/cargo-deb/blob/main/LICENSE), [`cargo-generate-rpm/LICENSE`](https://github.com/cat-in-136/cargo-generate-rpm/blob/master/LICENSE)) |
| Config location vs `P8-20` `Files:` line | One standalone YAML file under `packaging/linux/nfpm.yaml` — **does not touch `Cargo.toml`** | Reads `[package.metadata.deb]` and `[package.metadata.generate-rpm]` from `Cargo.toml` (not in `P8-20`'s `Files:` line without extra overrides) |
| External host tools needed | None (single static Go binary, builds both `.deb` and `.rpm` on any Linux runner) | `cargo-deb` invokes `dpkg-shlibdeps` for `$auto`; `cargo-generate-rpm` uses built-in `ldd` or `find-requires` |
| Dependency control across `t64` transition | Explicit `overrides.deb.depends` and `overrides.rpm.depends` (deterministic across Debian 12/13 and Ubuntu 22.04/24.04/26.04) | Automatic scanning on Ubuntu 22.04 emits `libasound2` (works via `Provides` on newer distros, or overridden manually) |
| Formats covered | `.deb` and `.rpm` from one file (plus `.apk`, Arch, etc. later if ever wanted) | Two separate tools and two separate metadata blocks |

**Choice: nFPM v2.49.2.** It uses a single MIT-licensed config file inside `packaging/linux/`, requires no edits to `Cargo.toml`, needs no `rpmbuild`, and makes the Debian/Ubuntu `libasound2t64 | libasound2` and Fedora `alsa-lib` dependency declarations explicit and easy to audit.

**Exact `nfpm.yaml` configuration keys for `P8-20`** (verified against the [nFPM configuration docs](https://nfpm.goreleaser.com/docs/configuration/), checked 2026-12-19):

| Key | Value / purpose for oXySol |
|---|---|
| `name` | `"oxysol"` |
| `arch` | `"${GOARCH}"` (`amd64` or `arm64`; nFPM maps to `amd64`/`arm64` for `.deb` and `x86_64`/`aarch64` for `.rpm`) |
| `platform` | `"linux"` |
| `version` | `"${OXYSOL_VERSION}"` (without leading `v`, per deb rules) |
| `version_schema` | `"semver"` |
| `section` | `"games"` (Debian section) |
| `priority` | `"optional"` |
| `maintainer` | `"Marcin Stefan <...>"` (owner chooses contact address in `P8-20`) |
| `description` | `"Ultimate Office Solitaire for the terminal"` (single-line summary or multi-line block) |
| `homepage` | `"https://github.com/beoArcha/oXyFlow.Solitaire"` |
| `license` | `"MIT"` |
| `contents` | Array of `{ src, dst, file_info: { mode } }` entries: |
| — binary | `src: "target/${RUST_TARGET}/release/oxysol"`, `dst: "/usr/bin/oxysol"`, `file_info.mode: 0755` |
| — desktop entry | `src: "packaging/linux/oxysol.desktop"`, `dst: "/usr/share/applications/oxysol.desktop"`, `file_info.mode: 0644` |
| — icon (SVG) | `src: "assets/icon/oxysol.svg"`, `dst: "/usr/share/icons/hicolor/scalable/apps/oxysol.svg"`, `file_info.mode: 0644` (follows [XDG Icon Theme Spec](https://specifications.freedesktop.org/icon-theme/latest/), checked 2026-12-19) |
| — licenses & README | `LICENSE`, `README.md`, `THIRD-PARTY-LICENSES.md` under `/usr/share/doc/oxysol/` (`file_info.mode: 0644`) |
| — card font | `oXySolMono-Regular.ttf`, `OFL.txt`, `NOTICE.md` under `/usr/share/fonts/truetype/oxysol/` (`file_info.mode: 0644`) |
| `overrides.deb.depends` | `["libc6 (>= 2.35)", "libasound2t64 | libasound2"]` |
| `overrides.rpm.depends` | `["glibc >= 2.35", "alsa-lib"]` |
| `scripts.postinstall` | Optional `packaging/linux/postinstall.sh` running `fc-cache -f >/dev/null 2>&1 || true` and `update-desktop-database` / `gtk-update-icon-cache` only when present (never fails on minimal containers) |

*(For reference, if the owner preferred pure-Rust tools instead: `cargo-deb` uses `[package.metadata.deb]` keys `maintainer`, `license-file`, `extended-description`, `section`, `priority`, `depends`, `assets`; `cargo-generate-rpm` uses `[package.metadata.generate-rpm]` keys `assets` with `source`/`dest`/`mode`/`doc`, `auto-req`, and `requires`. Both require passing external config overrides or editing `Cargo.toml`.)*

**Desktop entry and how the player starts it:** `packaging/linux/oxysol.desktop` follows the [freedesktop.org Desktop Entry Specification](https://specifications.freedesktop.org/desktop-entry/latest/) (checked 2026-12-19) with `Type=Application`, `Name=oXySol`, `Exec=oxysol`, `Icon=oxysol`, **`Terminal=true`**, and `Categories=Game;CardGame;`. Players can start the game **both** from the desktop application menu (which opens their terminal emulator) **and** by typing `oxysol` in any terminal (`PATH` via `/usr/bin/oxysol`).

### macOS: unsigned pkg and optional Homebrew tap formula

| Criterion | Unsigned `.pkg` (`pkgbuild` + `productbuild`) | Custom Homebrew tap **formula** (not cask) |
|---|---|---|
| Extra tool / license | None; built into macOS (`pkgbuild`, `productbuild`) | Separate public tap repo (e.g. `beoArcha/homebrew-tap`), MIT/BSD Ruby formula ([Formula Cookbook](https://docs.brew.sh/Formula-Cookbook), checked 2026-12-19) |
| Works without Homebrew installed | **Yes** (direct download from GitHub Releases) | No (requires Homebrew) |
| Install paths | `/usr/local/bin/oxysol`, `/usr/local/share/doc/oxysol/`, optional `/Library/Fonts/oXySolMono-Regular.ttf` (needs admin password for `/usr/local` and `/Library/Fonts`) | `/opt/homebrew/bin/oxysol` on Apple Silicon (no admin needed); docs in Homebrew Cellar prefix |
| Gatekeeper warning without paid Apple Developer ID | **Yes — blocked on open**; requires `Privacy & Security → Open Anyway` or `xattr -d com.apple.quarantine` | **Avoids browser quarantine** on CLI formula downloads (see [Signing section](#macos-unsigned-experience-and-homebrew-quarantine-behavior)) |
| Removal | `pkgutil --forget` + remove files (no built-in uninstaller GUI on macOS; document exact commands) | `brew uninstall oxysol` |
| How the player starts it | Terminal: `oxysol` (`PATH` via `/usr/local/bin`) | Terminal: `oxysol` (`PATH` via `/opt/homebrew/bin`) |

**Why not Homebrew Cask or `homebrew-core`?**

- Official `homebrew/cask` requires casks to pass macOS Gatekeeper checks (signed and notarized) and removed the `--no-quarantine` option ([Acceptable Casks](https://docs.brew.sh/Acceptable-Casks), checked 2026-12-19).
- Official `homebrew/core` enforces project notability requirements; a new repository is unlikely to be accepted right away.

**Choice: ship the unsigned `.pkg` in `release.yml` (`P8-21`), keep the `-portable.tar.gz` archive, and optionally add a custom Homebrew tap *formula* (`brew tap beoArcha/tap && brew install oxysol`) as the low-friction path for Homebrew users.** Neither `.pkg` nor a CLI formula adds a Launchpad/Applications icon without bundling a separate `.app` launcher wrapper, so the game starts via **`PATH`** (`oxysol` in Terminal).

## Linux with sound: glibc baseline, containers, and card order

### Supported Debian, Ubuntu, and Fedora versions

Lifecycle dates checked on **2026-12-19** via `endoflife.date` ([Debian](https://endoflife.date/debian), [Ubuntu](https://endoflife.date/ubuntu), [Fedora](https://endoflife.date/fedora)):

| Distribution | Version | Release date | Standard EOL | Extended / LTS EOL | Default glibc |
|---|---|---|---|---|---|
| **Ubuntu** | **22.04 LTS (Jammy)** *(oldest)* | 2022-04-21 | **2027-06-01** | 2032-04-21 (ESM) | **2.35** |
| Ubuntu | 24.04 LTS (Noble) | 2024-04-25 | 2029-05-31 | 2034-04-25 (ESM) | 2.39 |
| Ubuntu | 26.04 LTS (Resolute) | 2026-04-23 | 2031-05-29 | 2036-04-23 (ESM) | 2.43 |
| Ubuntu | 26.10 | 2026-10-15 | 2027-07-15 | — | 2.44 |
| **Debian** | **12 (Bookworm)** *(oldest regular/LTS)* | 2023-06-10 | 2028-06-30 (LTS) | 2033-06-30 (ELTS) | **2.36** |
| Debian | 13 (Trixie) | 2025-08-09 | 2030-06-30 | 2035-06-30 | 2.41 |
| **Fedora** | **44** *(oldest supported)* | 2026-04-28 | **2027-06-02** | — | **2.43** |
| Fedora | 45 | 2026-11-03 | 2027-12-08 | — | 2.44 |

*(Note: Fedora 43 reached EOL on 2026-12-02. Debian 11 Bullseye left regular support on 2026-08-31 and is in third-party/extended ELTS only.)*

**glibc baseline:** **`glibc 2.35`** (Ubuntu 22.04 LTS) covers every supported version of Debian (12, 13), Ubuntu (22.04, 24.04, 26.04, 26.10), and Fedora (44, 45).

**Recommended build images:**

- **x86-64:** GitHub-hosted `ubuntu-22.04` (glibc 2.35), with `libasound2-dev` and `pkg-config`.
- **ARM64:** GitHub-hosted `ubuntu-22.04-arm` (glibc 2.35), with `libasound2-dev` and `pkg-config`. Both `ubuntu-22.04` and `ubuntu-22.04-arm` are free standard runners for public repositories ([GitHub-hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), checked 2026-12-19).
- **After Ubuntu 22.04 standard EOL (2027-06-01):** when GitHub retires the `ubuntu-22.04` runner images, build inside an `ubuntu:22.04` Docker container on `ubuntu-24.04` / `ubuntu-24.04-arm` to keep the glibc 2.35 floor without changing anything else. (Or move the floor to `debian:12` glibc 2.36 / `ubuntu:24.04` glibc 2.39 if older targets are dropped.)

### ALSA runtime dependency and clean container testing

Because `cpal` uses `alsa-sys` and links dynamically to `libasound.so.2` via `pkg-config`, the `.deb` and `.rpm` binaries must declare ALSA as a runtime dependency:

- **Debian/Ubuntu `t64` transition:** Ubuntu 22.04 and Debian 12 ship package `libasound2`; Ubuntu 24.04, Ubuntu 26.04, and Debian 13 renamed it to `libasound2t64`. Declaring `libasound2t64 | libasound2` in `overrides.deb.depends` works cleanly on both sides of the transition.
- **Fedora:** package `alsa-lib` provides `libasound.so.2`.
- **Clean container tests on free GitHub runners:** Yes, both `ubuntu-22.04` (x86-64) and `ubuntu-22.04-arm` (ARM64) run Docker natively and can test each package in official multi-arch containers (`ubuntu:22.04`, `ubuntu:24.04`, `ubuntu:26.04`, `debian:12`, `debian:13`, `fedora:44`, `fedora:45`): install the `.deb`/`.rpm`, run `oxysol --version`, verify no missing shared libraries (`ldd /usr/bin/oxysol`), and remove the package.
- **Static portable archive:** stays built on musl with `--no-default-features` (no sound, `T-18`, `T-57`), so SSH servers and non-Debian/Fedora distros without ALSA still have a single self-contained binary.

### Can P8-20 run before P8-19?

**Yes.** `P8-20` has **no technical dependency on `P8-19`**.

- `P8-19` builds Windows ARM64 + Inno Setup installers under `packaging/windows/`.
- `P8-20` builds Linux glibc `.deb`/`.rpm` packages with sound under `packaging/linux/`.
- The only reason [phase-09.md](../task_list/phase-09.md) lists `Depends on: P8-19` is to serialize edits to shared files: `.github/workflows/release.yml`, `docs/tech/workflow.md`, `docs/tech/decisions.md`, `docs/site/src/**`, and `README.md`.

Doing `P8-20` before `P8-19` is completely safe (and avoids waiting on any Windows runner or SignPath decision), as long as only one of the two cards is merged at a time and the second merges `origin/main` before finishing.

## Code signing at no cost

### Windows: SignPath Foundation and paid alternatives

Checked on **2026-12-19**:

- **SignPath Foundation** ([signpath.org](https://signpath.org/), [OSS conditions](https://signpath.org/terms.html), [GitHub Actions docs](https://docs.signpath.io/trusted-build-systems/github)) is the only realistic free code-signing program for open-source Windows binaries.
  - **Requirements oXySol already meets:** MIT license (OSI-approved, no commercial dual-licensing), no proprietary code, no malware/hacking tools, actively maintained, public GitHub repository, GitHub-hosted CI runners, and `winresource` product/version metadata already embedded by [`build.rs`](../../build.rs) (product name `oXySol`, company `oXyFlow`, file/product version from `OXYSOL_VERSION`).
  - **Requirements oXySol does NOT meet yet:**
    1. *Already released in the form to be signed:* SignPath requires installers/binaries to already be publicly released in the form that will be signed. `P8-19` must ship unsigned installers first.
    2. *Verifiable reputation:* SignPath explicitly states it cannot sign executables "based on source code that nobody knows" and reviews project reputation manually with no right of appeal. On 2026-12-19, `beoArcha/oXyFlow.Solitaire` was created on `2026-11-10` with **9 stars and 0 forks** — acceptance is uncertain right now.
    3. *Website/policy obligations:* a "Code signing policy" section on the homepage and download page with the required attribution (`Free code signing provided by SignPath.io, certificate by SignPath Foundation`), explicit team roles (Authors, Reviewers, Approvers), and a privacy policy statement (oXySol makes no network requests, so the suggested sentence fits directly).
  - **CI work:** install the SignPath GitHub App, add `SIGNPATH_API_TOKEN` secret and organization ID variable, upload the unsigned artifact with `actions/upload-artifact`, and submit it with [`signpath/github-action-submit-signing-request`](https://github.com/signpath/github-action-submit-signing-request) (latest release tag `v2`, 2025-10-23, [releases](https://github.com/signpath/github-action-submit-signing-request/releases)). **Every release requires manual approval** in SignPath's web UI before signing completes, so releases stop being fully hands-off.
- **Paid alternatives (ruled out by `T-57`):** Azure Artifact Signing (formerly Trusted Signing) requires a paid subscription (no free OSS tier); SSL.com eSigner offers only a 30-day free trial before paid fees.

**Choice:** ship Windows installers **unsigned** in `P8-19`. On the install page (`P8-25`), explain the Microsoft Defender SmartScreen prompt ("Windows protected your PC" → **More info** → **Run anyway**) and how to verify `SHA256SUMS` / `gh attestation verify`. Apply to SignPath Foundation as a separate step after `P8-19` ships and the repository gains adoption.

### macOS: unsigned experience and Homebrew quarantine behavior

- There is **no free alternative** to the paid Apple Developer Program (US$99/year) for Developer ID signing and notarization.
- On Apple Silicon (`aarch64-apple-darwin`), the kernel requires every Mach-O executable to carry at least an **ad-hoc signature**; the macOS linker produces one automatically (verify with `codesign -dv` in `P8-21` CI). An ad-hoc signature lets the binary run locally, but does **not** satisfy Gatekeeper for browser downloads.
- **What the player sees without signing:**
  - Opening a downloaded unsigned `.pkg` or extracted binary tagged with `com.apple.quarantine` triggers Gatekeeper: *"cannot be opened because Apple cannot check it for malicious software"* or *"cannot be opened because the developer cannot be verified"* ([Apple Support 102445](https://support.apple.com/en-us/102445), checked 2026-12-19).
  - The install page must give the two supported steps: open **System Settings → Privacy & Security → Open Anyway**, or strip the attribute in Terminal with `xattr -d com.apple.quarantine <path>`.
- **Does a Homebrew tap avoid the warning?**
  - **Custom tap *formula* (`brew install`):** **Yes**, for the CLI binary — Homebrew downloads formula tarballs without attaching the browser's `com.apple.quarantine` attribute, and Apple Silicon accepts the ad-hoc signature.
  - **Homebrew *cask* (`brew install --cask`):** **No** — Homebrew applies `com.apple.quarantine` to casks so Gatekeeper evaluates them, removed `--no-quarantine`, and rejects unsigned casks from official taps ([Acceptable Casks](https://docs.brew.sh/Acceptable-Casks), checked 2026-12-19).

## Windows on ARM64 on GitHub's free runners

**Yes.** GitHub provides native ARM64 Windows standard hosted runners (`windows-11-arm`) **free and unlimited for public repositories** ([GitHub-hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), [about GitHub-hosted runners](https://docs.github.com/en/actions/using-github-hosted-runners/about-github-hosted-runners), checked 2026-12-19):

| Label | Architecture | Public repo specs | Cost (public repo) |
|---|---|---|---|
| `windows-11-arm` | `arm64` | 4 vCPUs, 16 GB RAM, **14 GB SSD** | Free |
| `ubuntu-22.04-arm` | `arm64` | 4 vCPUs, 16 GB RAM, **14 GB SSD** | Free |
| `ubuntu-24.04-arm` | `arm64` | 4 vCPUs, 16 GB RAM, **14 GB SSD** | Free |

`windows-11-arm` can natively compile `aarch64-pc-windows-msvc`, build the ARM64 Inno Setup installer, run silent install, execute `oxysol --version`, and run silent uninstall in CI. Because the runner has **14 GB SSD**, keep `CARGO_INCREMENTAL=0` and avoid leaving extra build artifacts or caches around during the release job.

## Summary of choices

| Area | Choice | Runner / CI | Start method | Signing |
|---|---|---|---|---|
| Release asset list | Drop 4 normal archives; bundle SBOMs into `oxysol-<tag>-sboms.tar.gz` + attest all artifacts and SBOMs; fix `cargo-about` target filtering | Existing `release.yml` | — | SLSA provenance attestations |
| Windows (x86-64, ARM64) | **Inno Setup 7.1.1** (`PrivilegesRequired=lowest`, optional `PATH` and per-user card font) + `-portable.zip` | `windows-latest` & `windows-11-arm` (free) | Start menu entry (console window) + optional `PATH` | **Unsigned** in `P8-19`; optional SignPath Foundation application later |
| Linux (x86-64, ARM64) | **nFPM v2.49.2** (`.deb` + `.rpm` with ALSA, `glibc 2.35` baseline) + static musl `-portable.tar.gz` (no sound) | `ubuntu-22.04` & `ubuntu-22.04-arm` (free); test in clean Docker containers | Desktop menu (`Terminal=true`) + `PATH` (`/usr/bin/oxysol`) | Unsigned (checksums + attestations) |
| macOS (ARM64) | **Unsigned `.pkg`** (`pkgbuild` / `productbuild`) + `-portable.tar.gz` + optional custom Homebrew tap **formula** | `macos-latest` (free) | `PATH` (`/usr/local/bin` or `/opt/homebrew/bin`) | **Unsigned** (ad-hoc Mach-O signature only) |
| Order of `P8-19` / `P8-20` | **`P8-20` can run before `P8-19`** (no technical dependency; serialize merges only) | — | — | — |

## Open questions for the owner

1. **Card order:** Should `P8-20` (Linux `.deb`/`.rpm` with sound) run before `P8-19` (Windows ARM64 + Inno Setup)? This analysis confirms nothing blocks that order.
2. **SBOM bundling:** Move the per-target `.sbom.cdx.json` files into one `oxysol-<tag>-sboms.tar.gz` archive (plus attestations), or keep individual loose `.sbom.cdx.json` files on the GitHub Release?
3. **Homebrew tap:** Do you want to create and maintain a separate `beoArcha/homebrew-tap` repository with a CLI formula (to give Homebrew users a quarantine-free install path without a paid Apple certificate)?
4. **SignPath Foundation:** After `P8-19` ships unsigned Windows installers, do you want to apply to SignPath Foundation (which requires a "Code signing policy" page, manual approval per release, and accepts projects based on reputation)?
5. **Linux package metadata:** What maintainer name and email address should go in `packaging/linux/nfpm.yaml` (required by `.deb` and good practice for `.rpm`)?
6. **Windows installer defaults:** Should the optional `PATH` and optional `oXySol Mono` card font checkboxes in Inno Setup be **on** or **off** by default?
7. **`THIRD-PARTY-LICENSES.md` fix:** Fix the cross-target crate leak in `cargo-about` during `P8-19`/`P8-20`, or track it as a small separate PR?
