# CI and CD review for 0.9

## Abstract

This report reviews the oXySol CI and CD pipeline from a pull request to the published release file, based on GitHub Actions data collected on 2026-12-29, job logs, repository settings, rulesets, cache metadata, full git history (2026-11-15 to 2026-12-29), and all workflow, action, build, packaging, and `xtask` gate files. It answers the ten review questions without changing any workflow, script, cache, or setting.

Three measured facts dominate everything else:

1. **PR Windows jobs have a 0% Rust cache hit rate (0 of 30 runs).** `.github/workflows/pr.yml` names the job `check-windows`, while `.github/workflows/main.yml` names it `check`. Because `Swatinem/rust-cache` includes the job ID in the key by default (`add-job-id-key: true`), Windows PRs miss the saved `main` cache every time and download and compile 299 crates from scratch. Ubuntu PRs use job ID `check` and hit the cache 30 of 30 times. That single mismatch adds roughly 4 minutes per Windows PR (median 16m55s on PRs vs 12m58s on `main`, even though `main` runs more tests).
2. **Even with a warm cache, Windows `tests/e2e/main.rs` takes 6m00s to 7m27s on `main` (vs 16s to 31s on Ubuntu, 11.6× to 28.5× slower).** The in-process e2e harness runs 355 journeys against on-disk SQLite in default `delete` journal mode (`synchronous = FULL`), amplifying NTFS flush and Defender overhead. `tests/integration/main.rs` shows the same pattern (17s to 30s vs 0.6s, 28× to 55× slower). CPU-bound suites (`oxysol-tui`, `oxysol-core`, `xtask`) are only 1.6× to 1.8× slower on Windows.
3. **Most "failed" CI runs are infrastructure noise, not code faults.** Over the last 30 completed non-cancelled PR runs, every required check passed 30 of 30 times, yet 18 runs ended with conclusion `failure` (17 had `install-scripts (macos-latest)` cancelled after a 15-minute runner wait; 3 hit AWS ECR Public `Data limit exceeded` / Docker exit 125). Over all 846 `Main` runs in repository history, 124 of 132 failed runs were solely `check-macos` never receiving a runner. Meanwhile, repository cache usage stands at **10.007 GiB (100.07% of the 10 GiB limit)**, of which **82.2% is stale** (including 1.0 GiB left by a deleted branch).

Labels used throughout: **measured** (observed directly in logs, API JSON, or git), **estimate** (derived projection not yet timed after a change), and **opinion** (engineering recommendation).

## Contents

- [Method and data window](#method-and-data-window)
- [1. Workflow and job timings](#1-workflow-and-job-timings)
- [2. Why Windows is more than three times slower](#2-why-windows-is-more-than-three-times-slower)
- [3. Platform-exclusive failures (Windows, macOS, Linux)](#3-platform-exclusive-failures-windows-macos-linux)
- [4. Assessment of the scoped Windows PR proposal](#4-assessment-of-the-scoped-windows-pr-proposal)
- [5. Documentation and non-code changes](#5-documentation-and-non-code-changes)
- [6. Install script jobs and external failures](#6-install-script-jobs-and-external-failures)
- [7. Rust cache health](#7-rust-cache-health)
- [8. Duplicate work across PR, main, and release](#8-duplicate-work-across-pr-main-and-release)
- [9. Stacks of pull requests, rebases, and cancelled runs](#9-stacks-of-pull-requests-rebases-and-cancelled-runs)
- [10. Security, release integrity, packaging, and rollback](#10-security-release-integrity-packaging-and-rollback)
- [Repository document inaccuracies](#repository-document-inaccuracies)
- [Findings by priority](#findings-by-priority)
- [Proposed repairs](#proposed-repairs)
- [What could not be checked](#what-could-not-be-checked)

## Method and data window

All data were read on 2026-12-29 via the GitHub CLI (read-only API calls) and `git` in the repository:

| Sample | Count | Date range (UTC) | Total available |
|---|---:|---|---|
| PR runs (timing) | Last 30 completed non-cancelled | `2026-12-29T13:22:01Z` to `2026-12-29T22:07:54Z` | 1,825 |
| PR runs (cancellations, failures) | Last 200 | `2026-12-24T16:23:58Z` to `2026-12-29T22:07:54Z` | 1,825 |
| Main runs (timing) | Last 30 completed non-cancelled | `2026-12-26T11:32:36Z` to `2026-12-29T21:34:16Z` | 846 |
| Main runs (recent status) | Last 200 | `2026-12-17T14:50:52Z` to `2026-12-29T22:13:13Z` | 846 |
| Main runs (all failed) | All 132 with `status=failure` | `2026-11-15` to `2026-12-29` | 132 |
| Release runs | Last 50 | `2026-11-15` to `2026-12-28` | 80 |
| Deploy site runs | All 2 | `2026-11-25` and `2026-12-26` | 2 |
| Full job logs downloaded | 81 jobs | 60 PR `check`/`check-windows`, 6 `main` samples, 15 failures, plus 6 older platform-only `main`/`release` failures | — |

Definitions:
- **Queue time:** `job.started_at - job.created_at`. For never-started jobs (`runner_name == ""` and `steps == 0`), queue time is `job.completed_at - job.created_at` (GitHub cancels unscheduled jobs after about 15 minutes).
- **Run time:** `job.completed_at - job.started_at`, computed only over jobs that actually received a runner.
- **Required check wait:** `max(completed_at)` across `check`, `check-windows`, `deny`, and `site`, minus `run.run_started_at`.
- **Percentiles:** linear interpolation (`p90` over `n = 30` sits at index `26.1`).

Run IDs in the 30-run **PR** sample (newest first):
`52624231128`, `52622440260`, `52620803951`, `52615239437`, `52609216384`, `52603661552`, `52603659160`, `52603658989`, `52603658870`, `52598738291`, `52594708762`, `52593548551`, `52588204818`, `52582395158`, `52580727841`, `52578367057`, `52574196222`, `52574185253`, `52572125050`, `52571781411`, `52569436805`, `52561239665`, `52559038691`, `52556987403`, `52544898022`, `52544063376`, `52539775781`, `52533333314`, `52529683399`, `52529680398`.

Run IDs in the 30-run **Main** sample (newest first):
`52618622263`, `52606425250`, `52602129344`, `52586083956`, `52582134518`, `52577696768`, `52564676999`, `52548342212`, `52543665919`, `52537731560`, `52533111403`, `52529387906`, `52518106930`, `52514662576`, `52509705387`, `52506014994`, `52402926929`, `52398988693`, `52390015009`, `52384576919`, `52381537314`, `52379028361`, `52375587656`, `52287855727`, `52002482713`, `51982488583`, `51978346392`, `51973760441`, `51962817871`, `51941647351`.

Note: all 30 sampled PR runs touched code or `locales/` (0 of 30 were docs-only). Earlier docs-only runs in the 200-run PR window are reported separately in [section 5](#5-documentation-and-non-code-changes).

## 1. Workflow and job timings

### PR workflow (`.github/workflows/pr.yml`, n = 30, measured)

Conclusions across the 30 runs: **12 success, 18 failure**. All four required checks (`check`, `check-windows`, `deny`, `site`) passed in **30 of 30 runs**. The 18 overall failures came strictly from non-required jobs: 15× `install-scripts (macos-latest)` cancelled only, 2× `install-scripts (macos-latest)` cancelled plus `install-scripts-lint` failed, and 1× `install-scripts-lint` failed only.

| Job | Required | Outcomes | Queue med / p90 / max | Run med / p90 / max | Notes |
|---|---|---|---|---|---|
| `check` (Ubuntu) | yes | 30 ok | 0m07s / 0m17s / 0m39s | 5m35s / 7m20s / 8m25s | `Check the pull request` step: 4m36s / 6m12s / 7m17s |
| `check-windows` | yes | 30 ok | 0m03s / 0m06s / 0m29s | **16m55s / 18m23s / 18m38s** | `Check the pull request` step: 16m24s / 17m55s / 18m05s |
| `deny` | yes | 30 ok | 0m07s / 0m17s / 0m31s | 0m19s / 0m20s / 0m21s | `cargo deny` step: 0m12s / 0m14s / 0m14s |
| `site` | yes | 30 ok | 0m07s / 0m16s / 0m38s | 0m08s / 0m10s / 0m13s | 7 of 30 runs built mdBook (1–2s each) |
| `install-scripts-lint` | no | 27 ok, 3 fail | 0m08s / 0m23s / 0m34s | 0m23s / 0m28s / 0m30s | ShellCheck 1s, PSScriptAnalyzer 12s, Docker 4s |
| `install-scripts (ubuntu-latest)` | no | 30 ok | 0m07s / 0m20s / 0m43s | 0m24s / 0m35s / 0m40s | Installs `libasound2-dev` each run |
| `install-scripts (windows-latest)` | no | 30 ok | 0m03s / 0m06s / 0m36s | 0m32s / 0m36s / 0m59s | `install.ps1` 16s, `test-build-dev.ps1` 3s |
| `install-scripts (macos-latest)` | no | 13 ok, 17 cancelled | 15m01s / 15m02s / 15m13s | 0m19s / 0m20s / 0m21s (n=13) | **17 of 30 never received a runner** |

- **Time until last required check:** med **16m55s**, p90 **18m28s**, max **18m42s** (measured).
- **Bottleneck job:** `check-windows` finished last in **30 of 30 runs (100%)**.
- Ratio `check-windows` / `check` (median run time): **3.03×** overall; **3.57×** on the `Check the pull request` step alone.
- Confirming the prompt's spot check on PR #997 (run `52622440260`, `refactor/P8-17-c-audio`): Ubuntu `check` was slightly above 4 min and `check-windows` was longer than 14 min — the 30-run medians are higher (5m35s and 16m55s) because 18 of 30 PRs triggered `affected = *`.

### Main workflow (`.github/workflows/main.yml`, n = 30, measured)

Conclusions across the 30 runs: **20 success, 10 failure**. All 10 failures were solely `check-macos` never getting a runner; `check (ubuntu-latest)`, `check (windows-latest)`, and `promote` passed 30 of 30 times.

| Job | Gates `promote` | Outcomes | Queue med / p90 / max | Run med / p90 / max | Notes |
|---|---|---|---|---|---|
| `check (ubuntu-latest)` | yes | 30 ok | 0m07s / 0m14s / 0m19s | 6m28s / 7m36s / 8m09s | `Full check`: 5m30s / 6m34s / 7m05s |
| `check (windows-latest)` | yes | 30 ok | 0m03s / 0m03s / 0m03s | **12m58s / 14m56s / 17m25s** | `Full check`: 12m05s / 14m03s / 16m14s |
| `check-macos` | no | 20 ok, 10 cancelled | 5m04s / 15m05s / 19m06s | 7m54s / 9m01s / 10m52s (n=20) | 10 of 30 never received a runner |
| `promote` | — | 30 ok | 0m07s / 0m14s / 0m21s | 0m08s / 0m11s / 0m13s | SSH deploy-key push to `release` |

Notable observation: `check (windows-latest)` on `main` (12m58s median) is **3m57s faster** than `check-windows` on PRs (16m55s median), even though `main` always runs the full workspace plus doc tests. [Section 7](#7-rust-cache-health) explains why.

### Release and site workflows (measured)

Over the last 50 `release.yml` runs: 32 success, 14 failure, 4 cancelled. Most recent full release run (`v0.8.164`, run `51984107328`, 2026-12-26, 7 attempts):

| Stage / job | Duration on `v0.8.164` | Notes |
|---|---:|---|
| `guard` | 0m03s | Ref check |
| `check` (Ubuntu / Windows / macOS) | 6m21s / 11m45s / 11m09s | Attempt 1 had `check (macos-latest)` never start (15m02s cancelled), aborting the run |
| `tag` | 0m31s | Computes tag and checks remote tags/releases |
| `build` (7 targets in parallel) | 2m01s – 3m42s | Slowest: `windows-11-arm` (3m42s); `windows-latest` 3m22s; `macos-latest` 2m57s; Linux 2m01s–2m18s |
| `test-linux-packages` (12 containers) | 0m21s – 0m33s each | Parallel across 6 distros × 2 arches |
| `test-windows-installers` (2 arches) | 0m19s – 0m26s each | Silent install, upgrade, uninstall, font lifecycle, data survival |
| `test-macos-package` | 0m11s | `.pkg` install, `codesign -dv`, portable check, removal |
| `package` | 0m34s | Bundles SBOMs, writes `SHA256SUMS`, attests (builds `xtask` cold) |
| `publish` | 0m19s | Creates tag and GitHub Release |
| `site` | 0m12s (failed on re-run) | Failed on attempt 7 with `Multiple artifacts named "github-pages"` |

Compute critical path when runners start immediately: roughly **17 to 18 minutes** (measured sum of stage maxima on `v0.8.164`). Real wall-clock elapsed time can be far higher because of macOS queueing and retries: `v0.8.140` (run `51641108604`, 2026-12-24 to 2026-12-25) took **28 hours** (`100,865 s`) from start to final job completion. The two `site.yml` dispatches (runs `45679734785` and `51997812989`) both succeeded; `51997812989` ran right after `v0.8.164`'s `site` job failed.

Recent dry-run branches (e.g., `52391108712`, `test/O-234d-dry-run-no-macos`) temporarily omitted macOS so Windows/Linux packaging could be tested without waiting 15 minutes for a cancelled macOS runner.

## 2. Why Windows is more than three times slower

### Step-by-step split from job logs (measured)

PR medians across all 30 runs (`affected = *` on 18 of 30 Windows PRs):

| Phase | Ubuntu PR (n=30, cache hit) | Windows PR (n=30, cache miss) | Ratio (Win / Ubu) |
|---|---:|---:|---:|
| Build `xtask` (before `check --pr`) | 3.9s (warm) | 29.7s (cold) | 7.6× |
| `clippy --workspace --all-targets --features xtask/art` | 19.0s (warm) | 111.1s (cold) | 5.8× |
| `tui-check` (`cargo check -p oxysol-tui --all-targets`) | 13.1s | 29.9s | 2.3× |
| `lint` (in-process AST + text rules) | 7.7s | 10.7s | 1.4× |
| Test / `mcp` / `dev-bridge` / `mcp-build` compile+link (`Finished in`) | 86.8s | 298.1s | 3.4× |
| **Test execution total (sum of `finished in`)** | **142.3s** | **490.3s** | **3.4×** |

Detailed single-run comparison on PR #997 (`52622440260`, affected: `oxysol`, `oxysol-audio`, `xtask`) and `main` (`52618622263`, **Windows cache hit**):

| Step / binary | PR #997 Ubuntu (hit) | PR #997 Windows (miss) | Main `52618622263` Ubuntu (hit) | Main `52618622263` Windows (hit) |
|---|---:|---:|---:|---:|
| `fmt` | 1.5s | 4.2s | 1.7s | 4.5s |
| `mst check` | 0.3s | 0.7s | — | — |
| `clippy` | 16.6s | 112.1s | 15.6s | **39.5s** |
| `tui-check` | 11.6s | 29.7s | 10.4s | **18.4s** |
| `lint` | 5.7s | 10.7s | 5.5s | 8.6s |
| Test compile+link (`Finished in`) | 14.4s + 13.9s + 4.1s + 15.8s + 3.0s + 16.0s + 7.7s = 74.9s | 58.6s + 43.0s + 26.7s + 75.0s + 30.1s + 54.3s + 0.4s = 288.1s | 50.0s + 2.6s + 14.1s + 6.5s = 73.2s | **110.0s + 6.3s + 30.8s + 0.2s = 147.3s** |
| `tests/e2e/main.rs` (355 tests) | 15.50s | **225.33s** | 15.67s | **447.11s** |
| `oxysol-tui` lib (2,904 tests) | skipped | skipped | 64.95s | 103.65s |
| `xtask` main (437–440 tests) | 32.72s | 61.40s | 31.63s | 52.18s |
| `tests/integration/main.rs` (64 tests) | 0.45s | **17.14s** | 0.55s | **30.16s** |
| `oxysol-core` lib (973 tests) | skipped | skipped | 8.54s | 12.88s |
| `oxysol` lib+bin (275–276 tests) | 3.24s | 5.71s | 3.54s | 9.4s |
| `dev-bridge` tests (153 tests) | 11.24s | 20.40s | 10.48s | 17.23s |
| Total `xtask` steps | ~176s | ~675s | 255.9s | 911.8s |

Note: Cargo prints only `Finished ... in X` for each step; it does **not** separate `rustc` codegen from `link.exe` / PDB writing in the logs. The compile-vs-link split is therefore unmeasured.

### Slowest test binaries and individual tests (measured)

Top binaries on Windows vs Ubuntu and macOS:

| Binary | Tests | Windows PR med (min–max) | Main Windows (`52606425250` / `52618622263`) | Ubuntu PR med | Main macOS | Slowdown (Win / Ubu) |
|---|---:|---:|---:|---:|---:|---:|
| `tests/e2e/main.rs` | 355 | **253.8s** (206.4–385.2s) | **359.9s / 447.1s** | 22.1s | 23.4–25.1s | **11.5× – 28.5×** |
| `oxysol-tui` lib | 2,904 | 101.8s (0–141.7s) | 103.3s / 103.7s | 65.2s | 106.7–117.2s | 1.6× |
| `xtask` main | 437–443 | 59.7s (0–71.5s) | 49.3s / 52.2s | 32.4s | 28.2–35.8s | 1.8× |
| `tests/integration/main.rs` | 64 | **17.1s** (0–25.7s) | **19.8s / 30.2s** | 0.6s | 0.65–1.03s | **28× – 55×** |
| `oxysol-core` lib | 973 | 15.8s (0–18.0s) | 12.9s / 12.9s | 8.9s | 10.4–10.8s | 1.8× |

`tests/e2e/main.rs` and `tests/integration/main.rs` alone account for **65.7% to 70.1%** of all test execution time on `main` Windows (`379.7s / 577.7s` and `477.3s / 680.3s`). On `main` `52618622263`, `tests/e2e/main.rs` alone was **49.0%** of the entire `Full check` duration (`447.1s / 911.8s`).

Because libtest does not print per-test timings on stable Rust without extra flags, only tests exceeding 60 seconds appear by name in the logs. Across all downloaded Windows logs, three tests triggered the `has been running for over 60 seconds` warning:
- `seed_flow::j_sed_04_a_played_seed_is_replayed_with_its_options_and_undo_mode` (2×)
- `klondike::j_klo_01_the_passes_end_when_the_option_says_so` (2×)
- `freecell::j_frc_03_eight_off_builds_in_suit_and_wants_a_king_on_an_empty_column` (1×)

**Root cause of the e2e/integration outlier (code evidence + measured ratio):** `tests/e2e/support/harness.rs` runs every in-process journey against `SqliteStorage` in a `TempDir`. `src/storage/open.rs:99` states the database uses SQLite's default `delete` journal mode (and therefore default `PRAGMA synchronous = FULL`). Every committed move/setting creates, flushes (`FlushFileBuffers` on NTFS), and unlinks `<file>-journal`. Under Windows NTFS plus Windows Defender real-time scanning of temporary files and spawned `oxysol.exe` processes, that I/O dominates runtime while CPU-only crates stay within 1.8× of Ubuntu.

### Assessment of remedies

| Remedy | Measured or estimate | Expected effect on Windows | Assessment |
|---|---|---|---|
| **Fix `Swatinem/rust-cache` key mismatch** (`pr.yml:49`) | **Measured** (PR miss vs `main` hit) | **−3m50s to −4m15s** on PRs (xtask cold 29.7s → ~5–8s, clippy 111s → ~40s, tui-check 30s → ~18s, test compile 298s → ~147s) | Do first; zero risk, one-line fix |
| **Test-only fast SQLite mode** (`PRAGMA synchronous = OFF` / `:memory:` for non-durability e2e journeys, keeping `persistence.rs` and `sqlite_storage.rs` on default `delete` + `FULL` files) | **Estimate** (grounded in measured 11.5–55× NTFS gap) | **−3m30s to −6m30s** on `e2e` (254–447s → ~25–50s, matching Ubuntu/macOS ratio); −15–28s on `integration` | Highest lever after cache; keeps real-file durability tests intact |
| **Stop recompiling `oxysol` repeatedly in `check --pr`** (`xtask/src/check.rs:196`) | **Measured** (4–6 separate `cargo` invocations on PR #997) | **−30s to −90s** (estimate) by combining single-feature test invocations | Worth doing after cache fix; small refactor |
| **Linker (`lld-link` / `rust-lld`)** | **Estimate** (link share unmeasured) | **−10s to −40s** across workspace test binaries | Needs linker availability check on `windows-latest`; lower impact than cache/e2e |
| **Debug info (`CARGO_PROFILE_DEV_DEBUG=0` in CI)** | **Estimate** (repo already uses `line-tables-only` in `Cargo.toml:96`) | **−15s to −45s** smaller PDBs + less I/O/cache size | Loses line numbers in CI panic backtraces; low-to-medium value |
| **Windows Defender exclusions** (`Add-MpPreference -ExclusionPath` for workspace, `target/`, `.cargo/`, `%TEMP%`) | **Estimate** (not tested in this repo) | **−30s to −120s** on compile, cache unpack, and NTFS temp SQLite churn | Common hosted-runner win; verify empirically with A/B PR run (note: disabling Defender weakens scanning of downloaded crates/build scripts during CI) |
| **Dev Drive (ReFS)** | **Estimate** (not available natively on standard `windows-latest` without creating a VHDX) | Unclear after setup cost of creating/mounting VHDX | Not recommended on ephemeral hosted runners |
| **Splitting `check-windows` into parallel jobs** | **Estimate** | Cuts wall time only if `e2e` stays slow (saves ~0–2m once cache + SQLite are fixed, while multiplying runner setup + 18s cache restore per shard) | Defer until after cache + SQLite fix |
| **`cargo-nextest`** | **Estimate** | **Mixed / risky on Windows** if run on all 4,000+ tests (spawning one process per test triggers Windows process creation + Defender overhead); useful only for sharding `e2e` or getting per-test timings | Do not adopt globally on Windows without benchmarking; use `--report-time` / targeted nextest only if `e2e` stays >60s |

## 3. Platform-exclusive failures (Windows, macOS, Linux)

Searched across all **846 `Main` runs** (`2026-11-15` to `2026-12-29`, inspecting all 132 with `status=failure`), the last **200 PR runs** (`2026-12-24` to `2026-12-29`), the last **50 Release runs** (`2026-11-15` to `2026-12-28`), and the full **git commit history** (`2026-11-15` to `2026-12-29`).

### Windows-only failures (measured)

| Date | Source (run / commit / PR) | Test or step that caught it | Cause | Area |
|---|---|---|---|---|
| 2026-11-15 | `ae624efb` (#16, M-05) | `sync-metadata --check` | Windows checkout uses CRLF; byte comparison failed on an in-sync `Cargo.toml` | `xtask/src/sync_metadata.rs` |
| 2026-11-20 | Main `44805565172`, `44806413914`, `44810944731` | `icon` step inside `cargo xtask check` | Windows cannot remove/overwrite a running `xtask.exe` when `xtask` nested `cargo run -p xtask --features art -- icon`; fixed in `95c43223` (#190) | `xtask` |
| 2026-12-10 | `0aff1acd` (#491, O-166) | `xtask::worktrees::tests` | Git stored the temp template repo under a different path spelling (e.g., 8.3 short name/case), so rewriting `gitdir` text missed it | `xtask/src/worktrees/tests.rs` |
| 2026-12-16 | Main `49838496870` / fix `68a714e2` (#641, O-191) | `oxysol-mcp`: `real_game_tests::end_of_input_stops_the_server_and_removes_the_private_program_folder` (`dev/mcp-server/src/real_game_tests.rs:247`) | Windows held the exited game executable briefly, so `TempDir::drop` failed silently and left the folder behind | `dev/mcp-server/src/process/child.rs` |
| 2026-12-28 | PR `52369185260` | `xtask`: `release::font_tests::windows_script::ps1_install_replace_decline_remove_and_help` (`:231`) and `ps1_unloads_reloads_and_reports_locked_font` (`:321`) | `#[cfg(windows)]` tests of `packaging/fonts/fonts.ps1` | `xtask/src/release/font_tests.rs`, `packaging/fonts/fonts.ps1` |
| 2026-12-28 | Release dry-run `52387615143` / fix `c5a5b59e` (#938, O-234) | `test-windows-installers` (both x64 and ARM64) | Windows keeps an installed font open; test had to call `RemoveFontResource` before planting an older font | `build/test-windows-installer.ps1` |

### macOS-only failures (measured)

| Date | Source (run / PR) | Test that caught it | Cause | Real OS bug? |
|---|---|---|---|---|
| 2026-12-10 | Main `48568450637` (#480) | `xtask::worktrees::tests::closed_or_merged_pull_request_marks_a_branch_merged` (`xtask/src/worktrees/tests.rs:172`) | Parallel-test race mutating the shared worktree template repo (fixed by `0aff1acd`, #491) | No (concurrency flake) |
| 2026-12-19 | Main `50548515638` (#745) | `oxysol`: `solver::tests::cancelling_drops_queued_jobs_and_keeps_the_worker_usable` (`src/solver/tests.rs:133`) | Worker thread finished deal 0 (`Unwinnable`, 1 node, `stopped: false`) before `cancel(Lane::Deals)` arrived | No (timing flake) |

### Linux-only / non-Windows-only failures (measured)

| Date | Source (run / commit / PR) | Test or step that caught it | Cause |
|---|---|---|---|
| 2026-12-10 | `a7946c8d` (#497, O-167) | `tests/e2e/support/program.rs` | Linux `ETXTBSY` ("Text file busy") during parallel fork/exec of a freshly copied binary |
| 2026-12-14 | `c3124fc0` (#605, P8-86) | `dev/mcp-server/src/process/spawn.rs` | Linux `ETXTBSY` starting a freshly copied binary |
| 2026-12-26 | PR `51938778287` | `clippy` on `oxysol` (`src/console/refit.rs:155`) | `dead_code`: `one_pixel_shorter` unused on non-Windows due to `#[cfg(any(windows, test))]` vs `#[cfg(not(windows))]` |

### Key pattern

**Zero** Windows-only or macOS-only failures occurred in `oxysol-core`, `oxysol-tui`, `oxysol-music`, `oxysol-mst`, `oxysol-audio`, or `oxysol-snapshot`. Every genuine Windows-only failure occurred in `xtask`, `dev/mcp-server`, `build/`, or `packaging/`. Likewise, every `#[cfg(windows)]`, `#[cfg(unix)]`, and `#[cfg(target_os = ...)]` block in the workspace sits outside `crates/*`:

- `Cargo.toml:42` (`winresource` build dependency)
- `build.rs:235,259,269`
- `src/console.rs`, `src/console/display.rs`, `src/console/font.rs`, `src/console/font/tests.rs`, `src/console/refit.rs`, `src/console/sizing.rs`
- `src/new_window.rs`, `src/new_window/tests.rs`
- `src/priority/system.rs` (`windows`, `unix`, `target_os = "linux"`)
- `src/startup_locale.rs`
- `dev/mcp-server/src/build/cargo.rs` (plus `dev/mcp-server/src/process/**` handle lifetime)
- `tests/e2e/failures.rs` (`unix`, `windows`)
- `xtask/src/release/font_tests.rs`, `xtask/src/release/install_script_tests.rs`, `xtask/src/release/installer_tests.rs`, `xtask/src/scenarios/tests.rs` (plus `xtask/src/check/bridge.rs` using `EXE_SUFFIX`, `xtask/src/sync_metadata.rs`, `xtask/src/worktrees/tests.rs`)

Indirect OS-specific crates: `oxysol` uses `arboard`, `directories`, `rusqlite` (`bundled`), `time` (`local-offset`); `oxysol-audio` uses `cpal` (behind feature `device`).

## 4. Assessment of the scoped Windows PR proposal

**Owner's proposal:** full tests on Ubuntu in every PR; on Windows PRs, only a limited set (compile, Clippy, tests of OS-dependent parts), expanding to full Windows when a PR touches system-dependent code, scripts, packaging, dependencies, toolchain, or CI; full Windows and macOS after every merge to `main`, and again at release.

### Verdict (opinion, backed by sections 2 and 3)

**Yes — adopt it with two adjustments, and fix the Windows cache key (section 7) and e2e SQLite mode (section 2) first.**

1. Section 3 strongly validates the proposal: **100% of true Windows-only failures** hit `xtask`, `dev/mcp-server`, `build/`, or `packaging/` — none hit `crates/core`, `crates/tui`, `crates/music`, `crates/mst`, or `crates/snapshot`.
2. **Adjustment A:** In the *limited* Windows PR check, keep `cargo clippy --workspace --all-targets --features xtask/art -- -D warnings`, `cargo test -p oxysol --lib --bins` (fast: 5.7s measured, covers `src/console`, `src/new_window`, `src/priority`, `src/startup_locale`), and `cargo test -p xtask --features art --tests` when `xtask/` or `packaging/` changes (or keep `#[cfg(windows)]` `xtask` unit tests, since `xtask` `main` took 59.7s med only on cold/heavy runs). Do **not** drop Windows compilation of any crate, because `#[cfg(windows)]` compile breaks and CRLF issues can still surface.
3. **Adjustment B:** Fix the cache key and `tests/e2e` NTFS I/O first, because they shrink **even the full Windows run** from ~17m to ~4–6m (estimate) — narrowing the benefit of skipping tests on PRs while making both `main` and full Windows PRs dramatically faster.

### Exact path list and packages requiring full Windows on PR

| Trigger paths | Why | Affected packages to test in full on Windows |
|---|---|---|
| `src/**`, `build.rs` | Contains all product `#[cfg(windows)]` code, `winresource`, `arboard`, `directories`, `rusqlite`, `time` | `oxysol` (+ `e2e`, `integration`, `dev-bridge`, `dev-mcp-live`) |
| `dev/mcp-server/**` | `#[cfg(windows)]` cargo launcher, child-process handle release (`O-191`) | `oxysol-mcp` (+ `dev-mcp-live`) |
| `xtask/**` | CRLF (`sync_metadata`), temp-path spelling (`worktrees`), `fonts.ps1` tests (`release/font_tests.rs`), `EXE_SUFFIX` (`check/bridge.rs`) | `xtask` (with `art`) |
| `crates/audio/**` (or `Cargo.toml` features touching `cpal`) | `cpal` WASAPI backend behind feature `device` | `oxysol-audio` (with `device`) + `oxysol` |
| `tests/e2e/failures.rs`, `tests/e2e/support/program.rs`, `tests/integration/support/program.rs` | `#[cfg(windows)]` `CREATE_NO_WINDOW` panic test and child-process spawning | `e2e` / `integration` |
| `build/**`, `packaging/**` | PowerShell scripts, Inno Setup `.iss`, font manifest and helpers | `xtask` (with `art`) + `install-scripts` |
| `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`, `.cargo/**`, `.github/**` | Dependencies, compiler/MSRV, lints, workflows | `*` (all packages + full `e2e`) |

Paths that can stay on the **slim Windows PR check** (full Ubuntu + Windows compile, Clippy, and `oxysol --lib --bins` only): `crates/core/**`, `crates/tui/**`, `crates/music/**`, `crates/mst/**`, `dev/snapshot/**`, `locales/**`, `assets/**` (excluding `assets/fonts/` if `font_tests` checks them; keeping `xtask` tests on `assets/fonts/` and `packaging/fonts/` closes that gap).

### Time saved (estimate vs measured)

- Today (measured): PR `check-windows` med **16m55s** (cache miss + full `e2e` + `integration`).
- With **cache fix alone** (estimate from `main` measured 12m58s): **~12m00s – 13m00s** (saves **~4m**).
- With **cache fix + scoped Windows PR** (keeping Clippy + `oxysol --lib --bins` + `architecture`, skipping `e2e`/`oxysol-tui`/`oxysol-core`/`xtask` on pure `crates/{core,tui,music,mst}` / `locales/` / `assets/` PRs):
  - Pure `core`/`tui`/`music`/`mst`/`locales`/`assets` PR: ~**1m30s – 2m30s** on Windows (estimate: 40s Clippy + 18s `tui-check` + ~25–45s build/run `oxysol --lib --bins` + 18s cache restore + 10s checkout), making **Ubuntu (med 5m35s) the critical path** instead of Windows — saving **~11m** per non-system PR!
  - System-dependent PRs: still pay full Windows, reduced to **~4m – 6m** if `e2e` SQLite I/O is also fixed (estimate).

### What could slip through until `main`

- Non-deterministic cross-platform timing/race bugs inside `crates/core`, `crates/tui`, or `tests/e2e` (e.g., clock/thread scheduling differences on Windows — none observed in repository history so far).
- Windows-specific rendering/file-path regressions introduced inside `crates/tui` or `tests/e2e` (e.g., `PathBuf` separator string comparisons in a test — caught on `main` within one merge).
- Line-ending (`CRLF`) issues in a non-`xtask` crate reading a tracked text file directly from disk (caught on `main` within one merge).

### Comparison with "Windows and macOS in full only at release"

| Criterion | Scoped Windows PR + full `main` + release (proposed) | Full Windows & macOS only at release (rejected) |
|---|---|---|
| Detection latency for Windows regressions | Same PR (system paths) or next merge (`main`) | Days/weeks later, batched across dozens/hundreds of PRs |
| `release` branch invariant (R-20) | Preserved: `release` always points at a commit that passed full Ubuntu + Windows | **Broken:** `release` would hold Windows-untested commits |
| Release day reliability | High (release check confirms what `main` already verified) | Low: turns manual release dispatches into multi-retry debugging sessions |
| Risk to `crates/core`/`tui` | Minimal (0 historical Windows-only bugs) | High for `src/`, `xtask/`, `build/`, `packaging/` (6 historical Windows-only bugs) |

### What happens when `main` turns red

- `promote` needs `check` (Ubuntu and Windows) in `main.yml:41`, so `release` automatically stays pinned at the last green commit — players and releases stay protected.
- Because `main` allows merging new PRs without checking `main`'s own health, subsequent PRs can stack on top of a broken `main` and make bisecting harder.
- Recommended operational rule (opinion): if `main` fails on Windows or Ubuntu, halt further merges of the same wave, open a revert or urgent fix PR immediately (which runs full Windows because it touches the failing path), and never dispatch `release.yml` while `origin/main != origin/release` without understanding why.
- Note on `check-macos`: today `promote` ignores `check-macos`, so 124 historical macOS queue timeouts still marked `Main` runs red even though Ubuntu + Windows succeeded. Separating `check-macos` into its own workflow (e.g. `macos.yml`) removes that false redness while keeping real macOS failures visible (see [section 6](#6-install-script-jobs-and-external-failures)).

## 5. Documentation and non-code changes

### Which jobs each change type actually needs

| Change type | Needs Rust compile / `clippy` / tests? | Needs `deny`? | Needs `site`? | Needs `install-scripts*`? | Required checks that still must report |
|---|---|---|---|---|---|
| `*.md` outside `docs/site/` (incl. `docs/task_list/**`, `docs/tech/**`, `docs/wiki/**`, `README.md`, `AGENTS.md`, `LICENSE`, `.github/pull_request_template.md`) | No — only link check, conflict markers, decision IDs | No | Only `README.md` and `docs/wiki/**` (for `check-links.js --markdown`) | No | `check`, `check-windows`, `deny`, `site` |
| `docs/site/src/**/*.md`, `docs/site/src/SUMMARY.md` | Only `xtask`'s `site_pages` freshness test (if generated pages touched) | No | Yes (full mdBook build + `site-book.test.js` + `check-links.js --html`) | No | `check`, `check-windows`, `deny`, `site` |
| `docs/site/{book.toml,build.js,builder/**,site.css,site.js,languages.json,text/**,sample-release.json}` | No (currently `affected.rs:229` returns `packages(&[])`, which still runs `clippy`, `tui-check`, `lint`, `architecture`, and `e2e`!) | No | Yes | No | `check`, `check-windows`, `deny`, `site` |
| `docs/site/src/img/**`, `assets/icon/**` (site favicon / preview) | `assets/icon/` needs `xtask` icon test; `docs/site/src/img/**` needs no Rust tests | No | Yes (note `pr.yml:80` currently misses `assets/icon/**`!) | No | `check`, `check-windows`, `deny`, `site` |
| `locales/**/*.toml` | Yes (`oxysol-tui` fit tests + `e2e` + `xtask` `site_pages` if applicable) | No | No (unless site pages regenerated) | No | `check`, `check-windows`, `deny`, `site` |
| `assets/cards/**`, `assets/themes/**`, `assets/fonts/**` | Yes (font/style/theme tests) | No | No (except `assets/icon/**` for favicon) | `assets/fonts/**` only if font list changes | `check`, `check-windows`, `deny`, `site` |
| `assets/audio/**` | `oxysol` + `xtask` (`mst check`) — already scoped by `affected.rs` | No | No | No | `check`, `check-windows`, `deny`, `site` |
| `build/**`, `packaging/**` | `xtask` release/font tests (not full `e2e`) | No | No | Yes | `check`, `check-windows`, `deny`, `site` |

Measured cost of current docs-only PRs (6 runs found in the 200-run PR window, e.g., `52529266080`, `52528150787`, `51938698213`):
- `check` (Ubuntu): **29–34s** (2s checkout, ~23s cache restore, ~4s `detect-docs-only` building/running `xtask`, 0–1s `cargo xtask check --pr`).
- `check-windows`: **57–68s** (8s checkout, ~18s missed cache probe, **28–30s** compiling and running `xtask` just to run `docs`!).
- Plus `deny` (~19s), `site` (~8s), `install-scripts-lint` (~23s), `install-scripts` on Ubuntu (~24s), Windows (~32s), and macOS (15m queue wait -> cancelled!).

### Skipping jobs without leaving required checks pending forever

Because the `main` ruleset (`id: 27307339`) requires status checks `check`, `check-windows`, `deny`, and `site` with exact context names:
- **Never** add a top-level `paths:` or `paths-ignore:` filter to `pr.yml` itself: GitHub never runs a skipped workflow, so the four required checks stay **Pending** forever and block merging.
- Instead, use one of two safe patterns:
  1. **Preferred — fast `scope` job inside `pr.yml` (shell/git, zero Rust):** compute boolean outputs (`docs_only`, `code`, `win_full`, `deps`, `site`, `install_scripts`) using `git diff --name-only` (in ~2–3s on `ubuntu-latest`, no checkout of cargo cache). Every required job (`check`, `check-windows`, `deny`, `site`) still exists and runs either its real steps or a 1-second no-op step (`if: needs.scope.outputs.code == 'true'` on heavy steps, keeping `needs: scope` without a job-level `if:` that would produce `skipped`? Note: GitHub *does* accept a `skipped` job result as passing for required checks when skipped via job-level `if:` inside a triggered workflow, **except** when a job is skipped by workflow-level `paths:`! Even safer: let a lightweight `echo` step execute so the check always reports `success`).
  2. **Non-required jobs (`install-scripts`, `install-scripts-lint`):** move to a separate workflow with `paths:` filter (never even starts a runner or reports red on unrelated PRs).

### Can docs-only detection run without compiling `xtask`?

**Yes.** The rule in `xtask/src/affected.rs:92-104` is six lines of pure path matching (`docs/**` excluding `docs/site/`, `*.md`, `LICENSE`, `.github/pull_request_template.md`). A tiny POSIX shell script (or `git diff --name-only` step in `scope`) implements the exact same check in **<1 second** with zero Rust compilation and zero cache restore. A unit test in `xtask` can assert parity between the shell/script rules and `affected::select` so they never drift.

What about `cargo xtask docs` itself? It runs three checks (`xtask/src/docs.rs:17-37`, `xtask/src/lint/mod.rs:95-100`):
1. Conflict markers across tracked text files.
2. Decision-ID uniqueness across tracked files.
3. Relative-link existence across `docs/**/*.md` (excluding `docs/site/src/`), `README.md`, and `AGENTS.md`.

All three are trivially implementable in ~50 lines of Node.js (already preinstalled on `ubuntu-latest` for `site`!), avoiding the `Swatinem/rust-cache` 23s restore on Ubuntu and the entire Windows runner startup (57–68s) on docs-only PRs. Keep `cargo xtask docs` for local use (or call the same Node script from `xtask` / verify parity in CI on `main`). **What catches a broken link/marker/ID:** the Node check inside `check` (Ubuntu) on every docs-only PR.

## 6. Install script jobs and external failures

### Exact files `install-scripts` and `install-scripts-lint` depend on

Today both jobs run on **every** PR regardless of files changed (`.github/workflows/pr.yml:103-153`).

- **Current scripts actually tested/linted:**
  - `build/install.sh`, `build/install.ps1` (both read `rust-toolchain.toml`)
  - `build/build-dev.sh`, `build/build-dev.ps1`
  - `build/test-build-dev.sh`, `build/test-build-dev.ps1`
  - `build/check-no-audio.sh`, `build/site-tag.sh` (linted by `build/lint-scripts.sh`)
  - `build/lint-scripts.sh`, `build/lint-scripts.ps1`
  - `packaging/fonts/fonts.sh`, `packaging/fonts/fonts.ps1`, `packaging/fonts/fonts.tsv`
  - `rust-toolchain.toml`
  - `.github/workflows/pr.yml` (or the new dedicated workflow file)
- **Gap discovered — 10 release/packaging scripts are NOT listed in `lint-scripts.sh` or `lint-scripts.ps1`:**
  - POSIX (`build/lint-scripts.sh:6`): omits `build/linux-package.sh`, `build/macos-package.sh`, `build/portable.sh`, `build/test-linux-package.sh`, `build/test-macos-package.sh`, `packaging/linux/postinstall.sh`, `packaging/linux/postremove.sh`.
  - PowerShell (`build/lint-scripts.ps1:10`): omits `build/portable.ps1`, `build/windows-installer.ps1`, `build/test-windows-installer.ps1`.
  - If extended to cover them, add `build/**`, `packaging/**`, `rust-toolchain.toml`, and the workflow path to the `paths:` filter.

Moving `install-scripts-lint` and `install-scripts` to a separate path-filtered workflow (neither is a required check) eliminates ~1m15s of Ubuntu+Windows compute plus a **macOS runner request on ~95%+ of PRs**.

### Stopping Docker exit 125 and macOS runner timeouts from looking like code faults

**Docker exit 125 (measured):**
- **16 of the 17** `install-scripts-lint` failures in the last 200 PR runs (all 6 sampled logs: `162815489264`, `162769019790`, `162673863058`, `162614124528`, `162508786981`, `162070004568`) failed with:
  ```text
  Unable to find image 'public.ecr.aws/ubuntu/ubuntu:24.04' locally
  docker: Error response from daemon: error from registry: Data limit exceeded
  Process completed with exit code 125.
  ```
- Commit `ee417608` (#649, O-192) previously moved from Docker Hub to AWS ECR Public to escape Docker Hub limits; shared GitHub-hosted runner IPs now exhaust ECR Public's anonymous bandwidth quota too.
- **Remedies:**
  1. **Preferred — drop Docker from `install-scripts-lint`:** `install-scripts (ubuntu-latest)` log (`162846147827`) confirms `ubuntu-latest` does **not** have `libasound2-dev` preinstalled (`Selecting previously unselected package libasound2-dev`), and `pkg-config` can be masked via a temp `PATH` wrapper when testing `--list` for missing `pkg-config` + `libasound2-dev`. That tests `build/install.sh --list` directly on the host with zero registry dependency and finishes in <1s!
  2. **Fallback if a clean container is still wanted:** run `docker pull` first (using `ghcr.io` or a pinned digest), and only treat a confirmed registry rate-limit/data-limit message as `::warning::` (skipping the container step without masking real `install.sh` bugs). Note: `install-scripts-lint` already verified `libasound2-dev` detection in `release.yml`'s `test-linux-packages` containers at release time.

**macOS runner queue timeouts (measured):**
- `pr.yml` `install-scripts (macos-latest)`: **17 of 30 (57%)** never started in the top-30 window; **101 of 200 (50.5%)** never started in the last 200 PR runs.
- `main.yml` `check-macos`: **10 of 30 (33%)** never started in the top-30 window; **62 of 200 (31%)** never started in the last 200 Main runs; **124 of 132 (93.9%)** of all-time failed Main runs.
- `release.yml`: **5** macOS jobs never started across the last 50 runs (including attempt 1 of `v0.8.164`, run `51984107328`).
- Why `timeout-minutes` does not help: GitHub cancels unscheduled jobs after ~15 minutes **before** the job starts; `timeout-minutes` only applies after runner assignment.
- **Remedies:**
  1. Path-filter `install-scripts` into its own workflow so macOS is requested only when `build/`, `packaging/`, or `rust-toolchain.toml` changes (and consider `ubuntu-latest` + `windows-latest` on every script PR, keeping `macos-latest` optional/non-blocking via a separate macOS workflow or `continue-on-error` only for runner-free cases? Note: GitHub does not expose "never started" to `if:` inside the same job).
  2. Move `check-macos` out of `main.yml` into its own workflow (e.g. `macos.yml`, triggered on push to `main` or scheduled nightly). `Main` immediately becomes cleanly green when Ubuntu and Windows pass; a real macOS test failure still turns `macos.yml` red; a macOS queue timeout no longer paints `Main` red.
  3. On `release.yml`, keep macOS required before publishing (see [section 10](#10-security-release-integrity-packaging-and-rollback)), because `release.yml` builds and tests the `.pkg` for players on Apple Silicon.

## 7. Rust cache health

### Repository cache usage vs limit (measured)

- `GET /repos/.../actions/cache/usage`: **`10,744,932,316` bytes (10.007 GiB, 10.745 GB) across 18 active caches — 100.07% of GitHub's 10 GiB limit.** Eviction is already triggered or imminent.
- **Current (active) caches (3 of 18, created 2026-12-29):**

| Key | Ref | Size | Created (UTC) | Last accessed (UTC) |
|---|---|---:|---|---|
| `v0-rust-check-Linux-x64-2c31b657-e80635ef` | `refs/heads/main` | 660.7 MiB | `2026-12-29T11:59` | `2026-12-29T22:13` |
| `v0-rust-check-Windows_NT-x64-775137bf-eedd63df` | `refs/heads/main` | 611.3 MiB | `2026-12-29T12:05` | `2026-12-29T22:13` |
| `v0-rust-check-macos-Darwin-arm64-c44ccd10-e80635ef` | `refs/heads/main` | 551.4 MiB | `2026-12-29T12:24` | `2026-12-29T22:23` |
| **Active total** | | **1,823.4 MiB (1.78 GiB)** | | |

- **Stale caches (15 of 18 = 8,423.7 MiB = 8.23 GiB = 82.2% of total!):**
  - `freebsd-15.2-2.3.2-amd64-v3` (`refs/heads/feat/P8-19-build-scripts`, last accessed 2026-12-19): **1,006.7 MiB** (deleted branch).
  - `apt-pkgs-linux-x64-ubuntu26-20261214.36.1-...` (`refs/heads/feat/P8-19-build-scripts`, last accessed 2026-12-19): **25.0 MiB** (deleted branch).
  - 13 superseded `v0-rust-check-*` entries on `refs/heads/main` from 2026-12-14, 15, 19, and 26: **7,392.0 MiB** (4 Linux, 4 Windows, 5 macOS).

Deleting the stale entries immediately frees ~8.2 GiB. GitHub also auto-evicts caches unused for 7 days, so keeping `cache-all-crates: false` and avoiding PR-branch saves keeps steady-state usage near 1.8–3.6 GiB (one or two lockfile generations across 3 OSes).

### Hit rate and restore time (measured across 30 PR runs)

| Job | Hit rate | Full match | Restore/step time (min / med / max) | Key requested |
|---|---|---|---|---|
| `check` (Ubuntu) | **30 / 30 (100%)** | 30 / 30 | 17.2s / **23.3s** / 35.0s | `v0-rust-check-Linux-x64-2c31b657-e80635ef` |
| `check-windows` | **0 / 30 (0%)** | 0 / 30 | 15.0s / **17.4s** / 26.1s *(wasted)* | `v0-rust-check-windows-Windows_NT-x64-775137bf-eedd63df` |

**Root cause of the 0% Windows PR hit rate (verified verbatim in job logs):**
- `Swatinem/rust-cache@d1527c8f...` (`v2.9.3`) defaults to `add-job-id-key: true`.
- `main.yml:17` uses job ID `check` (with matrix OS), saving `v0-rust-check-Windows_NT-x64-775137bf-eedd63df`.
- `pr.yml:42` uses job ID `check-windows`, requesting `v0-rust-check-windows-Windows_NT-x64-775137bf-eedd63df`.
- Because `pr.yml:51` sets `save-if: false`, it never populates the `check-windows` prefix either. **Every single Windows PR gets `No cache found.` and downloads 299 crates from crates.io.**
- **Fix (one line):** set `shared-key: check` (or `add-job-id-key: false`) on `Swatinem/rust-cache` in `pr.yml` (and `main.yml` / `release.yml`, keeping OS/arch in the key — `Swatinem/rust-cache` already appends OS and arch automatically).

Note also in the cache configuration log: `Environment considered` lists **both** Rust `1.100.1` and `1.99.1` (the runner ships `1.100.1` as default while `rust-toolchain.toml` pins `1.99.1`), so every GitHub runner image toolchain bump rotates all 3 caches (~1.8 GiB) even when `rust-toolchain.toml` does not change.

### What is recompiled despite a cache hit (measured)

- On **Ubuntu PRs (cache hit):** **0 external crates** are recompiled in `clippy` (30 of 30 runs), and only the **9 workspace crates** are checked/recompiled (`oxysol`, `oxysol-audio`, `oxysol-core`, `oxysol-mcp`, `oxysol-mst`, `oxysol-music`, `oxysol-snapshot`, `oxysol-tui`, `xtask`) — expected because `cache-workspace-crates: false`.
- On **Windows PRs (cache miss):** **all 299 external crates** plus all 9 workspace crates are downloaded and compiled from scratch (30 of 30 runs).
- On **`main` Windows (cache hit):** external crates are warm (`clippy` drops from 111.1s to 39.5–44.5s; `Post Run Swatinem/rust-cache` takes med 0s, max 45s when saving a new lockfile key).
- **Save behavior:** `pr.yml` sets `save-if: false` (read-only cache — correct for PR security / avoiding cache poisoning), `release.yml:50` sets `save-if: false`, `release.yml` `build` uses no cache (clean release builds, also fitting the 14 GB disk on ARM64 runners), and `main.yml` is the sole writer.

## 8. Duplicate work across PR, main, and release

Because `main` requires `strict_required_status_checks_policy: true` (up-to-date branch before merge) and PRs squash-merge to `main`, **the tree tested on the PR is identical to the commit merged to `main` (and later promoted to `release`)** — except for `OXYSOL_VERSION` (patch count rises by 1 on merge).

| Check / work | PR (`pr.yml`) | Main (`main.yml`) | Release (`release.yml`) | Safe to remove? |
|---|---|---|---|---|
| `fmt`, `mst check`, `lint` | Ubuntu + Windows | Ubuntu + Windows + macOS | Ubuntu + Windows + macOS | **Yes on `release.yml` and redundant OSes on `main.yml`:** deterministic, OS-independent (except CRLF, already checked on Windows PR/`main`). Wait: keep `fmt`/`mst`/`lint` on Ubuntu PR + once on `main` (not macOS). |
| `clippy` (`--all-targets`) + `tui-check` | Ubuntu + Windows | Ubuntu + Windows + macOS | Ubuntu + Windows + macOS | Redundant on `release.yml` when `release` commit already passed `main.yml` (Wait: verify with a `main` green check or keep compile-only!). |
| `check-no-audio.sh` | Ubuntu | Ubuntu | No (musl `build` compiles it) | Keep on PR + `main`. |
| `cargo test --workspace` + `e2e` + `dev-bridge` + `dev-mcp-live` | Scoped (or all on `*`) on Ubuntu + Windows | Full on Ubuntu + Windows + macOS | **Full again on all 3 OSes** | **Yes on `release.yml` if `check` is gated by confirming `main.yml` passed for the exact commit SHA** (via `gh api` status check in `guard`, with a `force_check` input fallback — saves **11m45s** per release!). What still catches faults: `main.yml` (for the identical SHA) + `release.yml`'s own clean `build` and `test-*` installer jobs. |
| `cargo test` **doc tests** | Skipped (`--tests`) | Run | Run | Keep on `main` only. |
| `sync-metadata --check` | Not run | Run | Run | Cheap (<1s); keep on `main`. |
| `site` script tests | Always run in `pr.yml` | Not run | Run in `release.yml` `site` | Keep in `pr.yml` (only ~1s) and `release.yml` (guards deployment). |
| `build` compiling `xtask` cold | Warm on Ubuntu, **cold on Windows (0% cache)** | Warm | Cold in `tag` (29s) and `package` (34s) | `tag` only needs `cargo xtask version --tag`, and `package` only needs `sbom-bundle` and `sums` — minor (~45s total). |
| `detect-docs-only` + `check --pr` calling `affected` twice | Ubuntu PR (`detect-docs-only` 4s + `check --pr`) | N/A | N/A | Replaced cleanly by shell `scope` job (section 5). |
| `check --pr` building `oxysol` across multiple `cargo` steps | 4–6 invocations | 4 invocations (`test`, `mcp`, `dev-bridge`, `mcp-build`) | 4 invocations | Small refactor in `xtask/src/check.rs` saves compile/link overhead. |
| `cargo xtask release` invoked repeatedly per shell script | — | — | `portable.sh`, `linux-package.sh`, `macos-package.sh`, `windows-installer.ps1` invoke `cargo run --quiet -p xtask -- ...` ~6–9 times each | Minor; cargo up-to-date check is fast, though resolving binary path once is cleaner. |

Total measured duplicate time between `main` and `release` on `v0.8.164`: **6m21s Ubuntu + 11m45s Windows + 11m09s macOS = ~29 runner-minutes** (plus **11m45s wall-clock** on every release) re-running the exact same `cargo xtask check` on the exact same commit `main.yml` had to pass before `promote` could push it to `release`!

Note on squash merges and `strict_required_status_checks_policy`: with `up to date` enforced, a single PR's squash commit matches its PR tree byte-for-byte. The only exception is `OXYSOL_VERSION` (embedded by `build.rs` from `git rev-list --count`), so keeping `tests/e2e` version tests on `main` and `release`'s `test-*` installer version checks (`--version` matches `$TAG`) catches version-string regressions.

## 9. Stacks of pull requests, rebases, and cancelled runs

### Measured cancellation cost

| Window | Cancelled / total runs | Never-started jobs inside cancelled runs | Elapsed Ubuntu min | Elapsed Windows min | Elapsed macOS min | Total elapsed runner-min | Rounded-up billable-min eq. (private-repo 1×/2×/10×) |
|---|---:|---:|---:|---:|---:|---:|---:|
| Top-30 PR window (`2026-12-29T13:22`–`22:07Z`, 51 total runs) | **20 / 51 (39.2%)** | 25 | 65.8 min | 82.7 min | 0.8 min | **149.3 min** | 323 Linux-min |
| Last 200 PR runs (`2026-12-24`–`29`) | **68 / 200 (34.0%)** | 108 | 227.0 min | 303.3 min | 3.5 min | **533.7 min** | 1,186 Linux-min |

Breakdown of the 68 cancelled PR runs (200-run window):
- **62** superseded by a newer push on the same branch (`concurrency: cancel-in-progress: true`).
  - Of all 68 cancelled runs, **30 (44.1%) started within 15 seconds of another run on the same branch!** Log timestamps show stack updates (e.g., `2026-12-29T19:57:27Z`, `20:03:53Z`, `20:08:32–34Z`) firing multiple `synchronize`/base-update runs for `refactor/P8-17-a1..a4` in the same second.
- **4** passed all required checks and were cancelled only because `install-scripts (macos-latest)` never got a runner.
- **2** other cancellations.

Per-job elapsed minutes wasted in the 200-run window: `check-windows` **278.2 min (52.1%)**, `check` **169.4 min (31.7%)**, `install-scripts (windows-latest)` 25.1 min, `install-scripts (ubuntu-latest)` 19.4 min, `install-scripts-lint` 17.6 min, `deny` 14.3 min, `site` 6.4 min, `install-scripts (macos-latest)` 3.5 min.

(Public repository note: standard GitHub-hosted runner minutes are free, so the real cost is queue contention, delayed feedback, and rate-limited ECR Public / GitHub API churn — not dollars.)

### How to reduce cancellations (opinion)

1. **Batch stack registration / avoid re-running pushes:** push all branches of a stack once (locally verified before pushing), then register the stack once — do not push, change base, and re-register in separate steps while CI is mid-flight.
2. **Use `main`'s merge cadence carefully:** because `strict_required_status_checks_policy: true` is active, merging one PR forces every other open PR to update its branch and re-run CI. Prefer stacks (`docs/tech/workflow.md#stacks-of-pull-requests`) for waves of 3–5 ready PRs rather than serial auto-merges.
3. **Move non-required `install-scripts*` to a path-filtered workflow** and **fix `check-windows` cache + scope**: even when a rebase does cancel a run, wasted minutes drop sharply (from ~17m Windows to ~1–2m for non-system PRs).
4. **Ignore `draft` PRs** (note `pr.yml` currently omits `ready_for_review` and triggers on `opened`, `synchronize`, `reopened` even for drafts; opening unfinished branches as drafts and gating on `!github.event.pull_request.draft` skips CI during force-pushes — add `ready_for_review` to `types:` if adopted).
5. **Avoid `cancel-in-progress: true` surprises on `merge`:** current `concurrency` group `pr-${{ github.event.pull_request.number }}` is correct for PRs; `promote` and `release` correctly use `cancel-in-progress: false`.

## 10. Security, release integrity, packaging, and rollback

### Permissions per job (measured)

| Workflow | Default `permissions:` | Elevated jobs | Assessment |
|---|---|---|---|
| `pr.yml` | `contents: read` | none | Least privilege — good |
| `main.yml` | `contents: read` | `promote`: `contents: read` (uses SSH deploy key) | Least privilege — good |
| `release.yml` | `contents: read` | `stabilize`: `contents: write`; `package`: `contents: read`, `id-token: write`, `attestations: write`; `publish`: `contents: write`; `site`: `pages: write`, `id-token: write` | Properly scoped per job — good |
| `site.yml` | `contents: read` | `site`: `pages: write`, `id-token: write` | Properly scoped — good (no ref guard; see below) |

### Secrets, deploy key, and rulesets (measured)

- **Deploy key:** `GET /repos/.../keys` shows **exactly 1** key: title `release promotion`, `read_only: false`, `verified: true`, last used `2026-12-29T14:55:11Z`. Matches `workflow.md`.
- **`release` ruleset (`27307340`):** active; blocks deletion, non-fast-forward, and updates; bypass actor is `DeployKey` (`always`). Because any write deploy key bypasses this ruleset, keeping exactly one write deploy key is critical.
- **`main` ruleset (`27307339`):** active; requires PR (0 approvals), `require_extra_approval_for_unattributed_changes: true`, squash or rebase only, strict up-to-date required checks (`check`, `check-windows`, `deny`, `site`, GitHub Actions `integration_id: 15368`), blocks deletion and force pushes, no bypass actors.
- **Repository settings:** `allow_auto_merge: true`, `allow_merge_commit: false`, `allow_squash_merge: true`, `allow_rebase_merge: true`, `delete_branch_on_merge: true`. `secret_scanning: enabled`, `secret_scanning_push_protection: enabled`, **`dependabot_security_updates: disabled`**, `secret_scanning_non_provider_patterns: disabled`, `secret_scanning_validity_checks: disabled`.
- **Workflow secret hygiene:** `RELEASE_DEPLOY_KEY` is referenced only in `main.yml:57` -> `.github/actions/promote-release/action.yml:31`, never in `pr.yml` (safe against fork PRs). `.github/known_hosts` pins GitHub SSH host keys with `StrictHostKeyChecking=yes`.
- **Expression interpolation risk:** `.github/workflows/pr.yml:53` writes `run: cargo xtask check --pr origin/${{ github.base_ref }}` directly in the shell command instead of using `env:` like `pr.yml:36` and `pr.yml:77`. Risk is low while `branches: [main]` restricts `base_ref`, yet it violates standard Actions hardening.

### Pinned actions, tools, and container images (measured)

- **GitHub Actions:** **100% pinned to 40-char commit SHAs** with version comments across all 4 workflows and 7 composite actions.
- **Version drift:** `.github/workflows/pr.yml:61` pins `taiki-e/install-action` at `v2.91.6` (`cb21635f...`), while `.github/actions/setup-release-tools/action.yml:43` still pins `v2.91.2` (`796b71f4...`). Dependabot (`dependabot.yml`) tracks `github-actions` weekly but apparently missed updating the composite action (or a PR is pending).
- **Release binaries & checksums:**
  - `mdBook v0.4.52`: SHA-256 verified (`.github/actions/setup-mdbook/action.yml:12,25`).
  - `nFPM 2.49.2` (x86-64 & ARM64): SHA-256 verified (`build/linux-package.sh:5-6,153`).
  - `Inno Setup 7.1.1`: SHA-256 verified (`build/windows-installer.ps1:17-19,101`).
  - `cargo-deny@0.22.0`, `cargo-about@0.9.3`, `cargo-cyclonedx@0.5.10`: version-pinned via `taiki-e/install-action`.
  - **Gap — `build/lint-scripts.ps1:7`:** `Install-Module -Name PSScriptAnalyzer -Force -Scope CurrentUser` installs an **unpinned** version from PowerShell Gallery on every PR run (also spending 12s median).
  - **Gap — unpinned container images:** `.github/workflows/pr.yml:114` (`public.ecr.aws/ubuntu/ubuntu:24.04`) and `.github/workflows/release.yml:205-249` (`ubuntu:22.04`, `ubuntu:24.04`, `debian:12`, `debian:13`, `fedora:44`, `fedora:45`) use floating tags rather than digests (acceptable for distro compatibility testing in `release.yml`, undesirable for reproducible PR linting).
  - **Gap — `build/install.sh:4,624` and `build/install.ps1:4,478`:** download the `refs/heads/release.tar.gz` tarball over HTTPS with no checksum or signature check, and `build/README.md` advises piping `curl | sh` / `irm | scriptblock` from `main` (not a tagged release or `release` branch!). HTTPS + GitHub trust protects transport, not supply-chain pinning.
  - **Gap — `xtask/src/release/sbom.rs:64-78`:** `cargo cyclonedx` omits `--locked` (unlike `licenses.rs:51` and `build/*.sh` `cargo build --locked`).

### Dependency scanning (`deny.toml` and `about.toml`)

- **`deny.toml:1-7` and `about.toml:10-15` list only 4 targets** (`x86_64-pc-windows-msvc`, `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`, `aarch64-apple-darwin`). They **omit 3 of the 7 release targets**: `aarch64-pc-windows-msvc`, `x86_64-unknown-linux-gnu`, and `aarch64-unknown-linux-gnu`! Consequently, `cargo deny` on PRs does **not** scan the Linux glibc ALSA (`alsa`/`alsa-sys`) or Windows ARM64 dependency graphs. (Per-target release license reports still work because `xtask/src/release/licenses.rs` overrides `targets`.)
- `dependabot_security_updates` is `disabled` in repository settings (weekly `dependabot.yml` covers Cargo group updates, though GitHub's immediate advisory PRs are off).

### Promotion, tags, checksums, provenance, and `site`

- **Promotion:** `promote` runs one at a time (`concurrency: promote-release`, `cancel-in-progress: false`), checks `git merge-base --is-ancestor`, and does a plain fast-forward push (`no --force`). Good.
- **Tags:** computed deterministically from first-parent commit count since `metadata.toml`'s `version` line changed (`v<major>.<minor>.<patch>`). `resolve-tag` fails if the tag exists at a different commit, skips publishing if a release already exists on that commit, and flags `promote=true` when `stable=true` meets an existing pre-release.
- **Checksums:** `xtask/src/release/sums.rs` writes deterministic sorted lowercase SHA-256 hex for every file in `release/` except `SHA256SUMS` itself. Good.
- **Provenance:** `.github/actions/attest/action.yml` runs `actions/attest-build-provenance@4d101475...` (`v4.2.2`) over `release/*` (including archives, packages, installers, SBOM bundle, and `SHA256SUMS`). Good.
- **Immutable releases:** `GET /repos/.../releases` confirms every release from `v0.5.0` through `v0.8.164` has `"immutable": true`. Per GitHub documentation (not exercised live in this repo), immutable releases lock tags and assets (deleted tag names cannot be reused) while still allowing toggling `prerelease` / `latest` / notes / title.
- **Two `release.yml` bugs in `site` and `stabilize`:**
  1. **Re-running `site` in `release.yml` always fails** (`v0.8.164`, run `51984107328`, attempt 7, job `160777491192`): `Error: Multiple artifacts named "github-pages" were unexpectedly found for this workflow run. Artifact count is 2.` Fix: pass a unique `artifact-name: github-pages-${{ github.run_attempt }}` to `upload-pages-artifact` and `deploy-pages` (or rely on `site.yml`).
  2. **`release.yml`'s `site` job lacks `concurrency: github-pages`** (present in `site.yml:15`), allowing concurrent Pages deployments if both run at once. Also `stabilize` does not trigger `site` (if the release was a pre-release, the site already linked it; if a release tag differed or needed updating, `site.yml` must be dispatched manually).
- **`site.yml` lacks a branch guard:** it can be dispatched from any branch with `pages: write`, `id-token: write`. Acceptable for repo maintainers with write access, though guarding on `refs/heads/main` or `refs/heads/release` (unless a preview flag is set) reduces accidents.
- **Dead code in `release.yml:169`:** `if [ "$MODE" = "archive-both" ]` matches no matrix entry.
- **Release `check` inconsistency:** `release.yml:52-55` runs unconditional `sudo apt-get update || true; sudo apt-get install -y libasound2-dev` instead of `.github/actions/install-alsa`.
- **Pages config:** `GET /repos/.../pages` reports `build_type: "workflow"`, `https_enforced: true`.

### Should promotion or release wait for macOS?

- **`promote` (`main.yml`):** **No (opinion).** Keep `promote` waiting on Ubuntu and Windows only (with `check-macos` moved to its own workflow). Section 3 shows 0 real macOS-only bugs in repository history (both failures were cross-platform races), while 124 of 132 failed `Main` runs were macOS runner timeouts. Blocking `promote` on macOS would freeze `release` on roughly one third of merges.
- **`release.yml`:** **Yes — keep macOS required for `build` and `test-macos-package` before `publish` (opinion).** Never ship an untested `.pkg` or unbuilt ARM64 Mach-O binary. For `release.yml`'s `check` job, dropping the duplicate check when `main.yml` already passed for the commit SHA (section 8) removes the wasted 15-minute `check (macos-latest)` queue wait seen on `v0.8.164` attempt 1!

### Installers and packaging on each system

| System | Artifact(s) | Tested in CI | Gaps / risks found |
|---|---|---|---|
| Windows x64, ARM64 | Per-user Inno Setup `7.1.1` `.exe` + `-portable.zip` | Silent install, upgrade, `/REMOVEFONTS=no`, default silent uninstall, locked-font report, unrelated-font survival, data survival, portable check | Unsigned (SmartScreen warning, documented). `packaging/windows/oxysol.iss:53-54` tasks `addtopath` and `installfont` omit `Flags: checkedonce`, so an upgrade re-checks tasks the user previously unchecked. |
| Linux x64, ARM64 (glibc) | `.deb`, `.rpm` via nFPM `2.49.2` (ALSA, glibc 2.35) | Install, dep check, `ldd`, `--version`, PTY start without sound device, reinstall font replacement, `fc-list`, removal preserving unrelated font (6 distros × 2 arches) | `build/test-linux-package.sh:210` hardcodes English string `"sound is unavailable: no working audio device was found."` (breaks silently if locale text changes). `ubuntu-22.04` standard support ends 2027-06-01 (documented in `workflow.md`). |
| Linux x64, ARM64 (musl) | Static `-portable.tar.gz` (`--no-default-features`) | **Build only — never executed in CI** | No smoke test runs `./oxysol --version` or checks archive contents / `oxysol.portable` marker in a container (e.g. `alpine`). |
| macOS ARM64 | Unsigned `.pkg` (`pkgbuild`/`productbuild`) + `-portable.tar.gz` | Install, reinstall font replacement, `--version`, `codesign -dv` (`Signature=adhoc`), portable check, manual removal | Unsigned / unnotarized (Gatekeeper warning, documented). `.pkg` installs fonts system-wide into `/Library/Fonts/` and has no built-in uninstaller. |

Also note **additional scope item** not in the ten numbered questions: `build/README.md` documents three script-only targets (`i686-pc-windows-msvc`, `x86_64-apple-darwin`, `x86_64-unknown-freebsd`) that are never built in CI (intentional per T-61), and `packaging/windows/oxysol.iss`, `build/portable.*`, `build/*-package.*`, and `packaging/linux/post*.sh` are outside `lint-scripts.*` (covered above).

### Way back from a bad release

Immutable releases prevent editing, replacing, or deleting-and-reusing a published tag/asset. The actual rollback path is **roll-forward** (documented in `docs/tech/workflow.md:375`):
1. Immediately mark the bad release's notes with a warning (allowed under immutable releases) and, if a prior good release exists, optionally point `site.yml` at the previous good tag (`gh workflow run site.yml -f tag=v<previous>`) so new players stop downloading the broken build from the website!
   - **Gap:** `docs/tech/workflow.md` does not document running `site.yml -f tag=v<previous>` as an immediate player-facing mitigation while a fix is built.
2. Revert the bad commit on `main` (or merge a fix PR), wait for `main.yml` to promote the new commit to `release`, and run `release.yml` to publish the next patch version `v<major>.<minor>.<patch+1>`.
3. Data safety: schema migrations in `src/storage/schema.rs` are forward-only; if a bad release bumped `user_version`, older binaries refuse to open newer saves untouched (O-228) — so rollback of the site download link cannot downgrade players who already opened the bad release and wrote a newer schema. Document that constraint alongside the rollback steps.

## Repository document inaccuracies

| Document and location | What it says | Actual state (evidence) |
|---|---|---|
| `docs/tech/workflow.md:130,146` | Implies the PR rust cache accelerates both PR jobs before scope detection | `check-windows` has **0/30** cache hits (`pr.yml:42,49` job ID mismatch) and does not run `detect-docs-only` |
| `docs/tech/workflow.md:130,146` & `xtask/src/affected.rs:229` | Says `docs/site/` is not docs-only (accurate), without noting `docs/site/{book.toml,build.js,builder/**,...}` returns `packages(&[])` | Still triggers full `clippy`, `tui-check`, `lint`, `architecture`, and `e2e` on non-Rust site edits |
| `docs/tech/workflow.md:380` | "We do not know whether GitHub allows this [`stabilize`] while releases are immutable" | GitHub immutable-release docs allow updating `prerelease`, `latest`, title, and notes (assets/tags stay locked); not tested live here |
| `docs/tech/workflow.md:563` | Pages source "(used by `release.yml`)" | Also used by `site.yml` |
| `docs/tech/workflow.md:341` | "If only `site` fails... deploy it alone" | Does not warn that `gh run rerun` on `release.yml`'s `site` fails with `Multiple artifacts named "github-pages"` (`51984107328` attempt 7) |
| `docs/tech/workflow.md:558` | Summarizes `main` ruleset settings | Omits `require_extra_approval_for_unattributed_changes: true` (present in ruleset `27307339`) and `dependabot_security_updates: disabled` |
| `docs/tech/decisions.md:153` (`T-37`) | `deny.toml` "covers the four release targets" | Stale since T-25 expanded to 7 targets (`deny.toml:1-7` and `about.toml:10-15` still miss `aarch64-pc-windows-msvc` and both Linux glibc targets) |
| `docs/tech/decisions.md` (`T-19`, `R-12`) | `T-19` still reads as current push-to-`release` automatic deploy; `R-12` spells `Solitare` | Superseded by `R-16`, `R-17`, `R-20` (and typo in `R-12`) |
| `build/windows-installer.ps1:38`, `build/linux-package.sh:88`, `build/macos-package.sh:82` | Hint says `cargo install cargo-about --version 0.9.3 --locked` | Missing `--features cli` (present in `build/portable.sh:113`, `build/portable.ps1:55`, `build/README.md:98`) |
| `docs/tech/architecture/packages.md` (`xtask` row) | Lists `xtask` subcommands | Omits `release` |

## Findings by priority

| Priority | Finding | Evidence | Impact |
|---|---|---|---|
| **P0** | **`check-windows` has a 0% Rust cache hit rate (0/30)** due to job ID mismatch (`check-windows` vs `check`) with `Swatinem/rust-cache` default `add-job-id-key: true` | `pr.yml:42,49`, `main.yml:17`, logs `pr_52624231128_check-windows.log` (`No cache found.`), `main_52618622263_check_(windows-latest).log` (`Cache hit`) | Adds ~4 min to every Windows PR and downloads 299 crates each run |
| **P0** | **Repository cache is at 100.07% of the 10 GiB limit** (`10,744,932,316` bytes, 18 entries); **82.2% (8.23 GiB) is stale**, including 1,006.7 MiB from deleted branch `feat/P8-19-build-scripts` | `GET /actions/cache/usage`, `gh cache list` | Risks evicting active `main` caches unexpectedly |
| **P1** | **`tests/e2e/main.rs` takes 254–447s on Windows vs 16–31s on Ubuntu** (11.5–28.5× slower); `tests/integration/main.rs` is 28–55× slower | `main_52618622263` / `pr_52622440260` logs; `src/storage/open.rs:99` (`delete` journal, `FULL` sync) | Accounts for ~50% of total Windows runtime even after cache fix |
| **P1** | **Non-required macOS jobs turn 60% of PRs and 94% of failed Main runs red** (17/30 PR, 101/200 PR, 124/132 all-time failed Main runs never got a runner) | Job API JSON; `pr.yml:123`, `main.yml:31` | Masks real failures behind constant false reds |
| **P1** | **`install-scripts-lint` fails on AWS ECR Public `Data limit exceeded` (exit 125)** in 16 of 200 PR runs | `pr.yml:114`; logs `162815489264` et al. | Unrelated PRs fail for external registry quota |
| **P1** | **Docs-only, site-only, and unrelated PRs still start Windows, run `install-scripts` on 3 OSes, and compile `xtask`** | `pr.yml:42-153`, `xtask/src/affected.rs:229`, runs `52529266080`/`52528150787` | 57–68s Windows + 15m macOS queue + wasted `clippy`/`e2e` on non-code PRs |
| **P1** | **All 3 newer release targets are missing from `deny.toml` and `about.toml`** (`aarch64-pc-windows-msvc`, `x86_64/aarch64-unknown-linux-gnu`) | `deny.toml:1-7`, `about.toml:10-15` | ALSA (`linux-gnu`) and Windows ARM64 deps bypass PR `cargo-deny` checks |
| **P1** | **Re-running `release.yml`'s `site` job always fails** (`Multiple artifacts named "github-pages"`), and `site` lacks `concurrency: github-pages` | `release.yml:385-422`; run `51984107328` attempt 7 (`160777491192`) | Blocks recovery inside the release workflow |
| **P2** | **`release.yml` repeats the full 3-OS `cargo xtask check`** already passed on `main` (~29 runner-min, ~11m45s wall time, plus 15m macOS queue risk) | `release.yml:37-57`, `main.yml:11-57`, `v0.8.164` attempt 1 | Doubles release duration and exposes release to macOS queue aborts |
| **P2** | **10 release/packaging scripts are never linted** by `lint-scripts.sh` / `lint-scripts.ps1` | `build/lint-scripts.sh:6`, `build/lint-scripts.ps1:10` | Shell/PowerShell bugs in installers escape PR checks |
| **P2** | **Stack registration bursts caused 30 of 68 cancelled PR runs within 15s** (533.7 elapsed runner-min wasted in 5 days) | 200-run PR window (`2026-12-29T19:57–20:08Z`) | Queue contention and wasted CI compute |
| **P2** | **Repeated `cargo` invocations in `xtask check --pr`** rebuild/link `oxysol` 4–6 times | `xtask/src/check.rs:196`, PR #997 log | Extra compile/link time on both OSes |
| **P2** | **Static musl portable archives are built but never executed in CI** | `release.yml:109-125` (no test job for musl) | Broken startup or missing archive file would ship unnoticed |
| **P2** | **`pr.yml:53` interpolates `${{ github.base_ref }}` directly in `run:`** | `.github/workflows/pr.yml:53` | Inconsistent shell hardening |
| **P2** | **`PSScriptAnalyzer` is installed unpinned; `pr.yml` misses `assets/icon/` for `site`; `taiki-e/install-action` drifted (`v2.91.6` vs `v2.91.2`)** | `build/lint-scripts.ps1:7`, `pr.yml:61,80`, `setup-release-tools/action.yml:43` | Supply-chain drift and missed favicon rebuild |
| **P2** | **`test-windows-installer.ps1` / `oxysol.iss` task flags lack `checkedonce`**; `test-linux-package.sh:210` hardcodes English error text | `packaging/windows/oxysol.iss:53-54`, `build/test-linux-package.sh:210` | Upgrades reset unchecked tasks; locale edit breaks package check |
| **P3** | **`dependabot_security_updates` disabled**; `sbom.rs` omits `--locked`; `release.yml:52-55` skips `install-alsa`; dead `archive-both` branch (`release.yml:169`); `cargo-about --features cli` hint drift; `site.yml` lacks ref guard; `install.sh`/`install.ps1` lack tarball checksum verification; `build/README.md` points `curl \| sh` at `main` | Repo settings, `sbom.rs:64-78`, `release.yml:52-55,169`, `build/*`, `site.yml` | Minor hygiene, consistency, and supply-chain hardening |
| **P3** | **Doc inaccuracies** listed in [Repository document inaccuracies](#repository-document-inaccuracies) | See table above | Misleads maintainers |

## Proposed repairs

One repair = one small PR, ordered by impact-to-risk ratio. None drops a check without naming what still catches the fault.

| Order | Repair (one PR each) | Files | Saved time / effect | Risk | Size | How to verify | Owner setting change? |
|---:|---|---|---|---|---|---|---|
| 1 | Delete 15 stale caches (8.23 GiB, incl. 1.0 GiB `feat/P8-19-build-scripts`) | *(GitHub UI / API only — no PR)* | Frees 8.23 GiB (100.07% → ~17.8% of 10 GiB) | Low | XS | `gh api repos/.../actions/cache/usage` shows ~1.8 GiB | **Yes** (owner runs cache delete) |
| 2 | Fix `Swatinem/rust-cache` key mismatch (`shared-key: check` across workflows) | `.github/workflows/pr.yml`, `main.yml`, `release.yml` | **~4m** per Windows PR (est.; 0% → ~100% hit rate) | Low | XS | Confirm `Cache hit for: v0-rust-check-Windows_NT-...` in PR `check-windows` log | No |
| 3 | Add `aarch64-pc-windows-msvc` and `x86_64/aarch64-unknown-linux-gnu` to `deny.toml` and `about.toml` (update T-37) | `deny.toml`, `about.toml`, `docs/tech/decisions.md` | Closes ALSA & Win-ARM64 license/advisory blind spot | Low | XS | `deny` job green on PR; `cargo deny check` covers 7 targets | No |
| 4 | Move `check-macos` out of `main.yml` into `macos.yml` (push to `main` + nightly schedule) | `.github/workflows/main.yml`, `.github/workflows/macos.yml` (new), `docs/tech/workflow.md` | Eliminates 124/132 false-red `Main` runs; real macOS failures still red in `macos.yml` | Low | S | Next push to `main` stays green even if macOS queues out | No |
| 5 | Move `install-scripts` and `install-scripts-lint` to path-filtered `install-scripts.yml`; replace Docker pull with host `install.sh --list` check (masking `pkg-config` via `PATH`) | `.github/workflows/pr.yml`, `.github/workflows/install-scripts.yml` (new), `docs/tech/workflow.md` | Drops ~1m15s/PR + macOS requests on ~95%+ PRs + eliminates ECR exit 125 | Low | S | Touch `build/install.sh` in a test PR; verify `--list` detects missing ALSA and passes | No |
| 6 | Add fast shell `scope` job in `pr.yml` + Node docs check (no `xtask` build on docs-only/site-non-src PRs); all 4 required checks always report; add `assets/icon/` to `site` trigger; fix `pr.yml:53` `env: BASE_REF` | `.github/workflows/pr.yml`, `build/check-docs.js` (or `docs/site/`), `xtask/src/affected.rs` (parity test) | Docs-only PRs: ~57–68s Win + ~30s Ubu → **~5–10s total** (est.) | Med | M | Open docs-only PR and `assets/icon/` PR; verify all 4 required checks succeed and broken link fails | No |
| 7 | Implement scoped Windows PR check (Clippy + `oxysol --lib --bins` + compile-all; full Windows on system paths from [section 4](#4-assessment-of-the-scoped-windows-pr-proposal)); full Windows stays on `main` | `.github/workflows/pr.yml`, `xtask/src/check.rs`, `xtask/src/affected.rs`, `docs/tech/workflow.md` | Non-system PRs: Windows **~12m → ~1m30s–2m30s** (est.; Ubuntu becomes critical path at ~5m35s) | Med | M | Run PR touching `crates/core` (slim Win) and PR touching `src/`/`xtask/` (full Win) | No |
| 8 | Use fast SQLite test settings (`synchronous = OFF` or `:memory:`) in non-durability `tests/e2e` journeys while keeping `persistence.rs` and `tests/integration/sqlite_storage.rs` on default `delete` + `FULL` files | `tests/e2e/support/harness.rs`, `src/storage/` (test hook) | Windows `e2e`: **254–447s → ~25–50s** (est.) on both `main` and full PRs | Med | M | Compare `main` Windows `e2e` timings; verify `persistence.rs` and `sqlite_storage.rs` stay `FULL` | No |
| 9 | Fix `release.yml` `site` artifact name (`github-pages-${{ github.run_attempt }}`), add `concurrency: github-pages`, switch `release.yml` `check` to `install-alsa`, remove dead `archive-both` branch, align `taiki-e/install-action` to `v2.91.6` | `.github/workflows/release.yml`, `.github/actions/setup-release-tools/action.yml` | Makes `site` re-runs work; prevents concurrent Pages deploy; syncs pinned actions | Low | S | Re-run `site` on a test dispatch or verify YAML + dry run | No |
| 10 | Gate `release.yml` `check` on verifying `main.yml` passed for `GITHUB_SHA` (with `force_check` input override) | `.github/workflows/release.yml`, `.github/actions/`, `docs/tech/workflow.md` | **~11m45s wall-clock / ~29 runner-min** per release + removes macOS `check` queue aborts | Med | S | `dry_run` + one release checking an already-green `main` commit and a forced override | No |
| 11 | Extend `lint-scripts.sh` / `lint-scripts.ps1` to all 10 release/packaging scripts; pin `PSScriptAnalyzer` version | `build/lint-scripts.sh`, `build/lint-scripts.ps1` | Catches shell/PS bugs in release scripts before release day; removes unpinned install | Low | S | Run both lint scripts locally and in `install-scripts.yml`; fix any findings | No |
| 12 | Add smoke test for musl `-portable.tar.gz` archives in `release.yml` (e.g., `alpine` container checking `oxysol.portable` and `--version`) | `.github/workflows/release.yml`, `build/test-linux-package.sh` (or small script) | Catches broken musl startup/packaging before publish | Low | S | Run `release.yml` with `dry_run: true` | No |
| 13 | Add `Flags: checkedonce` on `oxysol.iss` tasks; read expected sound error from `locales/en-US/` in `test-linux-package.sh`; fix `cargo-about --features cli` hints; pass `--locked` to `cargo cyclonedx`; add `site.yml` ref guard | `packaging/windows/oxysol.iss`, `build/test-linux-package.sh`, `build/windows-installer.ps1`, `build/linux-package.sh`, `build/macos-package.sh`, `xtask/src/release/sbom.rs`, `.github/workflows/site.yml` | Fixes upgrade UX, fragile English assertion, CLI hint drift, lock enforcement | Low | S | Unit tests + `release.yml` `dry_run: true` | No |
| 14 | Consolidate `xtask/src/check.rs` per-package `cargo test` loop to reduce duplicate `oxysol` compiles; fix `build/README.md` `curl \| sh` ref and document `site.yml -f tag=v<prev>` rollback + `main` red-build policy + doc fixes | `xtask/src/check.rs`, `docs/tech/workflow.md`, `build/README.md`, `docs/tech/architecture/packages.md` | **~30–90s** compile savings (est.); accurate docs & rollback runbook | Low | S | `cargo xtask check --pr`; `cargo xtask docs` | No |
| 15 | Enable Dependabot security updates (and optionally consider secret-scanning validity checks / non-provider patterns) | *(GitHub UI / API only)* | Automated immediate advisory PRs alongside weekly updates | Low | XS | Verify in repository Security settings | **Yes** (owner toggle) |
| 16 | Evaluate Windows Defender exclusions / `lld-link` / `CARGO_PROFILE_DEV_DEBUG=0` (only if Windows stays >3m after #2, #7, #8) | `.github/workflows/pr.yml`, `main.yml` | Further compile/link cut (estimate: 20–90s) | Low–Med | XS | A/B compare on two identical runs | No |

Note on `pr.yml` draft skipping and stack discipline: consider adding `!github.event.pull_request.draft` (+ `ready_for_review`) in repair #6 if drafts are used during development; no repository setting change is needed.

## What could not be checked

- **PR runs older than the last 200** (`2026-12-24` to `2026-12-29`): 1,625 older PR runs were not fetched; older platform-only failures were searched through **all 132 failed `Main` runs** and **full git history** (`2026-11-15` to `2026-12-29`).
- **Compile vs link split inside Cargo `Finished in X`:** Cargo does not emit separate `rustc` and `link.exe` timings in standard CI output.
- **Individual test timings under 60 seconds:** libtest omits per-test timings unless nightly flags or `cargo-nextest` are enabled.
- **Live behavior of `stabilize` under immutable releases:** verified from GitHub documentation only, not triggered in this repository.
- **Secrets contents, billing usage, and organization-level settings:** out of reach / excluded from read-only checks.
- **Defender exclusion, `lld-link`, Dev Drive, and `cargo-nextest` gains on `windows-latest`:** listed as estimates only; no workflow was altered to benchmark them.
- **macOS real hardware and `ubuntu-22.04` image retirement (2027-06-01):** not exercised here; `build/test-linux-package.sh` and `workflow.md` already document the container migration path.
- **Pre-0.5 releases and the 30 oldest `release.yml` runs (of 80 total):** only the 50 most recent `release.yml` runs were inspected.
