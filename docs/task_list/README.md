# oXySol task list (MVP)

Started 2026-11-10. Revised 2026-11-20 for R-25: phases 4 to 9 were replanned.
Phases 0 to 9 are done, phase 10 is in progress.
Statuses synced with `main` on 2027-01-02.
Contract behind the cards: `docs/tech/architecture/**`. Decisions: `docs/tech/decisions.md`.

## Phases

Phase N has the version 0.(N−1).x, and closing it raises the version to 0.N.0 (T-113): phase 4 is 0.3.x, phase 9 is 0.8.x and ends with a stable 0.8 release,
phase 10 is 0.9.x, phase 11 is 0.10.x, phase 12 is 0.11.x; phase 13 starts with 1.0.0 (T-129). Phase 0 stands before the first version. The tags of phases 4 to 6 (v0.4, v0.5, v0.6) are one higher than this rule. Phase cards live in `docs/task_list/phase-NN.md`, numbered with two digits so that `phase-10.md` sorts last. DONE and TODO count the cards of each file (TODO includes
DRAFT and IN PROGRESS; a REJECTED card counts in neither). Micro cards in `micro.md` are not counted here; the Index lists the open ones.

| Phase | Version | Name | Goal | Status | DONE | TODO |
|---|---|---|---|---|---|---|
| 0 | — | Bootstrap | Repository, CI, release workflow and the first decisions | done | 21 | 0 |
| 1 | 0.0.x | Engine | Domain model and the game contract | done | 4 | 0 |
| 2 | 0.1.x | Games | Klondike, Spider, FreeCell, Pyramid, stock counters and the solver | done | 9 | 0 |
| 3 | 0.2.x | Terminal interface | Menus, board, settings, mouse, overlays, accessibility and polish | done | 51 | 0 |
| 4 | 0.3.x | Workflow, fixes, first card style and game | Harden the workflow first, close the fixes, add the card-style setting, the game menu, Swiss cards and Yukon | done | 51 | 0 |
| 5 | 0.4.x | Themes, colour vision, Spanish cards, Golf | Table and card-face settings, low vision, colour-vision modes, Spanish cards, Golf, Spider solver | done | 59 | 0 |
| 6 | 0.5.x | Themes as data, four-colour French, TriPeaks | Themes as data and the interface size scale, four-colour French cards, TriPeaks, game options, developer bridge | done | 20 | 0 |
| 7 | 0.6.x | Hungarian cards, Scorpion, FreeCell family | Hungarian suits, Scorpion, Wasp, Three Blind Mice and the FreeCell family, dev screenshots and batch runner, the solver review, faster checks and the fixes a test release needs | done | 108 | 0 |
| 8 | 0.7.x | Faster checks, better hints, Russian cards | Faster checks and better tests, dev layout linter and MCP server, settings and interface fixes, better hints, JSON snapshot, Russian and Portuguese suits, two themes, the first part of five languages, code review | done | 109 | 0 |
| 9 | 0.8.x | Final tests and the stable release | UI/UX test plan and journeys, fit and accessibility audits, terminal matrix, installers, release files and player site, the super hint, Canfield and La Belle Lucie, solvers for the Scorpion family and Canfield, the last texts of seven languages, polish, review and the stable 0.8 release with the new player site | done | 90 | 0 |
| 10 | 0.9.x | Seasons, comfort and clean-up | Clean-up, small fixes and better tests after the stable release (T-84), the cards of the architecture review of 2026-12-18, four features: equalizer, seeking, speed, menu music (T-109), three cards that make the code ready for another terminal, the look of the board, the settings and the windows (O-213 to O-223, O-226), the Monte Carlo family with its solver (O-195, O-275 to O-279), comfort of playing (O-259 to O-264, P10-01 to P10-03), the seasons as a whole and three of them (O-230, O-232 to O-235, O-241, O-242), a block mouse pointer (O-231), the MCP server (O-294, P11-04), the tools that open a win (O-296 to O-299), the origin of the music, the numbers in its ids and the themes of borrowed melodies (O-295, O-300, O-301), five sound sliders (O-229), the storage (O-224, O-228), and at the end six reviews, a new site in sixteen languages, the plan of phase 11 and the stable 0.9 release, about the beginning of January 2027 (O-265 to O-274, T-113, T-129) | in progress (now) | 65 | 20 |
| 11 | 0.10.x | Repairs and most of the seasons | What the reviews of phase 10 and the players find, with cards written by O-273, bug fixes, optimisation and clean-up; days of a season that the player sets (P11-01), then six international seasons and the sixteen of one language (T-119, T-128); the MCP server for agents (P11-02, P11-03, P11-05); the credits window (P11-06); instruments and new signs for the music sheets (P11-07, P11-08); O-291, a small repair of the menu. Release about the beginning of February 2027 (T-129) | planned in part | 0 | 30 |
| 12 | 0.11.x | The game in a browser | A WebAssembly version as a separate build, about March 2027: a library that simulates a terminal in the browser for Ratatui, two entry points, `app-web` and `app-tui`, and new crates with separate concerns (T-129) | no cards yet | 0 | 0 |
| 13 | 1.0.x | From 1.0.0 on | Starts with the release of version 1.0.0 (T-129) | no cards yet | 0 | 0 |

## Roles

Roles name a model tier, never a model (decision R-26). The orchestrator picks a concrete model of the tier at dispatch.

| Tier | Examples |
|---|---|
| Huge (very large) | Fable, Astra, Carbon |
| Large | Opus, Neon |
| Medium | Helium, Terra |
| Small | DeepSeek Flash, Ember, Mistral Nano, Luna |
| Very small | local models of 10B to 60B parameters |
| Embedded | local models below 10B parameters |

| Role | Tier | Used for |
|---|---|---|
| Orchestrator / reviewer | Large | splits work, dispatches, reviews every PR and turns on its auto-merge, checkpoints F-01…F-03, phase gates, plan upkeep, GitHub settings (R-14) |
| Architect on escalation | Huge | only a contract question the orchestrator cannot settle |
| Implementer | Medium | contracts, keystone code, cross-cutting integration |
| Implementer | Small | fully specified work: scaffolding, screens, storage, workflows, documentation |
| Micro tasks | Small or very small | one small file, no project context, verified by a test or by eye |
| User | — | decisions, checks on real terminals, deployment |

The orchestrator dispatches medium and small implementers, each in its own worktree; two tasks run in parallel only when
their file lists do not overlap. Micro tasks run in parallel, and nothing may wait on a micro task.

Assignments are a starting heuristic, not a measurement. A micro task that fails its check twice goes to a small model; a
small-model task that fails its gate goes to a medium model; a medium-model task that fails twice goes back to the user,
who may call in a huge model.

## How a task flows

1. Branch from current `main`: `<type>/<ID>-<slug>`.
2. Do the card; change only its files; run `cargo xtask check --quick`.
3. Open a PR to `main` with the title `<type>(<scope>): <summary> [<ID>]`.
4. The orchestrator reviews the PR and turns on auto-merge (`gh pr merge <n> --squash --auto`). GitHub squash-merges it once
   the branch is up to date with `main` and the required checks (`check`, `check-windows`, `deny`, `site`) pass.
5. `main.yml` runs the full check on three systems and promotes the commit to `release`.
6. `release.yml` runs the full check again, builds Windows, Linux and macOS binaries, tags a
   pre-release and updates the site (R-17, T-21).
7. The phase gate reviews the merged diff and updates the Status column here.

Cards name their files on a **Files** line and, when they touch a hotspot file listed in
`docs/tech/workflow.md` ("Parallel work and shared files"), on a **Shared files** line; cards that share
one are serialized. Decision IDs a card needs are assigned in the card by the orchestrator.

Micro tasks add three rules: a card is workable only when its status is `READY` (the owning phase
task fills in exact signatures and flips `DRAFT` to `READY`); the agent reads only `AGENTS.md` and
its card; the work must fit one short session.

Statuses: `DRAFT`, `READY`, `TODO`, `IN PROGRESS`, `DONE`, `BLOCKED (reason)`.

## What the letters of an ID mean

| ID | Meaning |
|---|---|
| `P<phase>-NN` | a card planned ahead for that phase |
| `O-NN` | a card that turned up while its phase was running: a finding or a request |
| `BF-NN` | a bug fix: the game does something wrong, and the card repairs it. Numbered through all phases |
| `U-NN` | work only the owner can do |
| `F-NN` | a checkpoint of the orchestrator |
| `M-NN` | a micro task (`micro.md`) |
| `R-`, `T-`, `D-` | a decision in `docs/tech/decisions.md`, not a card |

A card keeps its ID for good, also in another phase. Many cards of phase 10 were planned ahead and still have an `O`; they were written before this rule (2026-12-26). `BF` is in use since 2027-01-01; the repairs before it have an `O` or a `P`.
A `BF` card shows how to see the fault, what the player notices, and the test that fails before the repair. Its branch is `fix/BF-NN-slug`.

## Implementer-lane order

Cards that share a file (their **Shared files** line, or the same **Files** entry) run one after another; the rest may run in
parallel. Each phase ends with its gate; the next phase starts when the gate is green.

1. Phase 4 (0.3.x), workflow first: O-50 (user setting) and O-51 … O-57 (P1), then O-58 … O-66 (P2), O-67 (P3). Small and Medium
   in parallel where the files differ.
2. Phase 4, fixes: O-37, O-38, O-39 (Small, micro), O-35 (Small).
3. Phase 4, card style: P5-02 (Small) → O-34 (User + Medium) and U-02 (User; reviews M-19…M-24).
4. Phase 4, the rest: P4-07 (Medium) and P3-29 (Medium) → P4-06 (Medium) → P4-08 (Small) → P4-09 (Medium) → P4-10 (Medium, after its
   DRAFT is finalized by the orchestrator). **Milestone: 0.4 closed** (workflow closed, card style and game menu in place, Yukon).
5. Phase 5 (0.4.x): P3-32 and P3-33 (Small) → P3-34 and P3-35 (Medium) → P5-03 (Small); P5-04 Golf (Medium) and P5-05 Spider solver
   (Medium) in parallel. **Milestone: 0.5.**
6. Phase 6 (0.5.x): done, gate passed 2026-11-27. **Milestone: 0.6.** The other open phase 6 cards moved to phase 7
   (review 2026-11-26).
7. Phase 7 (0.6.x): done, gate passed 2026-12-09. **Done:** the card style, the games and the dev screenshots (P7-04 to P7-09, P7-57), the solver and
   check cards of lanes A and B up to O-153, the achievement storage and events O-121 and O-158, the FreeCell family step
   P7-10 and P7-11, the game families P7-59 and P7-60 (T-72), and the SOLID findings P7-61, P7-62, P7-64, P7-65 and
   P7-69, then P7-63, P7-66, P7-67 and P7-68 (T-73), P7-70 app, O-159 achievements screen, P7-71 exhaustive matches,
   P7-72 player docs for 0.7 (README, wiki, site in nine languages), P7-73 help label and P7-74 the quit question
   under the size notice, and the gate cards from the QA of 2026-12-09 (T-75): P7-75 site and documents, P7-76
   16-color contrast and the Dutch and German guide labels. Version 0.7.0 (#454).
   **Milestone: 0.7, a test release of the full game.**
8. Phase 8 (0.7.x): the table in `phase-08.md`, "Order of work and pairs" (T-68, T-69, T-70), with lane C for the solver and hint
   cards, since T-70 and T-88 P8-58 → P8-59 → P8-60 → P8-79 → P8-80 → P8-81 → P6-15 → P8-61 → P6-17 → O-137 part 1 → P7-13 → O-137 part 2 (T-99) → P6-11 → P6-10 towards one shared solver
   engine (decision T-70); the interface half of P8-31 stays in lane A: faster checks and developer tools → tests →
   interface → engine and snapshot → clean code beside the card style and music → documentation. Small cards that touch the same
   files share a pull request. Since T-84 nine small cards of phase 9 fill the lanes that wait: P7-01, P9-05, P9-07, P9-17, then P9-18 to P9-22; the listen buttons P8-72 → P8-73 (T-86) come before the translations. The interface half of T-88, P8-82 → P8-83 → P8-84, runs beside the solver cards; P8-85 follows them (T-90). The acceptance test of 0.7 (`docs/tech/reviews/acceptance-0.7.md`) closed it: v0.7.269 was
   released as stable, then version 0.8.0 (#731). **Milestone: 0.8.**
9. Phase 9 (0.8.x): done, ended with the stable release 0.8.164 on 2026-12-26. The order was: the music player P9-30 → P9-70 and P9-31 (T-86), P8-32 and P8-05 from phase 8 (T-84) → P9-01 test plan (Medium) → P9-02 (Medium) with P9-04 (Medium) →
   P9-06 (Small, T-98), with the music sets P9-08 to P9-15, the solvers P9-27 and P9-28 (T-82) and then P9-26 (before the translations, T-70) alongside, and the release files P8-18 → P8-19 (parts a to f, thin workflows, T-105) → P8-25, done before U-03, and the player pages P9-32 → P7-02 and the themes P9-33 (after O-189) at any time (T-93), and the fixes of the three reviews P9-34 to P9-48 at any time, the cycle check P9-39 early (T-97), and the fixes of the acceptance test of 0.7 P9-50 to P9-63 at any time, P9-50 before P9-51 (T-103), then P9-77 (parts a to c), and P9-78 after P9-47, and P9-79 after P9-01, before the last translations are checked, then P9-80, and P9-81 after P9-56 and before the fit audit P9-03 (T-109), and the five languages P9-64 and the winter holidays P9-65 → P9-66 with P9-67 and P9-68, then P9-82 and P9-83, at any time (T-104, T-109), and the technical documents P9-69, parts a to d in order, at any time (T-106) →
   seven languages (T-62): P9-16 at any point before, then P9-29, and the words P9-49 → the translations P9-23 and P9-24 → P9-25 → P9-03 (Small) → U-03 (User) → P8-01 (Medium) → P9-75 (Medium) → P8-02 (Medium) → F-03 (orchestrator) →
   P8-03 (Small + User). **Milestone: the stable 0.8 release, with the new player site (T-111).**
10. Phase 10 (0.9.x), in progress. **Done:** the clean-up P8-17 and O-204, and the cards of the architecture review O-193, O-198 to O-202; the seasons as a whole O-210, O-230, O-232 to O-234
   and two of them, Winter Holidays O-235 and Carnival O-242; the games of Monte Carlo O-195, O-275 to O-277 with their solver O-278 and their documents O-279; the look O-213 to O-217, O-219, O-220, O-222, O-223, O-226, O-231; sound O-205 to O-208, O-229; the origin of the music O-295; storage O-224, O-228, O-264; the parts of the games O-194;
   moving P10-01 to P10-03; the icons that start the game O-292; CI and CD O-266; and the small cards O-262, O-293, O-281, O-282, O-285 to O-290, P10-04; fewer keys for a move O-259; the analysis O-203; the MCP server O-294; the developer tools for the wins O-296 to O-298; the bug fix BF-01. O-280 is rejected.
   **Open, side by side:** the season O-241 (idea and look are merged, two of ten pieces of music are ready on their branch); the ids of the music O-300, the themes of borrowed melodies O-301; the win choice O-302; the developer tools P11-04 → O-299; windows O-221 and O-261;
   terminal O-211 → O-212; comfort O-260, O-263.
   **End:** O-265, O-267 to O-269 → O-271 → O-270 → O-272 → O-273 → O-274. The map with every arrow is in `phase-10.md`, "Map of the phase". **Milestone: the stable 0.9 release (T-113).**
11. Phase 11 (0.10.x): P11-01 first, then the seasons by their first day (T-128): O-251 → O-244 → O-256 → O-246 → O-252 → O-243 → O-254 → O-239 → O-238 → O-258 → O-245 → O-247 → O-255 → O-248 → O-253 → O-257 → O-250 → O-249 → O-225 → O-236 → O-237 → O-240.
   Beside them the MCP server after O-294, P11-02 → P11-03 → P11-05, the credits window P11-06 after O-295, the music sheets P11-07 and P11-08 one after the other, the repairs after the release, planned by O-273, and O-291. **Milestone: 0.10, about the beginning of February 2027 (T-129).**

Micro tasks run alongside; `micro.md` lists what each one waits for. Fifteen of them need only P0-01.

## Index

Every card has exactly one row here and one heading in `docs/task_list/phase-NN.md`. Cards moved to a new phase keep their ID.
Status: DONE, TODO, IN PROGRESS (some parts of the card are merged; the card says which), DRAFT (a card the orchestrator finalizes before dispatch), or REJECTED (the owner decided against it).

### Phase 0 — Bootstrap

| ID | Task | Owner | Depends on | Status |
|---|---|---|---|---|
| U-01 | Decisions, master prompt, repository | User | — | DONE |
| P0-01 | Repository skeleton and workspace | Haiku | U-01 | DONE |
| P0-02 | Master prompt in English with amendments | Haiku | P0-01 (the Polish original must be in git history first) | DONE |
| P0-03 | CI: pull requests, main, promotion | Haiku | P0-01 | DONE |
| P0-04 | Release workflow: build, tag, publish, site | Haiku | P0-03 | DONE |
| O-01 | Record roles, CI, seed and SQLite decisions (R-14…R-19) | not recorded (follow-up) | U-01 | DONE |
| O-03 | CI actions on Node 24 | not recorded (follow-up) | P0-03 | DONE |
| O-04 | Release builds only by manual dispatch | not recorded (follow-up) | P0-04 | DONE |
| O-08 | Release targets: Windows x64, Linux x64/arm64 musl, macOS arm64 | not recorded (follow-up) | O-04 | DONE |
| O-22 | No-sound CI build, cache tuning, author and third-party licences | not recorded (follow-up) | — | DONE |
| O-36 | Version scheme: patch counts merges, minor counts phases, the plan ends at 0.9 | Sonnet | — | DONE |
| O-40 | Player site in nine languages and a refreshed README | Opus | O-30 | DONE |
| O-41 | Seven more interface languages in code, offered once translated | Opus | P3-37 | DONE |
| O-42 | Interface translation: German (de-DE) | Antigravity (text only), checked by Opus | O-41 | DONE |
| O-43 | Interface translation: French (fr-FR) | Antigravity (text only), checked by Opus | O-41 | DONE |
| O-44 | Interface translation: Italian (it-IT) | Antigravity (text only), checked by Opus | O-41 | DONE |
| O-45 | Interface translation: Brazilian Portuguese (pt-BR) | Antigravity (text only), checked by Opus | O-41 | DONE |
| O-46 | Interface translation: Ukrainian (uk-UA) | Antigravity (text only), checked by Opus | O-41 | DONE |
| O-47 | Interface translation: Dutch (nl-NL) | Antigravity (text only), checked by Opus | O-41 | DONE |
| O-48 | Interface translation: Spanish (es-ES) | Antigravity (text only), checked by Opus | O-41 | DONE |
| O-49 | Workflow review: CI, release and agent workflows | Opus | — | DONE |

### Phase 1 (0.0.x) — Engine

| ID | Task | Owner | Depends on | Status |
|---|---|---|---|---|
| P1-01 | Engine domain model | Sonnet | P0-01 | DONE |
| P1-02 | Game contract and session | Sonnet | P1-01 | DONE |
| F-01 | Checkpoint: engine contract | Opus (Fable only if Opus cannot settle a contract question — R-14) | P1-02 | DONE |
| P1-03 | Comment lint and phase 1 gate | Haiku | P1-02, P0-03, M-01…M-06 | DONE |

### Phase 2 (0.1.x) — Games

| ID | Task | Owner | Depends on | Status |
|---|---|---|---|---|
| P2-01 | Klondike (Draw 1, Draw 3) | Sonnet | F-01 | DONE |
| P2-02 | Spider (1, 2, 4 suits) | Sonnet | P2-01 | DONE |
| P2-03 | FreeCell | Haiku | P2-01 | DONE |
| P2-04 | Pyramid (Relaxed, Classic) | Haiku | P2-01 | DONE |
| P2-05 | Gate: game rules and flow tests | Sonnet | P2-01…P2-04 | DONE |
| P2-07 | Forced-win detection and the finishing moves | Sonnet | P2-06 | DONE |
| P2-08 | Solver for winnable deals | Sonnet (Fable may be consulted for the search design) | P2-07 | DONE |
| P2-06 | Stock pass and deal counters in the engine | not recorded (follow-up) | P2-05 | DONE |
| O-02 | Phase 2 gate follow-ups | not recorded (follow-up) | P2-05 | DONE |

### Phase 3 (0.2.x) — Terminal interface

| ID | Task | Owner | Depends on | Status |
|---|---|---|---|---|
| P3-01 | TUI foundation | Sonnet | P1-02 | DONE |
| P3-02 | Board geometry and rendering | Sonnet | P3-01, P2-01 | DONE |
| P3-03 | Board controller | Sonnet | P3-02 | DONE |
| P3-04 | Menus and game selection | Haiku | P3-01 | DONE |
| P3-05 | Settings screen | Haiku | P3-01 | DONE |
| P3-06 | Mouse on the board | Haiku | P3-03 | DONE |
| P3-07 | Overlays: help, pause, win, dialogs | Haiku | P3-03 | DONE |
| P3-08 | Accessibility: announcer and tests | Haiku | P3-03 | DONE |
| P3-09 | Gate: TUI | Sonnet | P3-04…P3-08, P4-03 | DONE |
| P3-11 | Board guidance: focus aura, action line and guide panel | Sonnet | P3-06, P3-08, P3-10 | DONE |
| P3-12 | Board counters, the no-undo mode and copying the seed | Sonnet | P3-11, P4-04, P2-06 | DONE |
| U-04 | Interface review: usability and readability | Fable with Opus (owner request, 2026-11-16) | P3-12, P3-13, O-14 | DONE |
| P3-14 | Readable card faces | Sonnet | U-04 | DONE |
| P3-15 | Screen layout: game information apart from controls | Sonnet | U-04, P3-14 | DONE |
| P3-16 | Zoom: card size by keyboard and console font | Sonnet | U-04, P3-15 | DONE |
| P3-17 | Tab moves the focus | Haiku | U-04 | DONE |
| O-16 | Full-screen option | Sonnet | U-04, P3-16 | DONE |
| P3-18 | Guide panel on screens slightly too small | Sonnet | U-04, P3-15 | DONE |
| P3-19 | Auto-finish a won game | Haiku | P2-07, P3-15 | DONE |
| P3-20 | Winnable deals only | Sonnet | P2-08 | DONE |
| P3-21 | Aura options and the stock recycle button | Haiku | U-04, P3-14 | DONE |
| P3-22 | Localization templates and localized key names | Haiku | P3-15 | DONE |
| P3-23 | Colors: 16-color swatches, mark contrast, High Contrast board edge | Haiku | U-04 | DONE |
| P3-24 | Menus, settings and statistics polish | Haiku | P3-17 | DONE |
| P3-25 | Footer keys as mouse buttons | Haiku | P3-15 | DONE |
| P3-26 | Possible moves panel | Sonnet | P3-15, P3-18 | DONE |
| P3-27 | Quick options during the game and defaults in Settings | Sonnet | P3-19, P3-21, P3-26 | DONE |
| O-23 | Modal fixes: scroll bar, Close shortcut, focus between selector rows | Sonnet | P3-18, P3-25 | DONE |
| P3-28 | Docking modals to a side of the screen | Sonnet | O-23 | DONE |
| P3-30 | Themes Monokai and Dracula | Haiku | P3-23 | DONE |
| P3-31 | Card back selection | Haiku | P3-30 | DONE |
| O-26 | Contrast fixes found by the UI inventory | Haiku | O-25 | DONE |
| P3-10 | How-to-play overlay and first-steps hint | not recorded (follow-up) | P3-07 | DONE |
| P3-13 | Large card faces: big suit and rank on medium and large cards | not recorded (follow-up) | P3-11 | DONE |
| O-06 | Unicode glyphs within WGL4 for the Windows console | not recorded (follow-up) | P3-02 | DONE |
| O-10 | Remove unused common locale keys | not recorded (follow-up) | M-17 | DONE |
| O-13 | Sync task list statuses with `main` | not recorded (follow-up) | — | DONE |
| O-14 | Game rules as a tab of the help window | not recorded (follow-up) | O-13, P3-10 | DONE |
| O-17 | Task cards for the owner's interface feedback of 2026-11-16 | not recorded (follow-up) | — | DONE |
| O-18 | Task cards for the owner's feedback of 2026-11-16 (second round) | not recorded (follow-up) | — | DONE |
| O-20 | Sync follow-up task statuses | not recorded (follow-up) | — | DONE |
| O-21 | Task cards for the owner's feedback of 2026-11-19 | not recorded (follow-up) | — | DONE |
| O-25 | UI inventory of colors, sizes and fonts | not recorded (follow-up) | — | DONE |
| O-27 | Sync the task list with `main` | Haiku | — | DONE |
| P3-37 | Language selector with flags in the main menu corner | Sonnet | P3-24 | DONE |
| P3-38 | Run selection wraps around: Down or `-` on the top card selects the whole run | Haiku | P3-26 | DONE |
| O-28 | Focused card drawn with a gap of felt inside its face | Haiku | — | DONE |
| O-29 | Screen-specific labels for Select and Back | Haiku | P3-26 | DONE |
| O-31 | Widen a console window the game owns to 130 columns | Antigravity | — | DONE |
| O-32 | Easy restart from the beginning, confirmed like Quit | Antigravity | P3-27 | DONE |
| O-33 | Statistics: scroll bars and a winnable mark per game | Antigravity | O-23, P3-24 | DONE |

### Phase 4 (0.3.x) — Workflow, fixes, first card style and game

| ID | Task | Owner | Depends on | Status |
|---|---|---|---|---|
| O-50 | Require up-to-date branches and auto-merge on main (repository setting) | Owner | O-49 | DONE |
| O-51 | `check --quick` runs every test target in one cargo call | Haiku | O-49 | DONE |
| O-52 | Lint: conflict markers in every tracked file | Haiku | O-49 | DONE |
| O-53 | Lint: decision ID uniqueness and references | Haiku | O-49 | DONE |
| O-54 | `check` writes a result file; `cargo xtask report`; PR template | Haiku | O-49 | DONE |
| O-55 | Pin GitHub Actions by SHA and add Dependabot | Haiku | O-49 | DONE |
| O-56 | cargo-deny on pull requests | Sonnet | O-49 | DONE |
| O-57 | English fallback for incomplete locales and `cargo xtask locale-diff` | Sonnet | O-49, O-41 | DONE |
| O-58 | Check pull requests on Windows as well | Haiku | O-49 | DONE |
| O-59 | Tests derive row counts instead of hard-coding them | Haiku | O-49 | DONE |
| O-60 | `cargo xtask worktrees`: list and remove worktrees of merged branches | Haiku | O-49 | DONE |
| O-61 | main: re-run jobs that never got a runner before failing | Haiku | O-49 | DONE |
| O-62 | Build the site on pull requests; check screenshots are current | Haiku | O-49 | DONE |
| O-63 | Take the version from the binary instead of a TUI build script | Sonnet | O-49 | DONE |
| O-64 | `cargo xtask preflight` and a local CI mode | Haiku | O-49 | DONE |
| O-65 | Release provenance, SBOM, immutable releases; pinned host key | Sonnet | O-49 | DONE |
| O-66 | Optimize the engine in test builds | Haiku | O-49 | DONE |
| O-67 | Small cleanups: pycache, site redeploy, xtask split, apt cache | Antigravity / Haiku | O-49 | DONE |
| O-37 | Mouse path for Pause and Possible moves on every screen width | Haiku | P3-16, P3-28 | DONE |
| O-38 | Settings save failure: alert and log once per session | Haiku | — | DONE |
| O-39 | Split files over 300 LOC found by the P3-09 gate | Antigravity | — | DONE |
| O-35 | Release archives carry the font licence (OFL) | Haiku | P5-01 (the font, `assets/fonts/OFL.txt` and `assets/fonts/NOTICE.md` exist) | DONE |
| P5-02 | Style-driven cards and graphics check | Haiku | P5-01, P3-05; the `Console` trait of P3-16 in `oxysol` (`src/`), which reads and sets the | DONE |
| O-34 | Windows Terminal: test the card font on a real machine | User + Sonnet | P5-02 | DONE |
| U-02 | Artwork review | User | P5-02, M-19…M-24 | DONE |
| P4-07 | Site: language landing page | Sonnet | O-40, O-62 | DONE |
| P3-29 | Settings: an Interface section (colors, aura, size, font) | Sonnet | P3-16, P3-21, P3-24, P3-27 | DONE |
| P4-06 | Automatic moves in statistics: failed attempts and streaks | Sonnet | P4-05 | DONE |
| P4-08 | Card style: Swiss suits (Unicode) | Haiku | P5-02 | DONE |
| P4-09 | Game menu: stars, favourites, families and search | Sonnet | P3-04, P3-17, O-59 | DONE |
| P4-10a | Game: Yukon (classic) | Opus | P4-09, P1-02 | DONE |
| P4-10b | Yukon variant: Russian Solitaire | Haiku | P4-10a | DONE |
| P4-10c | Yukon variant: Alaska | Haiku | P4-10b | DONE |
| P4-10d | Yukon variant: Moosehide | Haiku | P4-10c | DONE |
| P4-10e | Yukon variant: Australian Patience (stock, one pass) | Sonnet | P4-10d | DONE |
| P4-10f | Solver for the Yukon family: winnable deals and the statistics check | Opus | P4-10e, P2-08 | DONE |
| P4-01 | SQLite persistence | Sonnet | P3-01 | DONE |
| P4-02 | Logging, panic hook, entry point | Haiku | P3-01, M-18 | DONE |
| P4-03 | Autosave and resume | Sonnet | P3-03, P4-01 | DONE |
| P4-05 | Restarts counted separately in games without undo | Sonnet | P4-04, P3-12 | DONE |
| P4-04 | Statistics, game history and seed copying | not recorded (follow-up) | P4-03 | DONE |
| O-05 | Keep a double-clicked console open after a startup error | not recorded (follow-up) | P4-02 | DONE |
| O-07 | Portable mode: data next to the executable | not recorded (follow-up) | P4-01 | DONE |
| O-09 | Application icon for the Windows executable | not recorded (follow-up) | P0-01 | DONE |
| O-11 | `--seed` starts the game directly; typed keys stay in text fields | not recorded (follow-up) | P3-10 | DONE |
| O-15 | `--new-window` flag and the command-line options in Help | not recorded (follow-up) | O-05, O-14 | DONE |
| O-19 | `--new-window`: alacritty, kitty, wezterm and foot on Linux | not recorded (follow-up) | O-15 | DONE |
| P4-11 | Language selector: stray glyph, reachable with Up, Tab hint in the footer | Haiku | P3-37 | DONE |
| P4-13 | Process priority: `--priority` flag, Settings row, solver threads below the UI thread | Sonnet | P3-29 | DONE |
| P4-14 | Docs-only pull requests run a docs check instead of the full build; light `xtask` (O-67 F4) | Sonnet | O-62, O-64 | DONE |
| P4-12 | Statistics: a clear winnable column and a check for unchecked deals | Haiku | P4-04, P2-08 | DONE |
### Phase 5 (0.4.x) — Themes, colour vision, Spanish cards, Golf

| ID | Task | Owner | Depends on | Status |
|---|---|---|---|---|
| P3-32 | Table color and feel | Small | O-26, P3-29 | DONE |
| P3-33 | Card face tint | Small | O-26, P3-29 | DONE |
| P3-34 | Low-vision mode | Medium | O-26, P3-16, P3-29 | DONE |
| P3-35 | Color-blind modes | Medium | O-26, P3-29 | DONE |
| P5-03 | Card style: Spanish suits (Unicode) | Small | P4-08 | DONE |
| P5-04 | Game: Golf | Medium | P4-10a | DONE |
| P5-05 | Solver: Spider with 2 and 4 suits | Medium | P2-08 | DONE |
| X-01 | Spike: card font in real terminals | Sonnet (prototype) + User (testing) | P0-01 | DONE |
| F-02 | Checkpoint: graphics delivery | Opus (Fable only on escalation — R-14) | X-01 | DONE |
| P5-01 | Font builder and preview sheet | Haiku | F-02 | DONE |
| P5-06 | New game from seed: game first, then a seed from played games, random replay, five difficulty levels | Medium | P4-09, P2-08 | DONE |
| P5-07 | Better hints: a hint that leads toward a win | Medium | P4-10a | DONE |
| O-68 | Help window: a mouse click on the Keys and Command line tabs switches to them | Haiku | — | DONE |
| O-69 | Help window: one height for every tab; optional backdrop dimming | Haiku | — | DONE |
| O-70 | Language tooltip disappears when a window opens | Haiku | — | DONE |
| O-71 | Help window: a separator between the scrolling text and the footer | Haiku | — | DONE |
| O-72 | Docked Help: a margin between the version label and the panel | Small | — | DONE |
| O-73 | Docked Help: dim the selection in the pane without focus | Haiku | — | DONE |
| O-74 | Help window: one footer layout and scroll indicator on every tab | Medium | O-71 | DONE |
| O-75 | Windows: the active tab and the focused button look different | Medium | — | DONE |
| O-76 | Docking and pane focus keys shown where they apply | Small | — | DONE |
| O-77 | Docked Help: key and description on one line | Medium | O-74 | DONE |
| O-78 | Main menu: Resume set apart and balanced under the logo | Small | — | DONE |
| O-79 | Bottom key bar: keys in an accent colour | Small | — | DONE |
| O-80 | Language selector: quieter at rest, clearer when open | Small | O-70 | DONE |
| O-81 | Window title by context, en-US spelling and wording | Small | — | DONE |
| O-82 | Statistics footer: a space between `Copy seed` and `Esc Back` | Haiku | — | DONE |
| O-83 | Board footer: the `Do:` prefix is clipped when a side panel is open | Haiku | — | DONE |
| O-84 | Board footer and `Now:` row: no overflow into the status line; the source column kept | Sonnet | O-83 | DONE |
| O-85 | `Turned over` counter: counts what its label says | Small | — | DONE |
| O-86 | Settings: `Font face` shows its own value | Haiku | — | DONE |
| O-87 | Large cards: a spade with a clear stem | Haiku | — | DONE |
| O-88 | Stock card back: no stray marks in the centre | Haiku | — | DONE |
| O-89 | Keyboard focus skips face-down cards | Small | — | DONE |
| O-90 | Quick options: the app's selection colour, one name for Aura, real buttons | Small | O-75 | DONE |
| O-91 | Possible moves: readable unavailable entries, active ones first | Haiku | — | DONE |
| O-92 | Guide panel: `▶` means focus only | Haiku | — | DONE |
| O-93 | Footer: the `v: moves` highlight clears | Small | — | DONE |
| O-94 | Settings: unavailable rows dimmed; no reference to a missing screen | Haiku | — | DONE |
| O-95 | Statistics: a plain summary line and footer hints for the action bar | Medium | O-82 | DONE |
| O-96 | Settings: labelled Aura swatches, a Performance section, Left/Right in the footer | Small | — | DONE |
| O-97 | Statistics table: results by style, the legend's unchecked mark, local time | Small | O-95 | DONE |
| O-98 | Choose a game: en-US spelling, spacing, a key and wording for Winnable deals, full footer | Haiku | — | DONE |
| O-99 | Large cards: consider dropping the centred rank and suit line (optional) | Small | O-87 | DONE |
| O-100 | Spider and Pyramid: no `A` in slots that are not ace foundations | Small | — | DONE |
| O-101 | Yukon footer: `Enter: pick up` and `a: quick move` when a card can move | Small | — | DONE |
| O-102 | Settings: a live preview pane instead of the 4 × 1 swatch | Medium | — | DONE |
| O-103 | Settings in three tabs: Audio & Visual, Popular (default), Gameplay | Medium | O-102 | DONE |
| O-104 | FreeCell: a gap between the free cells and the foundations | Small | — | DONE |
| O-105 | Pyramid: blocked cards look different from playable ones | Small | — | DONE |
| O-106 | Covered cards: no clipped big pips (FreeCell, Yukon, Pyramid) | Medium | O-87 | DONE |
| O-107 | Yukon: column 7 never runs off the bottom | Medium | — | DONE |
| O-108 | Install scripts that check dependencies first (Linux, macOS, Windows) | Medium | — | DONE |
| O-109 | Full screen recovery and short CLI flags | Medium | — | DONE |
| O-110 | Quick move from the exposed waste pile | Medium | — | DONE |
| O-111 | Default console width and three window sizes | Medium | O-109 | DONE |
| O-112 | Roles by model tier instead of model names (R-26) | Large | — | DONE |
| O-113 | New game: described in the guide and a button on the board | Small | P3-35 | DONE |
| O-114 | Quick move can be turned off (Quick options and Settings) | Small | P3-35 | DONE |

### Phase 6 (0.5.x) — Themes as data, four-colour French, TriPeaks

| ID | Task | Owner | Depends on | Status |
|---|---|---|---|---|
| P3-36 | Themes as data and the interface size scale | Medium | P3-29, P3-30 | DONE |
| P6-18 | The interface size scale S / M / L / XL | Medium | P3-36 | DONE |
| P6-04 | Card style: four-colour French | Small | P5-03, P3-35 | DONE |
| P6-05 | Game: TriPeaks | Medium | P5-04 | DONE |
| P6-06 | More game options: Klondike passes and empty column, Spider deal, Golf wrap and King | Medium | P4-09, P3-27 | DONE |
| P6-07 | Dev bridge: headless driver, virtual clock and UI state snapshot | Medium | T-12, T-14 | DONE |
| P6-08 | Dev bridge: `--dev-bridge` JSON-lines protocol | Medium | P6-07 | DONE |
| P6-09 | Dev bridge: `--dev-log` structured log and determinism tests | Medium | P6-08 | DONE |
| P6-12 | Solver: no heap allocation per node | Medium | — | DONE |
| O-118 | Esc on the main menu asks whether to quit | Small | — | DONE |
| O-122 | No moves left: a dialog that the game cannot be won, with Restart, New game and Menu | Medium | — | DONE |
| O-123 | Game menu: scrolling by wheel and page keys, families that fold | Medium | — | DONE |
| O-124 | Help, Keys tab: the keys of the game menu | Small | O-123 | DONE |
| O-125 | How to play: the rules tab follows the game's options | Medium | P6-06 | DONE |
| O-126 | Seed screen: difficulty levels and played seeds under game options | Small | P6-06 | DONE |
| O-127 | A scroll bar on the game menu and the Settings list | Medium | O-123 | DONE |
| P6-01 | MIDI sequencer and synthesizer | Sonnet | P3-01 | DONE |
| P6-02 | Audio output and settings | Haiku | P6-01, P3-05 | DONE |
| P6-03 | Score-to-MIDI tool | Haiku | P0-01 | DONE |
| O-12 | Selectable sound styles and clearer sound status in Settings | not recorded (follow-up) | P6-02, P3-11 | DONE |

### Phase 7 (0.6.x) — Hungarian cards, Scorpion, FreeCell family

| ID | Task | Owner | Depends on | Status |
|---|---|---|---|---|
| P7-14 | Audio channels: master plus music, game, win and menu effects | Medium | — | DONE |
| P7-15 | Synth: a noise source with a simple filter | Medium | — | DONE |
| P7-16 | Score compiler: several channels, velocity and a dynamics envelope | Medium | — | DONE |
| P7-17 | Music catalog by genre and a random playlist | Medium | P7-14 | DONE |
| P7-18 | Settings: a Sound tab with sliders, a typed value and every switch | Medium | P7-14, P7-17 | DONE |
| P7-20 | Win celebrations: seven ids and a random choice | Medium | P7-14 | DONE |
| P7-19 | Menu sounds: emit the existing cues, add five per sound style | Medium | P7-44, O-151 | DONE |
| P7-21 | Win screen: the animation, Skip and the win-sound controls | Medium | P7-44 | DONE |
| P7-23 | Win animation: fireworks on every win | Small | P7-21 | DONE |
| P7-24 | Win animations: drum roll and trumpets, two variants each | Small | P7-23 (same registry file) | DONE |
| P7-35 | Sound output: survive device changes and small glitches | Medium | — | DONE |
| P7-36 | Crate `oxysol-music`: sequence and synthesizer leave `src/` | Medium | — | DONE |
| P7-37 | Synth for 4 to 8 parts | Medium | P7-36 | DONE |
| P7-38 | Crate `oxysol-mst`: grammar, parser and MIDI compiler | Medium | P7-36 | DONE |
| P7-39 | `.mst` formatter and checker rules | Medium | P7-38 | DONE |
| P7-40 | `cargo xtask mst`: fmt, build, check and the SHA-512 manifest | Medium | P7-39 | DONE |
| P7-41 | Roles in both styles; every score becomes `.mst` | Medium | P7-37, P7-40 | DONE |
| P7-42 | Crate `oxysol-audio`, part 1: library, tags, settings and engine | Medium | P7-41 | DONE |
| P7-43 | Crate `oxysol-audio`, part 2: device and switch-over | Medium | P7-35, P7-42 | DONE |
| P7-44 | Sound settings: four genres, four celebrations, menu music | Medium | P7-43, O-147 | DONE |
| O-142 | Quick options: volume and sound off | Small | — | DONE |
| O-143 | Settings: five tabs, no card preview on Sound and Gameplay | Medium | — | DONE |
| O-145 | Sound: a saved switch for all sound | Small | O-142 | DONE |
| O-146 | Settings and quick options: one row per sound | Medium | O-143, O-145 | DONE |
| O-147 | Settings: rows that depend on a switch | Medium | O-146 | DONE |
| O-149 | Settings: clear names and descriptions | Small | O-147 | DONE |
| O-150 | Quick options: one rule, saved for all games | Medium | O-146 | DONE |
| O-151 | Menu sounds: emit the two existing cues | Small | — | DONE |
| O-144 | Settings: listen to a sample on the Sound tab | Medium | O-147, P7-44 | DONE |
| P7-45 | Hear and measure a sheet: `mst render`, piece tests, author guide | Medium | P7-42 | DONE |
| P7-25 | Jazz piece, the pilot | Medium | P7-45, P7-52 | DONE |
| P7-27 | Pop piece | Medium | P7-25 and P7-47 accepted by the owner | DONE |
| P7-29 | Electro piece | Medium | P7-25 and P7-47 accepted by the owner | DONE |
| P7-31 | Calm piece | Medium | P7-25 and P7-47 accepted by the owner | DONE |
| P7-46 | Main-menu piece | Medium | P7-25 and P7-47 accepted by the owner; P7-44 to be heard in the game | DONE |
| P7-47 | Win piece: drum roll 1, the pilot | Small | P7-44, P7-45, P7-52 | DONE |
| P7-48 | Win piece: drum roll 2 | Small | P7-44; P7-25 and P7-47 accepted by the owner | DONE |
| P7-49 | Win piece: trumpets 1 | Small | P7-44; P7-25 and P7-47 accepted by the owner | DONE |
| P7-50 | Win piece: trumpets 2 | Small | P7-44; P7-25 and P7-47 accepted by the owner; P7-49 | DONE |
| P7-52 | `.mst`: every piece says what it conveys | Small | P7-41 | DONE |
| P7-51 | Remove the old loops and the placeholder | Small | all nine pieces | DONE |
| P7-04 | Card style: Hungarian suits (Unicode) | Small | P6-04 | DONE |
| P7-05 | Games: Scorpion and Wasp | Medium | P6-05 | DONE |
| P7-57 | Game: Three Blind Mice | Medium | P7-05 | DONE |
| P7-10 | FreeCell family: Baker's Game and a choice of 1 to 4 cells | Medium | P6-05, P6-12, P7-56 | DONE |
| P7-59 | Core: game families and one descriptor per variant | Medium | P7-10 | DONE |
| P7-60 | TUI: one presentation table per variant, family-level matches | Medium | P7-59 | DONE |
| P7-11 | FreeCell family: Eight Off and Seahaven Towers | Medium | P7-10, P7-60 | DONE |
| P7-12 | TriPeaks: an option without the King–Ace wrap | Small | P6-05 | DONE |
| O-116 | The bottom bar: `a`, `e` and `s` by preference, only the ones that are available | Medium | O-110 | DONE |
| O-117 | A setting for `e`: off, semi-automatic (to the focused pile) or automatic | Medium | O-116, O-150 | DONE |
| O-120 | Settings: clear game history and statistics (soft delete) | Medium | — | DONE |
| O-121 | Achievements: counters, rules and their storage | Medium | O-120 | DONE |
| O-158 | Events: one observer interface, a log and notifications | Medium | — | DONE |
| O-159 | Achievements: the screen, the icons and the menu entry | Medium | O-121, O-158 | DONE |
| P6-14 | Klondike solver: best-first, a canonical draw-1 talon, safe cards stay home | Medium | P6-12 | DONE |
| P8-23 | Solver review: every game, and the packed position where it fits | Medium | P6-14 | DONE |
| P7-55 | Klondike solver: no repeated talon steps, a short depth-first pass | Small | P6-14 | DONE |
| P6-16 | Golf and TriPeaks solvers: exact 64-bit keys, a proof by rank groups, lower budgets | Medium | P6-12 | DONE |
| P7-56 | Solver: one trait for packed words, 192 bits for FreeCell | Medium | P6-14 | DONE |
| P7-58 | Spider search: positions in chunks, at most 32 MiB | Medium | P7-56 | DONE |
| P8-45 | `check`: no test runs twice | Small | P7-54 | DONE |
| P8-46 | CI: less work before and after the check | Small | P8-45 | DONE |
| P8-48 | Sound: no second proof that the synthesizer repeats itself | Small | P7-54 | DONE |
| P8-51 | Smaller debug information, quicker engine tests | Small | P7-54 | DONE |
| O-152 | Storage: two windows keep each other's settings | Small | — | DONE |
| P8-57 | Six faults from the scenario pictures | Small | P7-09 | DONE |
| P8-52 | Ctrl+C asks before it quits | Small | — | DONE |
| P8-55 | New game: the search dialog does not flash | Small | — | DONE |
| O-153 | Light theme with color vision: a focus frame that is visible on dialogs | Small | — | DONE |
| P7-61 | Settings: one row family per sub-enum, no silent label | Medium | — | DONE |
| P7-62 | Help: one window with its tabs, no lost state | Medium | — | DONE |
| P7-63 | Dialogs: the win window and the text dialogs as their own types | Medium | P7-62 | DONE |
| P7-64 | Keys: each binding has a scope, Quit and the help tell the truth | Medium | — | DONE |
| P7-65 | Board: one table of the possible moves, one name per action | Medium | — | DONE |
| P7-66 | Piles: the kind of a pile is a property of `PileRef` | Medium | P7-59 | DONE |
| P7-67 | Board state: the effective waste key and the layout instead of copied settings | Medium | P7-65 | DONE |
| P7-68 | Main menu: one game picker stage, focus as types, entries as one table | Medium | — | DONE |
| P7-69 | Theme: every token in one table of its contrast pairs | Medium | — | DONE |
| P7-70 | App: one owner per screen, effects that say what they are | Medium | — | DONE |
| P7-71 | TUI: the remaining matches on project types are exhaustive | Small | P7-61, P7-62, P7-63, P7-64, P7-65, P7-66, P7-67, P7-68, P7-69, P7-70 | DONE |
| P7-72 | Player documentation for 0.7: README, wiki and site (English base, then translations) | Large | O-159 | DONE |
| P7-73 | Help: the stock action is called "Turn stock" | Small | P7-65 | DONE |
| P7-74 | Quit: the question also under the size notice | Small | P7-64 | DONE |
| P7-75 | Gate: the site and the documents for 0.7 | Small | P7-72 | DONE |
| P7-76 | Gate: 16-color contrast, and the Dutch and German guide labels | Medium | P7-69 | DONE |
| O-115 | Is it winnable? A check for the deal and for the current position | Medium | P5-05 (merged) | DONE |
| P7-06 | Screenshots: one SVG renderer for the dev bridge and the player site | Medium | P6-07 | DONE |
| P7-07 | Screenshots: deterministic PNG and image paths in the bridge `snapshot` | Medium | P7-06, P6-08 | DONE |
| P7-08 | Batch runner: `--dev-script` and `--dev-out` | Medium | P7-07, P6-09 | DONE |
| P7-09 | Baseline scenario pack and the viewport runner | Medium | P7-08 | DONE |
| O-128 | Font builder: reject a DOCTYPE or an entity in a glyph SVG | Small | — | DONE |
| O-129 | Hardcoded tokens: data-only files and one central `.codacy.yml` | Small | — | DONE |
| O-130 | xtask tests: one helper for unique temp directories | Small | — | DONE |
| O-131 | Player site: dictionaries without a prototype | Small | — | DONE |
| O-132 | Audit the console and priority `unsafe` blocks; record the Codacy dismissals | Medium | O-131 (only the `data.pages[index]` false positive stays in `landing.js`; O-128 already merged) | DONE |
| O-133 | Core: deduplicate bounded finish DFS and consolidate core test card helpers | Small | — | DONE |
| O-134 | Solver: clean `solver/mod.rs` dispatch, share search helpers and split Spider scoring | Small | — | DONE |
| O-135 | Solver: promote `WeightedBestFirst` and stratified `Beam` to `solver/search/`; split `scan_column` | Medium | O-134 | DONE |
| O-136 | Core engine: share pile transfer, hint rule scan and rank-adjacency helpers | Medium | — | DONE |
| O-139 | TUI test support: split the file and remove the copy in `headless` | Medium | — | DONE |
| O-140 | TUI tests: shared scroll-bar test helpers | Small | O-139 | DONE |
| O-141 | Core tests: shared deal and flow helpers | Small | O-133 | DONE |
| P7-53 | Test review: architecture, e2e and integration tests | Medium | P7-43 | DONE |
| P7-54 | Test review: where the time of the unit tests goes | Medium | P7-53 | DONE |
| O-156 | Shortcuts work with Caps Lock on | Medium | — | DONE |
| O-157 | Settings: `p` on "Fades on a win" plays the fade itself | Small | O-144 | DONE |
| O-30 | Player site: screenshots, both languages, latest release, build from source | Sonnet | — | DONE |

### Phase 8 (0.7.x) — Faster checks, better hints, Russian cards

| ID | Task | Owner | Depends on | Status |
|---|---|---|---|---|
| P8-06 | Layout linter: frame trace and the six rules | Medium | P6-09 | DONE |
| O-119 | Quick options always offer New game, Restart and the winnable check | Medium | O-115, O-117, O-150 | DONE |
| P6-15 | Pyramid: an exact 64-bit store, the dead test in the model, best-first for Relaxed | Medium | P6-12, P6-14, P7-56, P8-60, P8-81 | DONE |
| P6-17 | Spider 2 and 4 suits: a beam stratified by deals left | Medium | P7-58, P8-60 | DONE |
| P7-13 | Solver for the game options of P6-06 | Medium | P6-06, P6-14, P6-16, P6-17, P7-12, P7-55, P7-56, P8-60, P8-81, O-137 part 1 | DONE |
| O-137 | Solver: the rest onto the shared engine, legacy paths removed, the curated table again | Medium | O-134, P6-14, P6-15, P6-16, P6-17, P7-55, P7-56, P7-10, P7-11, P8-60, P8-61; part 2 also P7-13 | DONE |
| P6-11 | Hints off the redraw path, and no repeated positions | Medium | P5-07 | DONE |
| P6-10 | Hint and in-play check knowledge: full, or the player's with a stock memory | Medium | P5-07, O-115, P6-11, O-150 | DONE |
| P8-58 | Solver engine: visited table, preallocated heap, step buffers, memory test | Medium | P7-56, P7-58 | DONE |
| P8-59 | Solver engine: a cooperative stop in `oxysol-core` | Medium | P8-58 | DONE |
| P8-60 | Solver engine: one contract, dead tests everywhere, shared rules and board parts | Medium | P8-59, P7-10, P7-11 | DONE |
| P8-61 | Yukon family onto the engine: best-first, one comparison for a fit | Medium | P6-15, P8-60 | DONE |
| P7-03 | Technical documentation and README | Small | P8-14 to P8-16 | DONE |
| P8-04 | Card style: Russian suits (Unicode) | Small | P7-04 | DONE |
| P8-07 | Layout linter: `--dev-strict` gate | Small | P8-06, P7-08 | DONE |
| P8-69 | Snapshot crate: the SVG and PNG pictures as an injected tool | Medium | P8-06 | DONE |
| P8-08 | MCP inside the game: `--dev-mcp` | Medium (three parts, T-78) | P8-06, P7-07, P8-69 | DONE |
| P8-09 | Jazz piece 2 | Medium | P7-51 | DONE |
| P8-10 | Pop piece 2 | Medium | P7-51 | DONE |
| P8-11 | Electro piece 2 | Medium | P7-51 | DONE |
| P8-12 | Calm piece 2 | Medium | P7-51 | DONE |
| O-148 | Settings: a list that stays in place and notes that fit | Small | O-147 | DONE |
| P8-13 | Architecture review: dependencies, layers and responsibilities | Medium | P7-43, O-185 | DONE |
| P8-14 | Clean code: `oxysol-core` | Medium | P8-13, O-137, P8-44, P8-81 | DONE |
| P8-15 | Clean code: the screens of `oxysol-tui` | Medium | P8-14, P8-06, O-148 | DONE |
| P8-16 | Clean code: the rest of `oxysol-tui` | Medium | P8-15 | DONE |
| P8-22 | Integration tests: one shared harness, the missing storage tests | Medium | P7-53, P7-54 | DONE |
| P8-26 | E2E tests of the binary: nothing passes silently, the missing error paths | Small | P8-22 | DONE |
| P8-27 | Architecture tests: the rules as data, all boundaries of `AGENTS.md` | Medium | P8-22 | DONE |
| P8-28 | Engine tests of `crates/core/tests`: every variant pinned, every option played | Medium | P8-22 | DONE |
| P8-47 | `xtask`: music pieces in parallel, the lint reads a file once | Medium | P7-54 | DONE |
| P8-49 | Interface tests of the board: draw only what is checked | Medium | P7-54 | DONE |
| P8-50 | Interface tests of the settings and windows: move without drawing | Medium | P7-54 | DONE |
| P8-29 | Hints: a ranking per game, the stock last, cards back from a foundation | Medium | P6-11, P6-10, O-137 | DONE |
| P8-30 | Hints: say when the game can no longer be won | Medium | P8-29 | DONE |
| P8-31 | Solver at work: an animation and a real stop | Medium | O-115, O-137, P8-59 | DONE |
| P8-33 | Settings: the "No moves left" dialog can be switched off | Small | — | DONE |
| P8-34 | Snapshot: the decisions (settled by T-77) | Orchestrator with the owner | — | DONE |
| P8-35 | Snapshot: codes of cards, piles and moves | Small | P8-34 | DONE |
| P8-37 | Snapshot: the export of a game, JSON or TOML | Small | P8-35 | DONE |
| P8-40 | Snapshot: export the game from the board | Small | P8-37, P8-62 | DONE |
| P8-41 | Snapshot: the export beside the pictures of the developer tools | Small | P8-37, P7-08 | DONE |
| P8-70 | MCP: the state of the game as a tool | Small | P8-37, P8-41, P8-08 | DONE |
| P8-43 | Review of the error handling | Medium | P8-13 | DONE |
| P8-44 | Review of the logging | Medium | P8-43 | DONE |
| O-154 | WGL4 test: the real character set; old comments of the interface code | Small | O-153 | DONE |
| O-160 | Achievements: the rest of the list and the latest one in the corner | Medium | O-159 | DONE |
| P8-62 | Input: navigation and one command enum per screen | Medium | P7-64, P7-70 | DONE |
| O-165 | Scripts choose an action by its name, never by a count of key presses | Medium | P8-62, P8-68 | DONE |
| O-169 | xtask: git fixtures can fail, and ignore the host's git config | Small | O-168 | DONE |
| O-170 | xtask: `locale_diff` tested on its own repository | Small | O-169 | DONE |
| O-171 | xtask: the worktrees template leaves no folder behind | Small | O-168 | DONE |
| O-172 | xtask: tests for the lint exceptions and the flag parsers | Small | — | DONE |
| O-173 | xtask: the curated seed table can be generated for Scorpion | Small | — | DONE |
| O-174 | xtask: the error paths of `sync_metadata` | Small | — | DONE |
| O-175 | xtask: the missing branches of `worktrees` and `check_capture` | Small | O-171 | DONE |
| O-176 | xtask: unit tests that do not depend on live repository data | Small | — | DONE |
| O-177 | xtask: sharper assertions and honest test names | Small | — | DONE |
| O-178 | xtask: one behaviour per test | Small | O-177 | DONE |
| O-179 | Test-only modules follow the file naming of the tests | Small | P8-27 | DONE |
| O-183 | Preflight: a wrapped `Files` line and `{a,b}` in a path | Small | — | DONE |
| P8-63 | Code size: split the production files over 300 lines | Medium | — | DONE |
| P8-64 | Game menu: the title and the search stay in place | Small | P8-63 | DONE |
| P8-65 | Board messages: the right reason for every refusal | Small | P8-62 | DONE |
| P8-66 | Windows, docking and resizing | Medium | P8-62 | DONE |
| P8-67 | One word per concept in every language | Small | P8-65 | DONE |
| P8-68 | Player site: pictures of every family, the Pyramid winnable deals | Small | O-154 | DONE |
| O-161 | Site CI: the landing test, fragments, wiki and README links | Small | — | DONE |
| O-155 | Seed screen: the reason stays after a mouse click | Small | P7-19 | DONE |
| P8-53 | Settings, Sound: an icon to listen to every sample | Medium | O-148 | DONE |
| P8-54 | Settings: the preview follows the table color and the table feel | Small | — | DONE |
| P8-56 | "Winnable deals only": a row in the settings and a readable switch | Medium | O-148 | DONE |
| P8-71 | "Choose a game": the winnable note speaks of the chosen game | Small | P8-56 | DONE |
| P8-72 | Settings, Sound: fewer and clearer listen buttons | Small | P8-53 | DONE |
| P8-73 | Sound: a sample names its piece, and every row has its own turn | Medium | P8-72 | DONE |
| O-184 | One focus beside docked Help on every screen; the German moves footer fits | Small | P8-66 | DONE |
| O-186 | Every theme keeps its contrast with 256 colors | Small | P9-07 | DONE |
| O-187 | One unknown setting does not reset all the others | Small | — | DONE |
| O-188 | The moves panel is the only focus on the board | Small | O-184 | DONE |
| O-189 | Every theme keeps its contrast with 16 colors, or says which pair it cannot | Small | O-186 | DONE |
| O-190 | The tooltip of the language selector is no sticky hover while the mouse stays on it | Small | O-188 | DONE |
| O-191 | The MCP server removes the copy of the game also when Windows still holds it | Small | — | DONE |
| O-192 | CI pulls the Ubuntu image from a mirror without Docker Hub limits | Small | — | DONE |
| O-196 | `xtask lint` checks the cyclomatic complexity and the duplication | Medium | — | DONE |
| O-197 | CodeRabbit reviews on request, as an advisory reviewer | Small | — | DONE |
| P8-74 | MCP: our agents can start the server | Small | P8-08 | DONE |
| P8-75 | MCP: the list of games comes from the program | Small | P8-74 | DONE |
| P8-76 | MCP: the text of the screen on request | Small | P8-75 | DONE |
| P8-77 | MCP and the bridge: a game starts with chosen rule options | Small | P8-78, P8-81 | DONE |
| P8-78 | MCP and the bridge: a move is played by its code | Small | P8-76 | DONE |
| O-185 | Analysis: one place that knows the games, their variants and their options | Small | — | DONE |
| P8-79 | The shape: the list of names, the trait, two families as a pattern | Large | O-185 | DONE |
| P8-80 | Six families describe themselves | Small | P8-79 | DONE |
| P8-81 | The engine asks the rules: switch over, old tables removed | Small | P8-80 | DONE |
| P8-82 | Interface: a family has one name | Small | — | DONE |
| P8-83 | Interface: texts by key, one table per family, boards behind a trait | Small | P8-81, P8-82 | DONE |
| P8-84 | Interface: the options come from the games | Small | P8-81, P8-82 | DONE |
| P8-85 | The list of games as a value, and the copies in the tests | Small | P8-83, P8-84 | DONE |
| P8-86 | MCP: the server answers before the client gives up | Small | P8-77 | DONE |
| P8-87 | Scripts that build the developer version | Small | P8-86 | DONE |
| P7-01 | E2E harness and core scenarios | Small | P3-09, P4-02 | DONE |
| P9-05 | Card style: Portuguese suits (Unicode) | Small | P8-04 | DONE |
| P9-07 | New themes: Nord and Gruvbox | Small | P3-36 | DONE |
| P9-17 | Seven new languages: the list, plural rules and flags | Small | — | DONE |
| P9-18 | Translation: Czech (`cs-CZ`) | Small | P9-17 | DONE |
| P9-19 | Translation: Swedish (`sv-SE`) | Small | P9-17 | DONE |
| P9-20 | Translation: Turkish (`tr-TR`) | Small | P9-17 | DONE |
| P9-21 | Translation: Indonesian (`id-ID`) | Small | P9-17 | DONE |
| P9-22 | Translation: Romanian (`ro-RO`) | Small | P9-17 | DONE |

### Phase 9 (0.8.x) — Final tests and the stable release

| ID | Task | Owner | Depends on | Status |
|---|---|---|---|---|
| P8-32 | Super hint: the best move, found by the solver | Medium | P8-30, P8-31 | DONE |
| P9-30 | Player window: every piece in one list | Medium | P8-73 | DONE |
| P9-70 | The music goes on where the player window stopped it | Small | P9-30 | DONE |
| P9-31 | Player window: timbre, volume and the next piece | Small | P9-30 | DONE |
| P9-81 | Player window: every key is written where it works | Small | P9-31, P9-56 | DONE |
| P9-01 | UI/UX test plan | Medium | P8-04, P8-05, P7-03, P9-31 | DONE |
| P9-02 | Keyboard and mouse journeys per screen and per game | Medium | P9-01, P7-01 | DONE |
| P9-03 | Locale fit at the minimum size, all sixteen languages | Small | P9-01, O-57, P9-18 to P9-24, P9-29, P9-81 | DONE |
| P9-04 | Accessibility audit | Medium | P9-01, P3-34, P3-35 | DONE |
| U-03 | Terminal matrix | User | P7-01, P9-03, P8-19 | DONE |
| P8-05 | Game: Canfield | Medium | P7-05, P8-28, P8-83, P8-84 | DONE |
| P9-06 | Game: La Belle Lucie | Small | P8-05 | DONE |
| P9-08 | Jazz piece 3 | Medium | P8-09 to P8-12 | DONE |
| P9-09 | Pop piece 3 | Medium | P8-09 to P8-12 | DONE |
| P9-10 | Electro piece 3 | Medium | P8-09 to P8-12 | DONE |
| P9-11 | Calm piece 3 | Medium | P8-09 to P8-12 | DONE |
| P9-12 | Jazz piece 4 | Medium | P8-09 to P8-12, P9-08 | DONE |
| P9-13 | Pop piece 4 | Medium | P8-09 to P8-12, P9-09 | DONE |
| P9-14 | Electro piece 4 | Medium | P8-09 to P8-12, P9-10 | DONE |
| P9-15 | Calm piece 4 | Medium | P8-09 to P8-12, P9-11 | DONE |
| P9-27 | Solver: the Scorpion family | Medium | O-137 | DONE |
| P9-28 | Solver: Canfield | Medium | O-137, P8-05 | DONE |
| P9-26 | Winnable check: how hard is the win? | Medium | O-115, O-137, P9-06, P9-27, P9-28 | DONE |
| P9-16 | Text width: characters that take two cells | Medium | — | DONE |
| P9-23 | Translation: Simplified Chinese (`zh-CN`) | Small | P9-16, P9-17, P8-05, P8-32, P9-06, P9-26, P9-31, P9-49, P9-79 | DONE |
| P9-24 | Translation: Japanese (`ja-JP`) | Small | P9-16, P9-17, P8-05, P8-32, P9-06, P9-26, P9-31, P9-49, P9-79 | DONE |
| P9-29 | The last texts of the five languages from phase 8 | Small | P9-18 to P9-22, P8-05, P8-32, P9-06, P9-26, P9-31 | DONE |
| P9-25 | Player site in the seven new languages | Medium | P7-02, P8-25, P9-18 to P9-24, P9-29 | DONE |
| P8-18 | Review of the release files and choice of the tools | Medium | — | DONE |
| P8-19 | Installers and portable builds for every system, with thin workflows (parts a to f; was P8-19 to P8-21 and P8-24) | Medium | P8-18 | DONE |
| P8-25 | Player site: a download page for people who have never used a terminal | Medium | P8-19 | DONE |
| P9-32 | Player site: the rules and the keys come from the game | Medium | — | DONE |
| P7-02 | Player site and stable release procedure | Small | P9-32 | DONE |
| P9-33 | New themes: Tokyo Night and Miami Day | Small | O-189 | DONE |
| P9-34 | The stock tells why it is blocked, and the interface asks `Session` instead of replaying | Small | — | DONE |
| P9-35 | Storage answers one game and the best win without reading the whole history | Small | — | DONE |
| P9-36a | No cycles between `solver` and `screens`, and between `action` and `app` | Small | — | DONE |
| P9-36b | `screens` asks for a dialog and no longer builds `Modal` | Medium | P9-36a | DONE |
| P9-37 | No cycles in the visual settings and between the sound library and engine | Small | — | DONE |
| P9-38 | The board windows get plain views instead of `BoardScreen` | Medium | P9-36a | DONE |
| P9-39 | A check for cycles between crates and modules | Small | — | DONE |
| P9-40 | Alerts wait in a queue, and a failed save after a win is shown | Small | — | DONE |
| P9-41 | A solver or sound thread that dies does not leave the game waiting | Small | — | DONE |
| P9-42 | Clearing the history that fails says so | Small | P9-40 | DONE |
| P9-43 | A damaged database: the game starts with an empty one and says where the old one went | Small | P9-40 | DONE |
| P9-44 | The log keeps the last run: two files of 512 KiB | Small | — | DONE |
| P9-45 | The log names no user paths | Small | — | DONE |
| P9-46 | The log says what broke | Small | P9-41, P9-44 | DONE |
| P9-47 | The log says each thing once, at the right level, with the same field names | Small | P9-40, P9-46 | DONE |
| P9-48 | No module cycles are left, and the exception list goes (parts a to e) | Small + Large | P9-36a, P9-36b, P9-37, P9-38, P9-39 | DONE |
| P9-49 | One word per concept in the seven new languages | Small | P8-67 | DONE |
| P9-50 | The board keeps a margin for the focus frame and the aura | Medium | — | DONE |
| P9-51 | Layout linter: cut cards, cut text, text against a border, a hidden fallback | Medium | P9-50 | DONE |
| P9-52 | Docked Help and the side panels: width, padding, footer and paging | Small | — | DONE |
| P9-53 | The player sees when a size falls back | Small | — | DONE |
| P9-54 | English texts: one claim, one word, one spelling | Small | — | DONE |
| P9-55 | Player site and wiki match the game | Small | — | DONE |
| P9-56 | The win screen and the achievement notice | Small | — | DONE |
| P9-57 | Dev bridge: seed, clock, sound and log | Small | — | DONE |
| P9-58 | Command line: language, error text and short options | Small | — | DONE |
| P9-59 | Command line: `--game`, `--lang` and the exit codes | Medium | P9-58 | DONE |
| P9-60 | Dev bridge: drag, wheel and every button | Small | — | DONE |
| P9-61 | Dev bridge: click a pile, a card or a button by its name | Medium | P9-60 | DONE |
| P9-62 | Dev bridge: the pointer on the pictures | Small | P9-60 | DONE |
| P9-63 | Small polish from the acceptance test | Small | — | DONE |
| P9-71 | Centre pips of the Latin decks: coin, cup, sword and baton | Large | — | DONE |
| P9-72 | README: Canfield and La Belle Lucie | Large | P8-05, P9-26 | DONE |
| P9-73 | Player site: Canfield and La Belle Lucie | Large | P9-72 | DONE |
| P9-74 | Ukrainian texts of La Belle Lucie are question marks | Large | P9-73 | DONE |
| P9-76 | The Polish guide window cuts the last letter of its footer | Small | P9-26 | DONE |
| P9-77 | Side panels and the `Do:` row keep their texts whole | Small | P9-51 | DONE |
| P9-78 | The last log lines that lose the cause of an error | Small | P9-46, P9-47 | DONE |
| P9-79 | The game and its documents say what the test plan found | Small | P9-01 | DONE |
| P9-80 | Scenarios for the five families that have none | Small | P9-01, P9-79 | DONE |
| P9-64 | Czech, Swedish, Turkish, Indonesian and Romanian are offered now | Small | P9-18 to P9-22 | DONE |
| P9-65 | Music genre "Winter holidays", off by default | Medium | — | DONE |
| P9-66 | Eight carols for the holiday genre | Medium | P9-65 | DONE |
| P9-67 | Holiday themes: Snowy Holidays and Fireworks Eve | Small | O-189 | DONE |
| P9-68 | Card back: snowmen | Small | — | DONE |
| P9-82 | Two winter wins: Fireworks Eve and Eve of Yule | Medium | P9-56 | DONE |
| P9-83 | Holiday music in the main menu, drawn by genre | Small + Medium | P9-66 | DONE |
| P9-69 | Technical documents: glossaries, architecture folder, reviews, clean-up | Medium | — | DONE |
| P8-01 | Fixes and visual polish | Medium | U-03 | DONE |
| P9-75 | The last refresh of the pictures and documents | Medium | P8-01, P9-02, P9-04, P9-25, P9-74, P9-76, P9-77, P9-81, P9-82 | DONE |
| P9-84 | The site can be found: structured data, sitemap, previews | Small + User | P8-25 | DONE |
| P8-02 | Final review | Medium | P8-01, P9-75 | DONE |
| O-283 | Down on the last card takes the whole run again | Small | — | DONE |
| O-284 | The check of the Linux packages finds the Sound tab by itself | Small | — | DONE |
| F-03 | Checkpoint: release sign-off | Large (Huge only on escalation — R-14) | P8-02 | DONE |
| P8-03 | Stable 0.8 release that ends the phase | Small + User | F-03, P7-02, P8-25, P9-25, P9-82, P9-83, P9-84 | DONE |

### Phase 10 (0.9.x) — Seasons, comfort and clean-up

| ID | Task | Owner | Depends on | Status |
|---|---|---|---|---|
| P8-17 | Clean code: the application, the sound crates and `xtask` | Medium | P8-16, O-152 | DONE |
| O-193 | Solver: Klondike and Yukon once more, and a look at Golf and TriPeaks | Medium | O-137, P7-13, P8-14 | DONE |
| O-194 | Game engine: a library of parts, with the rules of each game passed in | Large + Medium | P8-05, P9-06, O-193 | DONE |
| O-195 | Monte Carlo: the game | Medium | O-228 | DONE |
| O-198 | One place for the dependency direction, and a layout by directory | Small | — | DONE |
| O-199 | `oxysol-tui` shows only what `oxysol` uses | Small | P8-16, P9-36b, P9-37, P9-38 | DONE |
| O-200 | `App` keeps its state in a few named parts | Medium | O-199, P8-16, P9-38 | DONE |
| O-201 | A failed replay in undo and redo is not "nothing to undo" | Small | P9-34 | DONE |
| O-202 | Solver: every model gives the moves of the engine, in every variant and option | Medium | O-193, P8-14 | DONE |
| O-203 | Analysis: split the application out of `oxysol-tui` | Large | O-199, O-200, P9-39 | DONE |
| O-204 | What the clean-code review of 0.8 left | Small | P8-17 | DONE |
| O-205 | Equalizer | Medium + Small | P9-81, O-229 | DONE |
| O-206 | Move inside a piece with Left and Right | Medium + Small | P9-81 | DONE |
| O-207 | Speed of a piece on a slider | Medium | O-206 | DONE |
| O-208 | Four pieces for the main menu | Medium | P9-83 | DONE |
| O-210 | The time comes from one place | Small | P9-48 | DONE |
| O-211 | Key and mouse types of our own | Medium + Small | P9-48 | TODO |
| O-212 | The real terminal behind a Cargo feature | Small | O-211 | TODO |
| O-213 | Suits that are told apart at a glance | Medium | P9-75 | DONE |
| O-214 | The focused card keeps its white face | Medium | — | DONE |
| O-215 | One face-down card has its number too | Small | — | DONE |
| O-216 | A message is shown once | Small | — | DONE |
| O-217 | One style of key lines, buttons and headings | Medium + Small | — | DONE |
| O-219 | Player window: what plays, what is allowed, what Enter does | Small | O-217 | DONE |
| O-220 | Help, guide, possible moves, quick options and pause: air and useful content | Small | O-217 | DONE |
| O-221 | The win window celebrates first | Medium | O-217 | TODO |
| O-222 | Statistics, titles and large windows | Small | O-217 | DONE |
| O-223 | Main menu, language list and game list | Small | O-217 | DONE |
| O-224 | Storage in files by kind of data | Small | — | DONE |
| O-226 | Settings in the other fifteen languages: faults and small corrections | Small | the settings part of P8-02 | DONE |
| O-228 | A save of a newer version is safe from an older game | Small | — | DONE |
| O-229 | Five sliders: maximum volume, music in the game, in the menu and on a win, effects | Medium | the settings part of P8-02 | DONE |
| O-230 | Seasons: one switch, first for Winter Holidays | Medium | O-210, the settings part of P8-02 | DONE |
| O-231 | A block mouse pointer as in MS-DOS | Small | — | DONE |
| O-280 | The mouse pointer says what is under it | Small | — | REJECTED |
| O-281 | Settings: the Rules tab reads more easily | Small | P8-02 | DONE |
| O-282 | A console font that fits the screen | Small | — | DONE |
| P10-01 | Moving on the board: from row to row at once | Medium | O-283 | DONE |
| P10-02 | Settings: PgUp and PgDn go from section to section | Small | the settings part of P8-02 | DONE |
| P10-03 | A card dropped in a wrong place: goes back or stays in hand | Small | P10-01 | DONE |
| P10-04 | The player site shows the icon of the game | Small | — | DONE |
| O-232 | A picture font for the seasons: oXySol Symbols | Medium | O-230, O-233 | DONE |
| O-233 | The list of seasons, then the list of their pictures | User | — | DONE |
| O-234 | The fonts install with the game, and go away again | Medium | — | DONE |
| O-235 | Season: Winter Holidays, the missing parts | Medium | O-230, O-232 | DONE |
| O-241 | Season: Valentine's Day | Medium | O-230, O-232, O-294 | IN PROGRESS |
| O-242 | Season: Carnival | Medium | O-230, O-232 | DONE |
| O-259 | Fewer keys for a move in Golf, TriPeaks, Pyramid, FreeCell and La Belle Lucie | Medium | — | DONE |
| O-260 | Carrying a card and the hint lead to the target | Medium | — | TODO |
| O-261 | Windows, questions and the way out behave alike | Small | O-217 | TODO |
| O-262 | Find a game, type a seed, share a deal | Small | — | DONE |
| O-263 | Player and possible moves within reach, and a fair clock | Small | O-210 | TODO |
| O-264 | One unfinished deal for each game | Medium | O-224 | DONE |
| O-265 | Review: code and architecture, from above | Large | the cards it looks at | TODO |
| O-266 | Review: CI and CD | Medium | O-234 | DONE |
| O-267 | Review: look, comfort and clarity of the interface | Large | the cards it looks at | TODO |
| O-268 | Review: the games | Large | O-193 to O-195, O-202, O-259, O-260, O-275 to O-278, BF-01 | TODO |
| O-269 | Review: translations | Small (one language each), Medium (terms) | O-226 | TODO |
| O-271 | New version of the site, in English | Medium | O-267, O-268 | TODO |
| O-270 | Review: site and README | Medium | O-271 | TODO |
| O-272 | Translation of the new site | Small (one language each) | O-269, O-270 | TODO |
| O-273 | The tasks of phase 11, the phase of repairs after the release | Large + User | O-265 to O-270 | TODO |
| O-274 | Stable 0.9 release that ends the phase | Small + User | O-265 to O-273 | TODO |
| O-275 | Monte Carlo Thirteens | Small | O-195 | DONE |
| O-276 | Nestor | Medium | O-195 | DONE |
| O-277 | The options of the Monte Carlo family | Small | O-195, O-275, O-276 | DONE |
| O-278 | Solver of the Monte Carlo family | Medium + Large | O-137, O-195, O-275 to O-277 | DONE |
| O-279 | Monte Carlo in the documents, the instructions, the site and the README | Small | O-275 to O-278 | DONE |
| O-285 | A log capture in a test no longer loses events to other tests | Small | — | DONE |
| O-286 | The texts and the site name both fonts | Small | O-234 | DONE |
| O-287 | Words that differ between the screens of one language | Small | O-226 | DONE |
| O-288 | The build says nothing about a card back that is only drawn | Small | O-232 | DONE |
| O-289 | A build from source accepts a newer Rust and prints no warnings of Cargo | Small | — | DONE |
| O-290 | The language selector of the main menu names the way back | Small | — | DONE |
| O-292 | An icon that starts the game, on Windows and macOS | Medium | O-234 | DONE |
| O-293 | A new window taken over by Windows Terminal | Medium | — | DONE |
| O-294 | The MCP server: date, sound and colors of a new game, and shorter answers | Small | — | DONE |
| O-295 | Where the melody of every piece comes from | Medium | — | DONE |
| O-296 | The dev bridge: any win screen by its id | Medium | — | DONE |
| O-297 | The MCP server: any win screen, and the list of names | Small | O-296 | DONE |
| O-298 | The film strip of a win: several frames in one picture | Medium | O-296, O-297 | DONE |
| O-299 | Which piece a win plays, and where it is | Medium | O-297, P11-04 | TODO |
| O-300 | Three digits in the ids of the music | Small | O-295 | TODO |
| O-301 | The theme of a borrowed melody is in the repository | Small | O-295 | TODO |
| O-302 | The win choice follows the seasons | Medium | O-230, O-242 | TODO |
| P11-04 | The MCP server: the music sheets and their explanation | Small | O-294 | TODO |
| BF-01 | Spider: the solver calls a table that can be won "unwinnable" | Large | O-202 | DONE |

### Phase 11 (0.10.x) — Repairs and most of the seasons

| ID | Task | Owner | Depends on | Status |
|---|---|---|---|---|
| P11-01 | The player sets the days of a season | Large | O-230 | TODO |
| P11-02 | The MCP server: SVG and scale of a screenshot | Small | O-294 | TODO |
| P11-03 | The dev bridge and the MCP server: what the game plays | Medium | O-294 | TODO |
| P11-05 | The MCP server: what was missing in use | Medium | O-294 | TODO |
| P11-06 | The credits window | Medium | O-295 | TODO |
| P11-07 | The instruments of a piece | Medium | O-241 | TODO |
| P11-08 | What the sheets cannot write yet | Medium | O-241 | TODO |
| O-291 | The description of every game fits the menu | Small | O-276 | TODO |
| O-251 | Season: Mărțișor | Medium | O-230, O-232, P11-01 | TODO |
| O-244 | Season: Easter | Medium | O-230, O-232, P11-01 | TODO |
| O-256 | Season: Kites | Medium | O-230, O-232, P11-01 | TODO |
| O-246 | Season: Tulips | Medium | O-230, O-232, P11-01 | TODO |
| O-252 | Season: Night of the Witches | Medium | O-230, O-232, P11-01 | TODO |
| O-243 | Season: Hanami | Medium | O-230, O-232, P11-01 | TODO |
| O-254 | Season: Festa Junina | Medium | O-230, O-232, P11-01 | TODO |
| O-239 | Season: Midsummer: Midsommar and Noc Kupały | Medium | O-230, O-232, P11-01 | TODO |
| O-238 | Season: Independence Day | Medium | O-230, O-232, P11-01 | TODO |
| O-258 | Season: Tanabata | Medium | O-230, O-232, P11-01 | TODO |
| O-245 | Season: Toreador | Medium | O-230, O-232, P11-01 | TODO |
| O-247 | Season: Ratatouille | Medium | O-230, O-232, P11-01 | TODO |
| O-255 | Season: Ferragosto | Medium | O-230, O-232, P11-01 | TODO |
| O-248 | Season: Sunflowers | Medium | O-230, O-232, P11-01 | TODO |
| O-253 | Season: Mid-Autumn | Medium | O-230, O-232, P11-01 | TODO |
| O-257 | Season: Batik Day | Medium | O-230, O-232, P11-01 | TODO |
| O-250 | Season: Oktoberfest | Medium | O-230, O-232, P11-01 | TODO |
| O-249 | Season: Cinnamon Bun Day | Medium | O-230, O-232, P11-01 | TODO |
| O-225 | Season: Spooky Season | Medium | O-230, O-232, P11-01, P9-83 | TODO |
| O-236 | Season: Día de Muertos | Medium | O-230, O-232, P11-01 | TODO |
| O-237 | Season: Croissant Day | Medium | O-230, O-232, P11-01 | TODO |
| O-240 | Season: Lunar New Year | Medium | O-230, O-232, P11-01 | TODO |

Micro cards (`micro.md`, not in this index): the list is closed, no new ones are added. Two are open, both
DRAFT until P7-01 of phase 8 is merged: M-28 and M-29. M-30 to M-33 are replaced by P9-32, P7-02 and P8-25 (T-93).

## Start prompts

Phase task (medium or small model):

```text
You work on oXySol. Read AGENTS.md, docs/tech/architecture/** and card <ID> in
docs/task_list/phase-<N>.md. Do only that task on branch <type>/<ID>-<slug>, run
`cargo xtask check --quick`, open a PR to main, and give the final report from AGENTS.md.
```

Micro task (small or very small model):

```text
You work on oXySol. Read AGENTS.md and card <ID> in docs/task_list/micro.md — nothing else.
Do only that card on branch <type>/<ID>-<slug>. Touch only the files it lists.
Run `cargo xtask check --quick`, open a PR to main, and give the final report from AGENTS.md.
```
