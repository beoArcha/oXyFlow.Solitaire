# Workflow

Contract for branches, checks, workflows and releases. Decisions: `decisions.md` (R-07, R-16,
R-17, T-19, T-21, T-22, T-23). Gates: [the quality gates](architecture/tooling.md#quality-gates).

## Contents

- [Branches and pull requests](#branches-and-pull-requests)
- [Local checks](#local-checks)
- [Workflows](#workflows)
- [Release workflow](#release-workflow)
- [Release files and packaging](#release-files-and-packaging)
- [Player site](#player-site)
- [Versions (T-21, R-23)](#versions-t-21-r-23)
- [One-time setup (repository owner)](#one-time-setup-repository-owner)
- [Parallel work and shared files](#parallel-work-and-shared-files)
- [Translations](#translations)
- [Worktrees](#worktrees)
- [Local setup on Windows](#local-setup-on-windows)
- [Limitations](#limitations)

## Branches and pull requests

Branch naming, pull request titles, and the rule that agents never push to `main` or `release` and
never enable auto-merge live in [AGENTS.md](../../AGENTS.md#workflow).

- A pull request that stands alone is squash-merged by GitHub auto-merge (decided in O-50). After the review the
  orchestrator runs `gh pr merge <n> --squash --auto`; GitHub merges once the branch is up to date with `main` and the
  required checks `check`, `check-windows`, `deny` and `site` pass.
- Several reviewed pull requests at once go in as a stack (T-108), see
  [Stacks of pull requests](#stacks-of-pull-requests).
- CodeRabbit is an advisory reviewer (O-197): it reviews only when the orchestrator comments
  `@coderabbitai review` on a PR, so its open-source allowance (1 to 10 reviews an hour) is not spent on
  documentation PRs, and auto-merge never waits for it. Its settings and per-path instructions are in
  `.coderabbit.yaml`.
- Who reviews whom, and which changed tests the owner sees before the merge, is in T-127.
- Nothing is pushed to `main` or `release` by hand (only the `promote` job pushes to `release`).

### When `main` is red

If `main.yml`'s `check` fails on Ubuntu or Windows, `promote` does not run, so `release` stays pinned at the last
green commit. Stop merging further pull requests in the same area, open a revert or urgent fix pull request
immediately, and do not dispatch `release.yml` while `origin/main` and `origin/release` differ without knowing why.

### Stacks of pull requests

`main` requires an up-to-date branch, so pull requests merged one by one each wait for a CI round of their own. A stack
(`main` ← PR 1 ← PR 2 ← …) needs one round, because the checks of all its pull requests run side by side. Only the
orchestrator builds and merges stacks; an agent opens its pull request to `main` as always.

1. Review each pull request first. Squash its branch by hand to **one commit**, titled like the pull request, and rebase it
   on the branch below: `git rebase --onto <branch below> <old base>`. With one commit per branch, git recognises a change
   that is already in `main` and skips it, so a squash merge breaks nothing above it.
2. Push with `--force-with-lease` at once and run the tests on the new top beside CI (T-127).
3. Set the base of the pull request to the branch below and register the stack, bottom first:
   `gh api --method POST repos/{owner}/{repo}/stacks --input -` with `{"pull_requests": [1, 2]}`. A later one goes on top with
   `POST .../stacks/<number>/add`. GitHub then runs `pr.yml` for every layer as if it targeted `main`.
   A layer that was opened before the stack and shows no run gets one after `gh pr close` and `gh pr reopen`.
4. When the required checks of every layer are green, merge the top one with the squash method:
   `gh api --method PUT repos/{owner}/{repo}/pulls/<top>/merge-async -f merge_method=squash -f sha=<head>` (`gh pr merge` refuses a
   stack). GitHub merges it and everything below it at once, or nothing. A cancelled run beside a green one blocks the merge: rerun it. Auto-merge does not work for a stack. Merging only a lower part sends the layers above
   through CI again.

## Local checks

The dev profile keeps only line tables (`debug = "line-tables-only"` in `Cargo.toml`), so a panic still
names the file and the line. A debugger that needs the full information gets it back with
`CARGO_PROFILE_DEV_DEBUG=2`.

| Command | What it runs | CI |
|---|---|---|
| `cargo xtask check --quick` | fmt check, `mst check`, Clippy (`--workspace --all-targets --features xtask/art -D warnings`), `cargo check -p oxysol-tui --all-targets` without `dev`, `lint`, `cargo test --workspace --features xtask/art --tests` (no doc tests), then the bridge steps: `mcp`, `dev-bridge`, `mcp-build` and `dev-mcp-live` | run before opening a PR |
| `cargo xtask check --pr origin/main` | a documentation-only change runs only `cargo xtask docs`; otherwise fmt, `mst check`, Clippy (`--features xtask/art`), `tui-check` without `dev`, `lint`, and then: when every package is affected, `--workspace --features xtask/art --tests` plus the bridge steps; when specific packages are affected, `architecture` and `e2e` (`--features xtask/art`), the tests of each affected package (`oxysol-tui` once with `dev`, `oxysol-audio` with `device`, `xtask` with `art`, `oxysol` with `--lib --bins --test integration`), and the bridge steps if `oxysol` is affected (or only `mcp-build` and `dev-mcp-live` if `oxysol-mcp` is affected without `oxysol`) | `pr.yml` |
| `cargo xtask docs` | runs `node build/check-docs.js`: conflict-marker and decision-ID checks and a relative-link check over `docs/**/*.md`, `README.md` and `AGENTS.md`, without `docs/site/src/` (anchors are not checked) | docs-only PRs (run directly without compiling Rust), local |
| `cargo xtask check` | everything: fmt, `mst check`, Clippy (`--features xtask/art`), `tui-check` without `dev`, `lint`, `cargo test --workspace --features xtask/art` (including doc tests), the bridge steps (`mcp`, `dev-bridge`, `mcp-build`, `dev-mcp-live`), then `sync-metadata --check` | `main.yml` on Linux, Windows, macOS (`check-macos`, not gating `promote`) |
| `cargo xtask lint` | source lints (LOC, nesting, CCN, comments, error arms, error types, wildcard arms, duplication) plus conflict markers and decision IDs across tracked text files, with `lint-exceptions.toml` applied | static gate of every `check` mode |
| `cargo xtask fonts` | validates `assets/cards/codepoints.toml` and glyph filenames, then runs `xtask/fonts/build_font.py` (Python 3.11+ with `fontTools` and `skia-pathops`) to build `assets/fonts/oXySolMono-Regular.ttf`, `assets/fonts/oXySolSymbols-Regular.ttf` and `target/fonts/preview.html` | authoring |
| `cargo xtask sync-metadata [--check]` | syncs `[workspace.package]` fields in `Cargo.toml` from `metadata.toml`; `--check` writes nothing and fails if out of sync | full `check`, version bumps |
| `cargo xtask version [--base \| --tag]` | prints the effective version (default), the version in `metadata.toml` (`--base`), or the release tag `v<version>` (`--tag`) | `release.yml`, `site.yml`, local |
| `cargo xtask release <name \| package-name \| files \| portable-marker \| sums \| licenses \| sbom \| sbom-bundle>` | shared release helpers: archive names and stems, Linux `.deb`/`.rpm`, Windows `.exe` and macOS `.pkg` names, archive file list, `oxysol.portable` marker, `SHA256SUMS`, single-target `THIRD-PARTY-LICENSES.md`, version-stamped CycloneDX SBOM, and `oxysol-<tag>-sboms.tar.gz` bundle | `release.yml`, `build/portable.*`, `build/linux-package.sh`, `build/windows-installer.ps1`, `build/macos-package.sh`, local |
| `cargo xtask mst fmt [--check]` | formats every `.mst` sheet under `assets/audio/`; `--check` writes nothing, names each unformatted file and fails | authoring |
| `cargo xtask mst build` | parses and checks every `.mst` sheet, writes sibling `.mid` files and regenerates `assets/audio/manifest.toml` (writes nothing on error; idempotent) | authoring |
| `cargo xtask mst check` | checks `.mst` formatting, rules, compiled `.mid` bytes, SHA-512 hashes, `assets/audio/manifest.toml` and orphans without writing | static gate of every `check` mode |
| `cargo xtask mst render <file.mst> [--style <id>]` | renders the sheet in every style (or `--style <id>`) to 16-bit 44100 Hz mono WAV under `target/audio/` and prints per-file and per-section metrics | authoring |
| `cargo xtask affected --base origin/main` | prints the affected packages (`*` means all, `docs` means documentation-only) | used by `check --pr` |
| `cargo xtask report` | prints the last check result as Markdown (including the `## Check result` heading); paste it into the PR | run after `check` |
| `cargo xtask-art icon [--check]` | builds the application icons from SVG sources; `--check` verifies without writing | authoring |
| `cargo xtask-art curated-seeds` | scans and prints curated seed candidates for the catalog | authoring |
| `cargo xtask-art win-levels` | measures how hard the wins of every set of rules are and writes the limits of the five levels, `limits.toml` and `limits.rs` under `crates/core/src/curated/`; run it in a release build | after a change to a solver, a budget, a rule option or the rule hints |
| `cargo xtask-art scenarios [--viewport <cols>x<rows>]... [--out <dir>] [--strict] [<name>...]` | builds `oxysol` with `--features dev-bridge` and runs `dev/scenarios/*.jsonl` at `80x24`, `100x30`, `120x40` and `160x50` into `target/scenarios/` (a viewport below the minimum grid is skipped for a scenario that opens entries by id); `--strict` passes `--dev-strict` through | after a change to the interface |
| `cargo xtask-art locale-diff [<lang>] [--ref <git-ref>]` | missing, extra and placeholder-mismatched keys against `en-US` (from the working tree or `--ref <git-ref>`) | translations |
| `cargo xtask-art screenshots` | regenerates the SVG screenshots and animations of the player site (see "Player site") | run by hand; commit the result |
| `cargo xtask-art site-pages` | writes the generated controls page, the rules list page and one rules page per game family for every offered language, with their `SUMMARY.md` entries under `docs/site/src` (see "Player site"); a unit test fails on a stale page and names the command | run after a change to the help window, keys, rules or rule options; its test runs in every check |
| `cargo xtask preflight [--card <ID>] [--base <ref>] [--ci]` | fetches `origin` (prints a note and continues if offline); reports how far the branch is behind and ahead of `<base>` (default `origin/main`, warning when behind); runs the conflict-marker and decision-ID lints; with `--card`, warns about changed files that the card's `Files` line does not name; `--ci` then runs `check --pr <base>` | run before `check --quick` (see "Before you open a PR") |
| `cargo xtask worktrees [--remove [--force]]` | lists every worktree with its state (`main`, `merged`, `open`) and the orphan folders git no longer knows; `--remove` deletes the clean merged ones and prunes; a dry run without it | run by hand (see "Worktrees") |

Since P8-45 the `dev-bridge` step runs only the tests that the default build does not have: the
`dev_bridge` module, the command-line tests of the script flags in `src/cli/dev_script_tests.rs` and
`tests/integration/dev_bridge*.rs`. The feature is `dev-bridge`; since P8-86 the game has no MCP
server of its own, so the old in-game MCP integration tests are gone. The `mcp` step runs
`cargo test -p oxysol-mcp` (every test target, so the `main.rs` test runs too), the `dev-bridge` step
runs the game's bridge tests, `mcp-build` builds `oxysol` with `--features dev-bridge`, and the
`dev-mcp-live` step runs the ignored `oxysol-mcp` tests against the built program with `OXYSOL_GAME`
set to it. It no longer repeats the `oxysol-tui` tests, which the workspace run builds with `dev`
anyway and which `check --pr` names for a single package. The three bridge test steps (`mcp`,
`dev-bridge`, `dev-mcp-live`) count their passed tests and fail below the numbers in
`xtask/src/check/bridge.rs`, so a filter that matches nothing cannot turn one into a step that passes
without running anything; a new bridge test needs no change there. The `tui-check` step
(`cargo check -p oxysol-tui --all-targets`) keeps proving that the package builds without `dev`.

### Where tests live

A change of documentation only runs none of them: `check --pr` then runs just `cargo xtask docs`.

- Unit tests: next to the code (`tests.rs`, `*_tests.rs`); run in every workspace test step.
- Crate integration tests: `crates/<crate>/tests/` (the public API of one crate); run for the affected package in `check --pr` and in the workspace step of `check` and `--quick`.
- Workspace integration tests: `tests/integration/` (cross-crate journeys, real SQLite); the `dev_bridge*` ones run only in the dev-bridge step.
- Architecture tests: `tests/architecture/` (dependency and source boundaries); run in every `check` except documentation-only `check --pr`.
- E2E tests: `tests/e2e/`; they run the built binary as a child process, which never starts the terminal interface, and the journeys of [ui-test-plan.md](ui-test-plan.md) in-process on the real `App` and a real SQLite file; run in every `check` except documentation-only `check --pr`.
- Doc tests: run only in the full `cargo xtask check` (`--quick` and `--pr` pass `--tests`).
- Ignored benchmarks: `crates/core/tests/solver_perf.rs` and its peers; run by hand with `--ignored`.

### Before you open a PR

Run `cargo xtask preflight --card <ID>` first. It fetches `origin`, warns when the branch is behind
`origin/main` (then run `git merge origin/main`), runs the marker and decision-ID lints, and warns about
changed files the card does not name; only lint errors or an unknown card make it fail. Then run
`cargo xtask check --quick`. For a change that touches only docs or a small part of the code, `cargo xtask
check --pr origin/main` is the same gate CI runs (`preflight --ci` runs it after the preflight).

Affected packages (T-22): `crates/audio` selects `oxysol-audio`, `oxysol` and `xtask`; `crates/core` selects `oxysol-core`, `oxysol-tui` and `oxysol`, and also `xtask` for the game family, variant and rule-option sources the generated site pages are made from;
`crates/mst` selects `oxysol-mst`; `crates/music` selects `oxysol-music`, `oxysol-audio`, `oxysol` and `xtask`; `crates/tui` selects `oxysol-tui` and `oxysol`, and also `xtask` for the files the generated site pages are made from (the help window and its key sections, the key table and shown key names, action and screen labels, the screen list, the How to play content, option labels and default settings);
`docs/site/src/` selects `xtask`; `src/` and `tests/` select `oxysol`; `dev/mcp-server/` selects `oxysol-mcp` (its tests plus the live
game tests);
`dev/snapshot/` selects `oxysol-snapshot`, `oxysol` and `xtask`; `xtask/` selects `xtask`; `metadata.toml` selects `xtask` and
`oxysol`; `assets/audio/` selects `oxysol` and `xtask`. `check --pr` tests `oxysol-audio` with `--features device`, so its
`Player` tests also run for a change to that crate alone. `Cargo.toml`, `Cargo.lock`,
`rust-toolchain.toml`, `clippy.toml`, `.cargo/`, `.github/`, `locales/` and other paths under
`assets/` select every package. A change that touches only `*.md`, `docs/**` (not `docs/site/**` and not
`docs/tech/curated-seeds.md` or `dev/scenarios/README.md`, which Rust tests read), `LICENSE` or
`.github/pull_request_template.md` is documentation-only (`assets/fonts/NOTICE.md`, `assets/snapshot/guide.md` and
`assets/snapshot/rules/*.md` stay under `assets/` and trigger every package). The path rules live once in
`.github/actions/detect-docs-only/docs-only.json`, shared by `xtask/src/affected.rs` and
`.github/actions/detect-docs-only/detect.js`. `affected` prints `docs`, and `check --pr` runs only
`cargo xtask docs` (`node build/check-docs.js`). In `pr.yml`, both `check` and `check-windows` run
`detect-docs-only` with Node before `rust-cache`: on a documentation-only PR, neither job restores the Rust cache or
compiles anything (`check` runs `node build/check-docs.js`, while `check-windows` skips the Rust steps and reports
success under its required check name). `detect-docs-only` compares against `git merge-base origin/<base> HEAD` with
`--no-renames` and fails safe (`docs=false`, full check) on an empty diff, any deletion, rename, copy or unknown status,
any non-documentation path, or any git error.
A PR that also touches any other file runs the full gate.

The commands that need the application crates or the SVG renderer (`icon`, `locale-diff`, `screenshots`,
`curated-seeds`, `win-levels`, `scenarios`, `site-pages`) are behind the `art` feature of `xtask`, so the other commands build in
seconds: run them as `cargo xtask-art <command>` (alias of `cargo run -p xtask --features art --`).

## Workflows

| File | Trigger | Runs |
|---|---|---|
| `.github/workflows/pr.yml` | pull request to `main` opened, updated or reopened | runs `detect-docs-only` (Node, no Rust build, reading `.github/actions/detect-docs-only/docs-only.json` against `git merge-base origin/<base> HEAD` with `--no-renames`, failing safe to full check) in both `check` and `check-windows`. On a documentation-only PR, neither job restores the Rust cache or compiles anything: `check` runs `node build/check-docs.js` and `check-windows` skips the Rust steps and reports success. Otherwise `check` and `check-windows` restore the rust cache (`save-if: false`; `check-windows` sets `shared-key: check` to reuse `main.yml`'s Windows cache) and run `cargo xtask check --pr origin/<base>`, plus Clippy and the `not_built` tests without `audio` on Ubuntu (`--no-default-features`). A newer push cancels the older run of the same PR. A separate `deny` job runs `cargo deny --locked check licenses advisories sources bans` (`deny.toml`, T-37); a `site` job always runs the tests of the site scripts, the documentation-only detector and docs checker tests, and the wiki and README link check, and builds `docs/site` and checks internal links when the PR touches `docs/site/**` |
| `.github/workflows/main.yml` | push to `main`, manual dispatch | `check` runs `cargo xtask check` on Ubuntu and Windows, plus the no-sound Clippy and the `not_built` tests that exist only without `audio`, on Ubuntu; `promote` (main only) needs `check`. It saves the Ubuntu and Windows rust caches |
| `.github/workflows/macos.yml` | push to `main`, manual dispatch | `check-macos` runs `cargo xtask check` on macOS and saves the macOS rust cache (`shared-key: check-macos`); concurrency group `macos-main` runs one at a time and keeps only the latest waiting run, so runs do not pile up (see "macOS and jobs that never started"). No nightly schedule is configured because every push to `main` already runs the full macOS check and `release.yml` checks macOS before publishing |
| `.github/workflows/install-scripts.yml` | pull request to `main` and push to `main` touching `build/**`, `packaging/**`, `rust-toolchain.toml` or the workflow itself; manual dispatch | non-required: `install-scripts-lint` runs `build/lint-scripts.sh` (`sh -n` and ShellCheck on the POSIX scripts it lists), `build/lint-scripts.ps1` (PSScriptAnalyzer on the PowerShell scripts it lists, all of them before it decides the exit code), and `build/install.sh --list` under a minimal `PATH` without `pkg-config` or ALSA headers (verifying `libasound2-dev` and `pkg-config` are listed, and neither is listed with `--no-audio`, with no container registry pull); `install-scripts` runs `install.sh`/`install.ps1` `--check` and `--list` (including `--no-audio` on Linux) plus `build/test-build-dev.sh`/`build/test-build-dev.ps1` (`build-dev` with a stand-in `cargo`) on Ubuntu, macOS and Windows |
| `.github/workflows/release.yml` | manual dispatch only (R-20), inputs `stable` (default `false`) and `dry_run` (default `false`) | `guard`, `check`, `tag`, `stabilize`, `build`, `test-linux-packages`, `test-windows-installers`, `test-macos-package`, `package`, `publish`, `site` (see "Release workflow") |
| `.github/workflows/site.yml` | manual dispatch only, optional input `tag` | redeploys the player site to GitHub Pages without running a release build (see "Redeploying the site without a release") |

Every workflow is thin (T-105): it holds the triggers, permissions, matrix, values and the list of steps, and each step
calls an action or a script. Steps that only CI needs and several jobs share are composite actions in `.github/actions/`:
`detect-docs-only`, `install-alsa`, `setup-mdbook` (the pinned mdBook and its SHA-256), `promote-release` (the deploy-key
push of `promote`), and the release actions below. What a person can run on their own computer is a script in `build/`:
`check-no-audio.sh` (Clippy and the `not_built` tests without `audio`), `check-docs.js` (conflict-marker, decision-ID
and relative-link checks for documentation without compiling Rust), `site-tag.sh` (the tag of the player site),
`lint-scripts.sh` and `lint-scripts.ps1`, and `test-build-dev.sh` and `test-build-dev.ps1`.

`promote` runs one at a time and is never cancelled. It stops when `release` already contains the
commit. Otherwise it pushes the tested commit to `release` over SSH with the deploy key from the
secret `RELEASE_DEPLOY_KEY`, as a plain push (no force), so an old run cannot move `release`
backwards. It starts no release: building and publishing is the owner's decision (R-20).

If the secret is empty, `promote` fails with a message that points here.

### macOS and jobs that never started

`promote` waits for `check` (Ubuntu and Windows) only. `check-macos` runs in its own workflow
(`.github/workflows/macos.yml`) after every push to `main` and on manual dispatch, so a macOS runner
timeout never turns a `Main` run red or holds back `promote`. A real macOS test failure still makes the
`macOS` run red in `gh run list`. Concurrency group `macos-main` lets a started run
finish and keeps only the latest waiting one during a wave of merges; if a waiting run is replaced, that
intermediate commit loses its own macOS result, so bisecting a later macOS failure needs one extra step. No nightly
schedule is configured because every push to `main` already runs the full macOS check and nothing ships
unchecked on macOS: `release.yml` runs `check` on macOS before it publishes anything.

Hosted macOS runners sometimes never start a job. Such a job is cancelled after about 15 minutes with an
empty runner name and no steps. That is infrastructure, not code. Tell the two cases apart with:

```sh
gh api repos/beoArcha/oXyFlow.Solitaire/actions/runs/<run-id>/jobs \
  --jq '.jobs[] | {name, conclusion, runner_name, steps: (.steps | length)}'
```

A job with `"runner_name": ""` and `"steps": 0` never started: re-run the failed jobs of that run once:

```sh
gh run rerun <run-id> --failed
```

If the job has steps, a test failed: read the log (`gh run view <run-id> --log-failed`) and fix the code.
The re-run does not touch `promote`, which already ran when Ubuntu and Windows passed. There is no automatic
re-run: a run cannot re-run itself while it is still in progress.

## Release workflow

Start it from the Actions tab ("Release", "Run workflow", branch `release`) or with:

```sh
gh workflow run release.yml --ref release
```

`release.yml` runs one at a time (`concurrency: release`, never cancelled). It delegates repeated CI setup
to composite actions under `.github/actions/` (`setup-release-tools`, `resolve-tag`, `attest`),
target build and archiving to `build/portable.sh` and `build/portable.ps1`, and shared naming,
file-list, license, SBOM and checksum logic to `cargo xtask release`. Its jobs:

1. `guard` fails unless the ref is `refs/heads/release` (skipped for `dry_run: true`).
2. `check` runs `cargo xtask check` on Ubuntu, Windows and macOS (skipped for `dry_run: true`).
3. `tag` checks out the full history and runs `.github/actions/resolve-tag`, computing the tag with
   `cargo xtask version --tag` (`v<major>.<minor>.<patch>`, see Versions). On a dry run it skips
   remote tag and release checks; otherwise:
   - a tag at a different commit fails the run;
   - a tag at this commit with a GitHub Release already present is a notice, and the run ends
     without publishing (the same commit was already released); but with `stable: true` and an existing
     pre-release, the `stabilize` job turns that pre-release into a full release;
   - a tag at this commit without a Release (a previous run stopped before publishing) is
     published again on the same tag.
4. `build` checks out the full history (the version needs it), sets up the target and pinned tools
   (`cargo-about@0.9.3`, `cargo-cyclonedx@0.5.10`, plus `musl-tools` on Linux musl or
   `pkg-config`/`libasound2-dev` on Linux glibc) via `.github/actions/setup-release-tools`, and runs:
   - `build/windows-installer.ps1 -WithPortable -WithSbom` for `x86_64-pc-windows-msvc`
     (`windows-latest`) and `aarch64-pc-windows-msvc` (`windows-11-arm`), producing the per-user
     Inno Setup `7.1.1` installer `oxysol-<tag>-windows-{x64,arm64}-setup.exe` (no normal Windows
     archive), the `-portable.zip` archive and the target SBOM;
   - `build/macos-package.sh --with-portable --with-sbom` for `aarch64-apple-darwin`
     (`macos-latest`), producing the unsigned `oxysol-<tag>-macos-arm64.pkg` (no normal macOS
     archive; installs `/Applications/oXySol.app` with an `.icns` icon built from
     `assets/icon/generated/oxysol-256.png`, binary to `/usr/local/bin/`, docs and font licenses to
     `/usr/local/share/doc/oxysol/`, font to `/Library/Fonts/`), `-portable.tar.gz` and the target
     SBOM;
   - `build/portable.sh` with `--no-default-features --with-sbom` (portable only, no normal
     archive) for `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl` (static, no sound);
   - `build/linux-package.sh --with-sbom` for `x86_64-unknown-linux-gnu` (`ubuntu-22.04`) and
     `aarch64-unknown-linux-gnu` (`ubuntu-22.04-arm`), producing `.deb` and `.rpm` packages with
     ALSA sound (glibc 2.35 baseline) via checksum-verified nFPM `v2.49.2` and
     `packaging/linux/nfpm.yaml`.
   Archives, packages, installers and the target's SBOM JSON are uploaded as workflow artifacts
   named `archive-<target>`. `THIRD-PARTY-LICENSES.md` is generated per target by `cargo xtask
   release licenses`, which rewrites a temporary copy of `about.toml` to list only that target and
   runs `cargo-about` with the build's features. Each CycloneDX 1.5 SBOM is generated by `cargo
   xtask release sbom` with `cargo-cyclonedx`, stamping the release version (instead of the minor
   version in `Cargo.toml`) onto workspace `oxysol*` components and their internal `dependencies[]`
   references. `tag` and `build` use no rust cache: published binaries come from clean builds; only
   `check` reads the cache of `main`.
5. `test-linux-packages` runs `build/test-linux-package.sh` in clean containers for both x86-64 and
   ARM64 (`ubuntu:22.04`, `ubuntu:24.04`, `debian:12`, `debian:13`, `fedora:44`, `fedora:45`), each
   with a timeout: install, dependency check, `oxysol --version`, `ldd` (`libasound.so.2`),
   installed files check, a bounded PTY check verifying `oxysol` starts without a sound device and
   reports it, and removal.
6. `test-windows-installers` runs `build/test-windows-installer.ps1` on `windows-latest` and
   `windows-11-arm`: seeds data in `%APPDATA%\oXyFlow\oXySol\data`, silently installs the `.exe`,
   verifies files, absence of `oxysol.portable`, Installed apps entry, Start menu shortcut, absence
   of the optional desktop shortcut by default, `HKCU\Environment\Path`, per-user font registration
   and `oxysol.exe --version`, upgrades in place (confirming a foreign `oXySol.lnk` survives
   when the previous install did not select `desktopicon`, then enabling, keeping, and unticking
   the desktop shortcut), silently uninstalls, verifies removal including the shortcuts and `PATH`
   without touching an unrelated shortcut, confirms the seeded data survived, and checks
   `-portable.zip`.
7. `test-macos-package` runs `build/test-macos-package.sh` on `macos-latest`: installs with
   `sudo installer -pkg ... -target /`, verifies files, `/Applications/oXySol.app` (`plutil -lint`,
   metadata, icon format, arm64 Mach-O launcher and its ad-hoc signature, `launch-oxysol.command`
   pointing at `/usr/local/bin/oxysol`), and absence of `oxysol.portable`, runs
   `/usr/local/bin/oxysol --version`, checks the ad-hoc signature with `codesign -dv`, checks
   `-portable.tar.gz`, uninstalls (`pkgutil --forget com.oxyflow.oxysol` and removes
   `/Applications/oXySol.app` and installed files), and verifies nothing is left. The test does not
   open a Terminal window.
8. `package` downloads every `archive-*` artifact, packs all 7 per-target SBOM JSON files into
   `oxysol-<tag>-sboms.tar.gz` (`cargo xtask release sbom-bundle --remove-sources`, unpacking into
   `oxysol-<tag>-sboms/`), writes `SHA256SUMS` (`cargo xtask release sums`), attests the build
   provenance of every release file (`release/*`, including the archives, packages, installers,
   SBOM bundle and `SHA256SUMS`) via `.github/actions/attest` (`actions/attest-build-provenance`;
   this job alone has `id-token: write` and `attestations: write`), and uploads the complete
   directory as the `release-files` artifact. Verify a download with
   `gh attestation verify <file> --repo beoArcha/oXyFlow.Solitaire`.
9. `publish` (skipped for `dry_run: true`) downloads `release-files`, creates the tag on the tested
   commit and a GitHub Release with every file in `release/*`. It is a pre-release unless `stable`
   is set. It fails when the release already exists: published assets are never edited, replaced or
   re-uploaded (no `--clobber`). To change a release, publish a new version.
10. `site` (skipped for `dry_run: true`) builds `docs/site` with a pinned mdBook (v0.4.52, SHA-256
   checked) after the tests of its scripts, puts the version, the sizes and the links of the files of this release into the
   download page of every language (it fails when a file is missing), checks the internal links, and deploys
   GitHub Pages. It uploads and deploys the Pages artifact as `github-pages-${{ github.run_attempt }}` so rerunning the
   job in the same run does not collide with an earlier attempt's artifact, and shares the `github-pages` concurrency
   group (`cancel-in-progress: false`) with `site.yml`. Lock order is strictly `release` then `github-pages`
   (`site.yml` never takes `release`), so the two workflows cannot deadlock; running deployments are never cancelled,
   though GitHub Actions keeps only one pending job per concurrency group and cancels the older pending job if a third
   arrives. The link points at the release that this run just published, so it is always the
   newest build, pre-releases included (`/releases/latest` ignores them).

Tag: `v<major>.<minor>.<patch>`, the same for a pre-release and a stable release (T-21).

To test packaging on any branch without creating a tag, release or site deployment:

```sh
gh workflow run release.yml --ref <branch> -f dry_run=true
```

When the run is skipped at `tag` or fails before `publish`, `publish` and `site` do not run, so
the site keeps the content of the last successful run.

### The stable release, step by step

A stable version is published directly, never first as a pre-release (T-93). Only the owner decides to publish. Run the
commands in Git Bash, in a clone of the repository, signed in with `gh auth login`.

**Before**

1. **The version.** `metadata.toml` on `main` must hold the minor to release, for example `0.8.0` for a stable 0.8. The pull request
   that closed the phase before set it (R-23, T-111). The last number comes from the count of merges, so the release can be `0.8.94`.

   ```sh
   git fetch origin
   git show origin/release:metadata.toml | grep '^version'
   ```

2. **The tested commit.** After a merge, `main.yml` runs the full check and only then moves `release` to that commit. Wait until
   both lines show the same commit. If they stay different, look at the last run with `gh run list --workflow main.yml --limit 3`.

   ```sh
   git fetch origin
   git rev-parse origin/main origin/release
   ```

3. **No release of this commit yet.** The first command names the newest release, the second the commit it was made from. That commit
   must not be the one from step 2. If it is, merge one more pull request (the last changes of the documents, for example), so
   that the stable release gets a number of its own.

   ```sh
   TAG=$(gh release list --limit 1 --json tagName --jq '.[0].tagName'); echo "$TAG"
   git fetch origin --tags; git rev-parse "$TAG^{commit}"
   ```

4. **A rehearsal** (optional, but useful after a change of the workflow). It builds and tests every file and publishes nothing.

   ```sh
   gh workflow run release.yml --ref release -f dry_run=true
   ```

**Saved data.** If this release adds a game variant, or another stored value an older version cannot read,
raise `user_version` for it before the release: append a migration in `src/storage/schema.rs` (never edit a
released migration; the new migration may be a no-op when only stored values changed) and update the pinned
schema version and variant list in the test `the_stored_variants_belong_to_the_pinned_schema_version`
(`tests/integration/sqlite_storage/files.rs`), which fails until the version and the list move together. An
older game then refuses the file byte for byte untouched instead of misreading it or discarding the saved game.

**The release**

5. Start it, then follow it. Merge nothing until it ends.

   ```sh
   gh workflow run release.yml --ref release -f stable=true
   gh run list --workflow release.yml --limit 1
   gh run watch <run-id> --exit-status
   ```

   If a job fails before `publish`, nothing is public: repair the cause and start again. If only `site` fails, the release is good:
   repair the site and [deploy it alone](#redeploying-the-site-without-a-release) (do not use `gh run rerun` on `release.yml`'s
   `site` job: GitHub Actions fails it with `Multiple artifacts named "github-pages"`).

**After**

6. **The release page.** The release is there, it is not marked as a pre-release, and it is the latest one.

   ```sh
   TAG=$(gh release view --json tagName --jq .tagName); echo "$TAG"
   gh release view "$TAG" --json isPrerelease,assets --jq '.isPrerelease, (.assets | length)'
   ```

   `gh release view` without a tag shows the latest full release, so the first command must print the new tag. The second prints
   `false` and the number of files (see [What a release holds](#what-a-release-holds)).

7. **The files.** Download them to an empty folder; check the sums and where each file was built.

   ```sh
   mkdir ../release-check && cd ../release-check
   gh release download "$TAG" --repo beoArcha/oXyFlow.Solitaire
   sha256sum --check SHA256SUMS
   for file in *; do gh attestation verify "$file" --repo beoArcha/oXyFlow.Solitaire || echo "FAILED: $file"; done
   ```

   Every line of the sums ends with `OK`, and no line says `FAILED`. The loop covers the lists of components
   (`oxysol-<tag>-sboms.tar.gz`) too.

8. **An archive.** Unpack the portable archive of your system. The folder `fonts` holds `oXySolMono-Regular.ttf`,
   `oXySolSymbols-Regular.ttf`, `fonts.tsv`, `OFL.txt` and `NOTICE.md`; `LICENSE` (MIT) and `fonts.ps1` or `fonts.sh`
   sit beside the executable, and `oxysol --version` prints the new version.
9. **The first start.** Start the game from that folder. It asks about the mode for low vision; play a few moves, quit and start it
   again: the main menu offers to resume the game. Then install the game with the installer and start it from the Start menu.
10. **The site.** Open <https://beoarcha.github.io/oXyFlow.Solitaire/install.html> in a private window. It names the new version. Click
    the buttons of your system, and look at the page in one more language.

**Way back from a bad release.** Published release tags and files are immutable and cannot be edited or replaced. Roll forward:

1. Add a warning to the bad release's notes (release notes remain editable under immutable releases). If a prior good
   release exists, point the player site back to it immediately so new players stop downloading the broken build:

   ```sh
   gh workflow run site.yml -f tag=v<previous>
   ```

2. Revert the bad commit (or merge a fix pull request) on `main`, wait until `main.yml` promotes the new commit to
   `release`, and run `release.yml` to publish `v<major>.<minor>.<patch+1>`.
3. Schema migrations in `src/storage/schema.rs` are forward-only: if the bad release bumped `user_version`, older
   releases refuse to open saves written by it untouched, so pointing the site at an earlier tag only protects players
   who have not yet launched the bad release.

**A way out that nobody has tried.** If the commit already has a pre-release, the same command with `stable=true` builds nothing: the
job `stabilize` marks that pre-release as a full release. GitHub's documentation for immutable releases allows changing
`prerelease`, `latest`, title and notes while tags and assets stay locked; this has not been exercised live in this
repository, and the job `site` does not run. Use it only when a new number is not possible.

## Release files and packaging

The release workflow above builds these files. This section says what a release holds, why each tool was chosen, and
what a player sees when installing. The tools were chosen on 2026-12-19 with the versions and licenses of that day
(decisions T-57, T-61 and T-105); the review of the files before the change is in git history.

### What a release holds

Five systems in twelve builds. Only these are built and tested in GitHub CI:

| System | Files | Tested in CI |
|---|---|---|
| Windows x86-64, ARM64 | `oxysol-<tag>-windows-{x64,arm64}-setup.exe`, `oxysol-<tag>-<target>-portable.zip` | silent install, update and removal, saved data kept, on `windows-latest` and `windows-11-arm` |
| Linux x86-64, ARM64 | `oxysol_<version>_{amd64,arm64}.deb`, `oxysol-<version>-1.{x86_64,aarch64}.rpm` with sound; static musl `oxysol-<tag>-<target>-portable.tar.gz` without sound (T-18) | install, `ldd`, start without a sound device and removal in Ubuntu 22.04 and 24.04, Debian 12 and 13, Fedora 44 and 45 |
| macOS ARM64 | `oxysol-<tag>-macos-arm64.pkg`, `oxysol-<tag>-aarch64-apple-darwin-portable.tar.gz` | install, `codesign -dv` and removal on `macos-latest` |

Beside them sit `SHA256SUMS` and one archive with every SBOM, `oxysol-<tag>-sboms.tar.gz`, so that a player looking for
one download sees fourteen files, not twenty. Every file has an attestation. `THIRD-PARTY-LICENSES.md` and each SBOM
list only the crates linked into their target, and the SBOM carries the version of the release. A portable archive
differs from an installed copy only by the file `oxysol.portable` (R-21).

macOS on x86-64, Windows on 32-bit x86 and FreeBSD on x86-64 get only the scripts in `build/`, which a player runs on
their own computer. They are never built or tested in CI, and `build/README.md` says so.

### Why these tools

| System | Tool | Why | How the player starts the game |
|---|---|---|---|
| Windows | Inno Setup 7.1.1 (`packaging/windows/oxysol.iss`) | free for any use, without the maintenance-fee licence of the WiX binaries; per-user install without admin (`PrivilegesRequired=lowest`), per-user font, `PATH` and ARM64 built in; one small script | Start menu entry, optional desktop shortcut (unchecked by default; upgrades remember the choice and unticking removes it), which open their own console window, and `oxysol` on the `PATH`; `PATH` and the card font are on by default (owner, 2026-12-19). Removal keeps `%APPDATA%\oXyFlow\oXySol\data`. |
| Linux | nFPM 2.49.2 (`packaging/linux/nfpm.yaml`), MIT | one file makes both `.deb` and `.rpm` on any runner, without `rpmbuild` and without keys in `Cargo.toml`; the dependencies are written out, not scanned | the desktop menu (`Terminal=true` opens the player's terminal) and `oxysol` on the `PATH` (`/usr/bin`) |
| macOS | `pkgbuild` and `productbuild` (`packaging/macos/{distribution.xml,component.plist,Info.plist,launcher.rs}`) | built into macOS, nothing to install; works without Homebrew; `BundleIsRelocatable=false` keeps updates in `/Applications` | `/Applications/oXySol.app` (arm64 Mach-O launcher opening `launch-oxysol.command` in Terminal with `open -b com.apple.Terminal`, no Rosetta prompt and no AppleScript Automation prompt; `.icns` generated at package time with `sips` and `iconutil`) and `oxysol` in Terminal (`/usr/local/bin`) |

The Linux packages name the maintainer `oXyFlow` with the project's GitHub noreply address.

### Linux with sound: glibc floor and the ALSA package

The `.deb` and `.rpm` link `libasound.so.2` dynamically and are built on `ubuntu-22.04` and `ubuntu-22.04-arm`, so they
need glibc 2.35. That covers every supported Debian (12, 13), Ubuntu (22.04 to 26.10) and Fedora (44, 45) at the time
of the choice. When GitHub retires the `ubuntu-22.04` images (standard support of Ubuntu 22.04 ends 2027-06-01), the
build moves into an `ubuntu:22.04` container on `ubuntu-24.04` and `ubuntu-24.04-arm`, which keeps the floor; or the
floor rises to glibc 2.36 (Debian 12) once the older systems are dropped.

The ALSA library was renamed in the `t64` transition: Ubuntu 22.04 and Debian 12 have `libasound2`, newer systems
`libasound2t64`. The `.deb` therefore depends on `libasound2t64 | libasound2`; the `.rpm` depends on `alsa-lib`.
The static portable archive has no sound, so it runs on SSH servers and on distributions without ALSA.

The free ARM64 runners (`windows-11-arm`, `ubuntu-22.04-arm`) have only a 14 GB disk, which is one more reason why the
release builds use no cache.

### Signing, and what the player sees

Nothing is signed, because no free signing fits the project today. Every file can instead be checked with
`SHA256SUMS` and `gh attestation verify <file> --repo beoArcha/oXyFlow.Solitaire`. The download page (P8-25) tells the
player what their system shows:

- **Windows:** Microsoft Defender SmartScreen shows "Windows protected your PC". The player chooses **More info**, then
  **Run anyway**.
- **macOS:** Gatekeeper refuses to open a downloaded `.pkg` or binary ("Apple cannot check it for malicious software"
  or "the developer cannot be verified"). The player opens **System Settings → Privacy & Security → Open Anyway**, or
  runs `xattr -d com.apple.quarantine <path>`. On Apple Silicon every binary carries the ad-hoc signature of the
  linker, which lets it run but does not satisfy Gatekeeper. Developer ID signing needs the paid Apple Developer
  Program; there is no free alternative.
- **Linux:** packages are not signed; the package manager installs a local file without asking for a key.

Two ways out, both left for a later card (owner, 2026-12-19):

- **SignPath Foundation** signs open-source Windows programs for free. The project meets its licence, CI and metadata
  rules, but SignPath also asks for an unsigned release already in public, for a reputation it judges by hand, and for a
  "Code signing policy" section with its attribution, team roles and a privacy statement on the site. Every release
  would then wait for a manual approval in SignPath's web interface.
- **A Homebrew tap with a formula** (not a cask) installs the macOS binary without the quarantine attribute, so
  Gatekeeper stays silent. It needs a separate public tap repository. The official cask and core repositories are
  closed to it: casks must be signed and notarized, and core asks for a known project.

## Player site

The site has one mdBook for each language of the game, all built from `docs/site`. One book for each language keeps the side
menu, the search, the arrows between the pages and the `lang` of a page in one language, also without JavaScript. English lies in
the root of the site and every other language in a folder of its own, so the addresses of the pages did not change.

| Path in `docs/site` | What it holds |
|---|---|
| `languages.json` | the languages: code (also the folder), tag, own name, and the folder of the pictures; a language without pictures of its own uses the English ones |
| `text/<code>.json` | the texts of the start page, the download page, the menus and the suggestion of a language; a missing file means English |
| `src/` | the pages in Markdown, English directly in it and the others in their folders; `controls.md`, `rules.md` and `rules/` are generated |
| `src/SUMMARY.md` | a part for each language; the build gives each book its own part |
| `../../assets/icon/` | the icon of the site: the build gives `oxysol-32.svg` and the 256 px PNG to mdBook as its favicon |
| `sample-release.json` | the list of files of one release, for a build without a real one: a local look and the check of a pull request |
| `build.js`, `builder/` | the build: the start and download pages, the 16 books, then the language menu and the translated labels in every page |
| `site.css`, `site.js` | the look, and the little that needs a script: the suggested language, the name of the visitor's system, closing the menu |

To look at the site, install the pinned mdBook (its release binary, or `cargo install mdbook --version 0.4.52 --locked`) and
Node.js, and run `node docs/site/build.js`; the site is then in `docs/site/book`. The build changes labels that mdBook writes and
fails when it does not find one, so another version of mdBook usually does not work. The buttons of the
download page lead to the files of `sample-release.json` unless `--release <file>` names the output of
`gh release view <tag> --json tagName,assets`, as the workflows do. The files are found by the end of their names
(`builder/release.js`), and the build fails when a release has none or two for a button. `package` checks the same with
`check-release.js` before anything is published. `node --test docs/site/site.test.js` runs the tests of the scripts,
and `node --test docs/site/site-book.test.js` runs the tests of the built site.

`cargo xtask-art site-pages` writes the generated pages in every offered language from the game's key table, help window, How to
play texts and rule options, with their entries in `SUMMARY.md`; commit the result.

### Redeploying the site without a release

To redeploy the player site without publishing a new release (e.g. for typo fixes or documentation updates),
trigger the `.github/workflows/site.yml` workflow via GitHub Actions (`Deploy site`) or `gh workflow run site.yml`.
It accepts only `refs/heads/main` and `refs/heads/release`, tests the scripts of the site, chooses the release tag from the optional `tag` input (or `cargo xtask version --tag`
if a release for that tag exists, else the newest non-draft GitHub Release; it fails if none exists), rebuilds
`docs/site`, checks internal links, and deploys to GitHub Pages directly (using artifact name
`github-pages-${{ github.run_attempt }}` so reruns do not collide, and sharing the `github-pages` concurrency group
with `cancel-in-progress: false`), keeping the release workflow and
published binary assets untouched. Note that changing non-source files under `docs/site/` (`book.toml`, `build.js`,
`builder/**`, `site.css`, `site.js`, `languages.json`, `text/**`, `sample-release.json`) currently makes `affected`
return `packages(&[])`, which still runs `clippy`, `tui-check`, `lint`, `architecture` and `e2e` on pull requests.

### Screenshots

`cargo xtask-art screenshots` renders scripted scenes of the real application: it builds an `App` with in-memory
services, drives it with key presses on a Ratatui `TestBackend` terminal and writes each frame buffer as SVG
(background runs as rectangles, glyphs as text with an explicit x per glyph, box and block characters as paths so
they join in any font). It writes every offered language to its folder `docs/site/src/img/<language>/` (named by the
first subtag of the locale ID, such as `pt` for `pt-BR`): the `menu`, `settings`, `help`,
`guide` and `achievements` screens, one board of each game family and of Wasp and Three Blind Mice, the board in each theme (`theme-dark`, `theme-light`, `theme-high-contrast`, `theme-monokai`,
`theme-dracula`, `theme-nord`, `theme-gruvbox`) and three animations (`anim-move`, `anim-auto-finish`, `anim-win`; the site has only the first until the other two stop showing an error message of the program). An animation is one SVG:
the first frame, then for each next frame only the changed runs of cells, shown by CSS keyframes in a loop (with
`prefers-reduced-motion` it shows the last frame and does not move).

The scenes use fixed seeds and a fixed clock, so the output does not change between runs. Run the command after any
change to the look of the game, and commit the files it writes. To inspect every screen and dialog across all four
target viewports (`80x24`, `100x30`, `120x40`, `160x50`), run `cargo xtask-art scenarios` (see
[the baseline scenario pack](../../dev/scenarios/README.md)); its output under `target/scenarios/` is local and not committed. The scene scripts are in `xtask/src/screenshots/`
(`stills.rs`, `motion.rs`); alternative texts are in `labels.rs`. The command depends on `oxysol-tui`,
`oxysol-core`, `oxysol-snapshot` and `ratatui`; the TUI exposes nothing extra for it.

To look at the real screens of a changed build from an agent, drive the standalone MCP server, which the repository
registers in `.mcp.json` ([`dev/mcp-server/README.md`](../../dev/mcp-server/README.md): `new_game`, `step`, a
screenshot, the state with its layout warnings); it builds the game and drives it over `--dev-bridge`, and an
agent without MCP drives the same session with `--dev-bridge` ([dev-bridge.md](architecture/dev-bridge.md)). After a change to the game, the
MCP server builds and starts the new code at the next `new_game`; a `--dev-bridge` process keeps running the build it was started
from, so restart it.

In a fresh checkout, `build/build-dev.ps1` on Windows and `build/build-dev.sh` on Linux/macOS build `oxysol-mcp` and the game into the same target folders the MCP server uses, so the first `new_game` compiles nothing; the scripts only check for `cargo`, `git` and (on Linux/macOS) `cc` and install nothing.

## Versions (T-21, R-23)

The version is `major.minor.patch`.

- **Patch: automatic.** It is derived from git, never stored. It is the number of first-parent commits on
  `main` since the commit that last changed the `version` line of `metadata.toml`. Squash merges give one
  commit per merge, so every merge to `main` raises the patch by 1. Nobody edits it and no bot commits.
- **Minor: raised by hand when a plan phase closes.** Each phase that closes raises it by one, right after its stable
  release (phase N runs as 0.(N−1).x: phase 9 as 0.8.x, phase 10 as 0.9.x, see T-111 and T-113; the task list says which phase is worked on; phase 13 starts with 1.0.0, T-129).
  One PR does it: set `version` to the next minor, such as `"0.9.0"`, in `metadata.toml`, run `cargo xtask sync-metadata` (it updates
  `[workspace.package]` in `Cargo.toml`), run `cargo build` so `Cargo.lock` follows, and change nothing else.
  Once that PR is merged the patch counts again from 0.
- **Where it shows.** `cargo xtask version` prints the effective version (`cargo xtask version --base` the
  one in `metadata.toml`, `--tag` the release tag). `build.rs` computes the same value through the same code
  (`xtask/src/version_scheme.rs`) and exports it as `OXYSOL_VERSION`: `--version`, the main menu label and
  the Windows file version use it. `Cargo.toml` and `Cargo.lock` keep `major.minor.0`. On a build that
  cannot read git history (a source archive, a shallow clone, no `git`) the version is the one of `metadata.toml` with `+src`, such as `0.7.0+src`; the
  release workflow always checks out the full history.
- **Release.** Each `release.yml` run publishes the tag `v<effective version>` as a pre-release; with
  `stable: true` it publishes the same tag as a full release (or promotes the pre-release of the same
  commit).

## One-time setup (repository owner)

1. Deploy key for promotion. Run in a scratch directory and delete the private key afterwards:

   ```sh
   ssh-keygen -t ed25519 -C "oxysol release promotion" -f release_deploy -N ""
   gh repo deploy-key add release_deploy.pub --repo beoArcha/oXyFlow.Solitaire --allow-write --title "release promotion"
   gh secret set RELEASE_DEPLOY_KEY --repo beoArcha/oXyFlow.Solitaire < release_deploy
   ```

2. Rulesets (Settings, Rules, Rulesets):
   - `main`: require a pull request before merging (no approvals required; `require_extra_approval_for_unattributed_changes: true`); required status checks
     `check`, `check-windows`, `deny` and `site` (jobs of `pr.yml`, available after its first run);
     require branches to be up to date before merging; allow squash and rebase merges only; block force pushes
     and deletion. In the repository's general settings, allow auto-merge. (Dependabot security updates are currently
     disabled in repository security settings.)
   - `release`: restrict updates; block force pushes and deletion; add the deploy key from step 1
     as the only bypass actor.

3. Pages (Settings, Pages): source "GitHub Actions" (used by `release.yml` and `site.yml`).

4. Immutable releases (Settings, General, Releases): enable "Immutable releases", so a published
   release's tag and assets cannot be changed or deleted. It applies to releases published after it
   is enabled. `publish` creates the release with all assets in one `gh release create`, which is
   compatible with it.

5. Check that the repository has exactly one write deploy key, because the `release` ruleset bypass
   covers every deploy key: `gh repo deploy-key list --repo beoArcha/oXyFlow.Solitaire` must show
   one key titled `release promotion`.

## Parallel work and shared files

Two tasks run in parallel only when their file lists do not overlap. Some files are touched by most
tasks (measured over 60 PRs in the workflow review of 2026-11); a card that edits one of them names
it on a **Shared files** line, and the orchestrator either serializes such cards or merges the first
before dispatching the second. Current hotspots:

- `crates/tui/src/app.rs`, `crates/tui/src/settings.rs`, `crates/tui/src/input.rs`
- `crates/tui/src/screens/settings/**` and the settings row-count tests in `accessibility_tests.rs`
- `locales/en-US/*.toml` (a new key must reach every complete locale folder, see below)
- `docs/tech/decisions.md` (IDs are assigned by the orchestrator in the card)
- `docs/task_list/**` (edited by the orchestrator only)

A merged PR changes the base of every open one. Because `main` requires up-to-date branches, GitHub
holds an auto-merge PR that is behind; the orchestrator runs `gh pr update-branch <n>` (or asks its
agent to merge `origin/main`), the required checks run again, and auto-merge completes. A conflict is
resolved in the branch and checked with `cargo xtask check --quick` before it is pushed.

## Translations

A locale is offered to players only when `locales/<lang>/meta.toml` says `complete = true`
([tui.md](architecture/tui.md#adding-or-translating-a-locale)). Translation tasks are text-only and run one
language at a time: the translator replaces the area files of a locale, keeps keys, order and
`{placeholders}`, sets `complete = true` and writes `docs/tech/glossaries/<lang>.md`. The
orchestrator then merges `main`, compares the keys with `en-US` (`cargo xtask-art locale-diff <lang>`
lists missing, extra and placeholder-mismatched keys; `--ref <git-ref>` reads another commit), and
runs the check. An incomplete locale may lack keys and shows the English text for them (decision
T-38); a complete locale must have every key, so mark a locale `complete = true` only when
`locale-diff` is clean. The fit tests
(footer, `Do:` row, header, statistics, help, `Now:` row) run for every offered locale, and texts
that do not fit are shortened in that locale only. A test that hard-codes English or Polish text is
a test bug: it reads the expected text from the locale instead.

## Worktrees

Every agent task gets its own git worktree, in the folder where the agent tool keeps worktrees (outside the
main checkout). After its PR
is merged or closed, the orchestrator removes it: `git worktree remove <path>`, `git worktree prune`,
`git branch -D <branch>` (GitHub deletes the remote branch on merge). A worktree whose agent stopped
with uncommitted work is committed as `wip(...)` and pushed before removal, so another agent can
finish it.

`cargo xtask worktrees` does the hygiene in one step. A branch is `merged` when its upstream is `[gone]`
(a squash merge with the branch deleted), when its pushed tip is an ancestor of `origin/main`, or when
its pull request is closed or merged (checked with `gh`; without `gh` that check is skipped). A branch
that was never pushed is never merged by ancestry, so a fresh worktree is not removed. Otherwise it is
`open`; the main checkout is `main`. Without flags the command is a dry run. `--remove` deletes the
merged worktrees that have no uncommitted changes (`git worktree remove`, never `--force` unless
`--force` is also passed) and then prunes. It never touches the main checkout, and it reports the
worktree folders under `.claude/worktrees/` and beside the main checkout that git no longer knows,
without deleting them. Branches are not deleted by the command; `git branch -D` stays a manual step.

## Local setup on Windows

Each worktree has its own `target/`, so a first `cargo xtask check --quick` compiles every
dependency again (about 7 minutes cold, 2 minutes warm). Two machine settings, not part of the
repository, make this much faster:

1. **sccache:** `cargo install sccache --locked`, then set the user environment variable
   `RUSTC_WRAPPER=sccache` (System Properties → Environment Variables → User variables → New).
   Dependencies then compile once for all worktrees. CI is unaffected.
2. **Windows Defender exclusions:** Windows Security → Virus & threat protection → Manage settings →
   Exclusions → Add an exclusion → Folder: the folder where your agent tool keeps worktrees, the repository
   folder and the sccache cache (`%LOCALAPPDATA%\Mozilla\sccache` by default). Real-time scanning of `target/` is a large slowdown.

## Limitations

- The jobs on Ubuntu go on when `apt-get update` fails, because the runner image also lists package sources that this project does not
  use. The installation that follows decides: without the package the job fails.
- `promote` trusts the GitHub SSH host keys pinned in `.github/known_hosts` (`StrictHostKeyChecking
  yes`). If GitHub rotates them, promotion fails until the file is refreshed with
  `gh api meta --jq '.ssh_keys[] | "github.com " + .' > .github/known_hosts`.
- A pull request is checked on Ubuntu and Windows: formatting, Clippy, the lint and the architecture and e2e tests for the whole
  workspace, the other tests only for the affected packages. A
  documentation-only pull request (which excludes `docs/site/**`, `docs/tech/curated-seeds.md`, `dev/scenarios/README.md`
  and Markdown under `assets/` outside `assets/audio/`) skips Rust caching and compilation and runs `node build/check-docs.js`
  instead. `install-scripts.yml` runs the install scripts and `build-dev` checks on Ubuntu, macOS and Windows when the files they depend on change (on pull requests and pushes to `main`). The full check runs on `main` (Ubuntu and Windows in `main.yml`, macOS in `macos.yml`)
  and in a release, on all three systems (R-16).
