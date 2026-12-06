# Solver Review: Stored Positions, Memory and Processor Load (P8-23)

Follow-up architecture review (one engine for every game, two lanes within 32 MiB, T-70): [solver-review-2026-12.md](solver-review-2026-12.md).

Status: analysis only (no `cargo` run, no code changed). Every number is marked measured (with source), calculated (exact from code and rules on 64-bit `usize = 8` unless noted), or estimated.

## Recommendation

1. Add only the packed word sizes with real users (64, 128, and 192 bits; not 256) via a two-method `Word` trait (`get`, `set`) over `u64`, `[u64; 2]`, and `[u64; 3]`, replacing `u128` shifts in `packed.rs` while keeping Klondike's payload and check bits bit-for-bit identical.
2. Separate the two uses: exact `u64` keys in `Seen` for Golf (30 b), TriPeaks (37 b), and Pyramid (59 b) halve visited-set memory (102 to 54 MiB at 2M; 25.5 to 13.5 MiB at 500k, calculated) and drop `PositionHash`; packed `Store` cuts best-first memory for FreeCell (192 b: 30.8 measured to 7.5 MiB calculated), Yukon (128 b: 59.1 to 6.8 MiB), Australian Patience (128 b: 175.7 to 20.8 MiB), and Pyramid Relaxed (64 b: 87.2 to 29.0 MiB at 500k, or 9.8 MiB at 200k).
3. Spider does not fit in 256 bits for 1, 2, or 4 suits (523, 627, and 731 fixed bits, calculated). Lower Spider 2/4's Phase-4 peak (244 to 486 MiB calculated) to 20 to 24 MiB by giving `weighted_best_first.rs` `Chunks`, `u32` indices, and a flat 96 to 128 B face-up `Store`.
4. Fix the top processor and quality wins first: deduplicate Klondike draw-3 `talon_plays` (`klondike/steps.rs:116-130`, 4 lines), test a short depth-first probe before Klondike best-first, remove per-node `Vec` allocations in six `steps.rs` files, lower Golf's 2M budget after P6-16 and TriPeaks's 2M budget after measuring 0–999, and use `u8` lengths in `Position`.
5. Run P6-15 after the `Word` trait so Yukon, Australian Patience, and Pyramid Relaxed never ship unpacked best-first (175.7 MiB/worker for Australian at 300k), and relax O-138's `size_of::<Position>()` check to `<= old`.

## A. Layouts

Every layout packs a position relative to the search `root` using fixed bit fields, shifts, masks, and XOR check bits. All bit widths below are calculated from the game rules in `crates/core/src/games/` and `solver/`.

| Game / variant | Fields (bits) | Sum | Word (check) | Orchestrator est. | Fits? / Fallback cases |
|---|---|---:|---|---|---|
| Golf (`golf/position.rs`) | 7 heights `0..=5` (7×3=21) + stock `0..=24` (5) + waste rank `0..=13` (4) | 30 | 64 (34) | 30 (exact) | Every valid position, incl. P7-13 `golf_wrap` and `golf_king_stops`. |
| TriPeaks (`tripeaks/position.rs`) | 28-bit peak mask (28) + stock `0..=24` (5) + waste rank `0..=13` (4) | 37 | 64 (27) | 37 (exact) | Every valid position, incl. P7-12 no-wrap. |
| Pyramid (`pyramid/position.rs`) | 28-bit mask (28) + talon presence (24) + `waste_len` `0..=24` (5) + `recycles_left` `0..=2` (2; 0 Classic) | 59 (57 Classic) | 64 (5)* | ~60 (close) | `recycles_left > 3` or >24 talon cards fall back to `Whole`. *5 check bits catch all 1-bit and ≤5-bit burst flips (1/32 random pass); 128 gives 64 check bits + 5 zero bits if ≥8 is required. |
| Klondike (`klondike/layout.rs`) | 4 found (16) + talon mask (24) + cursor (5) + 7 cols `0..=6/empty/4K` (28) + 44 parents 2..Q (44) | 117 | 128 (11) | 128 (exists) | Default and mid-game deals fit. P7-13 `klondike_passes` adds +2 b (119, 9 check; fits 128). P7-13 `klondike_any_empty` needs 6 b/col (131–133; 192 or `Whole`). Synthetic non-runs or missing cards fall back to `Whole`. |
| FreeCell (`freecell/position.rs`) | 4 found (16) + 4 cells `0..=52` (24) + 8 cols `empty/48 non-Aces/prefix 1..=15` (48) + 44 parents 2..Q (44) | 132 | 192 (60) | ~160 (over) | Every reachable deal and mid-game root (non-alternating prefix ≤7, fits ≤15). P7-10/11 same-suit variants need 0 parent bits: Baker's 88, Eight Off 96, Seahaven 80 (all fit 128). Synthetic breaks >15 or unsettled Aces fall back to `Whole`. |
| Yukon: Russian (`yukon/position.rs`) | 4 found (16) + 7 cols (28) + 24 `orig_below` flags (24) | 68 | 128 (60) | ≥128 (over) | Every reachable deal and mid-game root (≤24 non-fitting dealt pairs). Synthetic >24 falls back to `Whole`. |
| Yukon: Australian (`yukon/position.rs`) | 4 found (16) + talon mask (24) + `stock_len` (5) + 7 cols `root/empty/4K` (21; or 28) + 21 `orig_below` flags (21) | 87 (94) | 128 (41/34) | ≥128 (over) | Every reachable deal and mid-game root (≤21 non-fitting dealt pairs, 0 hidden). |
| Yukon: Classic & Alaska | 4 found (16) + 7 cols (28) + 24 `orig_below` slots × 2 b (48) + 28 other slots × 1 b (28) | 120 | 128 (8) | ≥128 (close) | Fits 128. Every reachable deal and mid-game root (≤24 non-fitting pairs). Synthetic >24 falls back to `Whole`. |
| Yukon: Moosehide | 4 found (16) + 7 cols (28) + 48 non-Kings × 2 b (96) | 140 | 192 (52) | ≥128 (right) | 3 legal parents + `orig_below` = 4 choices (2 b) per non-King. Stays DFS (4% Unknown, T-41). |
| Spider 1 / 2 / 4 suits (`spider/position.rs`) | 10 hidden (30) + deals (3) + removed (4) + 10 lengths (70) + up to 104 face-up cards × 4/5/6 b (416/520/624) | 523 / 627 / 731 | None (>256) | >128 (right) | 256 bits is not enough for 1, 2, or 4 suits (see below). |

Why each layout is sufficient:

- Golf and TriPeaks: cards only leave fixed root positions and the stock only shrinks without recycling (`games/golf/rules.rs:20-24`, `games/tripeaks/mod.rs:63-80`); only the waste top rank affects future plays.
- Pyramid: removing from `Stock` or `Waste` top never reorders remaining talon cards, and recycling reverses waste back into original draw order (`games/pyramid/rules.rs:30-40,120-128`), so the talon is always an order-preserving subsequence of the root talon split at `waste_len`.
- FreeCell: every column keeps an untouched prefix `root[c][0..p]` (never exceeding initial height 7 in a real game; 6 bits encode empty, 48 non-Aces, and `p in 1..=15`) or an arbitrary non-Ace base card on an emptied column (`games/freecell/rules.rs:152`). Every card above that prefix or base was placed by `fits_alternating` (2 parents give 1 bit for 2..Q; Kings never stack; settled Aces go home via `is_safe` at `freecell/mod.rs:41-48`).
- Yukon family: only Kings enter empty columns (`games/yukon/rules.rs:125`). Every other face-up card not at a column base sits on either (a) the unique card dealt directly beneath it in `root` (`orig_below`, only for cards starting strictly above the first face-up card: ≤24 in Classic/Russian/Alaska/Moosehide, ≤21 in Australian; non-increasing in mid-game roots) or (b) a legal `BuildRule` parent (`games/yukon/setup.rs:29-38`): 1 parent in Russian/Australian (0 bits for non-`orig_below` cards, 1 bit for `orig_below`), 2 in Classic/Alaska (1 bit / 2 bits), 3 in Moosehide (2 bits for all 48 non-Kings). Because a valid tableau is a forest rooted at column bases, unpacking greedily from each column base reconstructs every column uniquely.
- Why 256 bits fails Spider (all suit counts) and what lowers its memory instead: three rules break fixed-field packing at once: (1) 104 cards with 8/4/2 identical copies per face, (2) any-suit stacking gives 8 rank-`r+1` parents (96 × 3 = 288 bits even without breaks), and (3) 5 stock deals drop 50 arbitrary cards onto column tops ignoring rank, plus 10 arbitrary empty-column bases. Fixed-width storage of up to 104 face-up cards takes 523 / 627 / 731 bits (1/2/4 suits, calculated); even run-length coding exceeds 256 bits on typical mid-game boards and hits 520–728 bits worst-case. What lowers Spider's memory is changing how `weighted_best_first.rs` stores nodes: `spider::Position` is 1,264 B (calculated) because `cols: [[Face; 104]; 10]` allocates 1,040 B for at most 104 live cards and copies immutable `stock: [Face; 50]` plus 160 B of `usize` lengths into every node. A `Store` that keeps root face-down cards and `stock` once and packs only the ≤104 face-up cards into a flat `[u8; 96]` (6 b/card = 78 B + 18 B metadata) or `[u8; 128]` (1 B/card), combined with `Chunks` and `u32` indices, cuts Spider Phase-4 `Node` size from 1,280 B to 108–140 B (9–12×) and peak memory from 244–486 MiB to 20–24 MiB (calculated).

## B. Two Different Uses: Stored Positions vs. Exact Visited Keys

Rust struct sizes are calculated for 64-bit (`usize = 8`, `u128` align 16); 32-bit `Position` sizes are 8–88 B smaller. `Seen` uses `std::collections::HashSet` (`hashbrown` SwissTable): power-of-two bucket count `B` with max load 7/8 (rehashes at `7B/8` with old and new tables live simultaneously, giving a 3× old-size transient peak) and 1 control byte per bucket (17 B/bucket for `u128`, 9 B/bucket for `u64`), reserving `min(budget, 262_144)` up front (`hash.rs:99-105`). `Chunks` uses 4,096-slot blocks (`best_first.rs:42`). The calculation matches three of the T-29 measured peak heaps within 0.05 MiB (measured vs calculated: Klondike `Whole` Vec 69.1 vs 69.13; Klondike packed 6.8 vs 6.75; FreeCell `Whole` Vec 57.1 vs 57.13) and the fourth within 0.5 MiB (FreeCell `Chunks` 30.8 vs 31.25). The tables use the measured value where there is one.

| Solver (budget) | Search | `Position` / `Node` now | Packed `Store` (`Node` after) | `Seen` key now → after | Peak MiB now → after (calc.; *meas.) | Which use pays? |
|---|---|---:|---|---|---:|---|
| Klondike (100k) | BestFirst | 336 B / 32 B (done) | `[u64; 2]` (32 B) | `u128` → `u128` (2.13 MiB) | 6.8* → 6.8 | Store (done: 69.1* → 6.8* MiB) |
| FreeCell (100k) | BestFirst | 272 B / 288 B | `[u64; 3]` (40 B) | `u128` → `u128` (2.13 MiB) | 30.8* → 7.5 | Store (4.1× cut) |
| Spider 1 (60k) | DFS | 1,264 B / 1,288 B frame | None (DFS stack ~1 MiB) | `u128` → `u128` (2.13 MiB) | ~3.5 → ~3.0 | Neither (shrink `Position` for speed) |
| Spider 2/4 (150k) | Multi (WBF+Beam) | 1,264 B / 1,280 B (Vec) | Flat `[u8; 96]` + Chunks (108 B) | `u128` → `u128` (4.25 MiB) | 244–486 → 19.7 | Flat Store + Chunks in WBF (12–24×); Beam holds ≤840 frontier items (~5–7 MiB) |
| Pyramid Classic (500k) | DFS | 104 B / 128 B frame | None (stays DFS) | `u128` → `u64` (57 b exact) | 25.5 → 13.5 | Exact `u64` key (1.9× + no `PositionHash`) |
| Pyramid Relaxed (500k) | DFS → BF (P6-15) | 104 B / 120 B BF | `u64` (24 B) | `u128` → `u64` (59 b exact) | 25.5 (87.2 BF whole) → 29.0 (9.8 @200k) | Both (avoids 87.2 MiB BF blowup) |
| Yukon Classic (100k) | DFS → BF (P6-15) | 552 B / 568 B BF | `[u64; 2]` (32 B) | `u128` → `u128` (2.13 MiB) | 2.6 (59.1 BF whole) → 6.8 | Store (8.7× vs whole BF) |
| Australian (300k) | DFS → BF (P6-15) | 552 B / 568 B BF | `[u64; 2]` (32 B) | `u128` → `u128` (8.50 MiB) | 9.0 (175.7 BF whole) → 20.8 (10.4 @150k) | Store (8.4× vs whole BF; needed for P6-13) |
| Russian/Alaska/Moose. (100k) | DFS | 552 B / 576 B frame | None (stay DFS) | `u128` → `u128` (2.13 MiB) | 2.6 → 2.6 | Neither (stay DFS) |
| Golf (2M → ~500k†) | DFS | 128 B / 152 B frame | None (DFS) | `u128` → `u64` (30 b exact) | 102.0 (real) → 54.0 (13.5 @500k) | Exact `u64` key + P6-16 dead test + lower budget |
| TriPeaks (2M → ~500k) | DFS | 72 B / 96 B frame | None (DFS) | `u128` → `u64` (37 b exact) | 102.0 (worst-case) → 54.0 (13.5 @500k) | Exact `u64` key + lower budget |

Golf and TriPeaks 102 MiB distinction: in Golf, the 102 MiB rehash peak really occurs in practice because 5 of seeds 0–999 exhaust the 2,000,000-node budget (measured, T-45). Furthermore, at 500,000 positions 32% of Golf's seeds 0–49 stay unknown today (measured, T-45), so lowering Golf's budget (†) depends entirely on the rank-group dead test of P6-16. In TriPeaks, 102 MiB is only the theoretical worst case (0% Unknown on seeds 0–49, measured, T-52; seeds 50+ not measured).

Hasher note: `KeyHasher` (`hash.rs:75-93`) currently implements only `write_u128` (`low ^ high`), assuming pre-mixed bits. For exact `u64` keys (whose top 7 bits are zero), `KeyHasher::write_u64` must run `self.0 = mix(value)` so `hashbrown`'s 7-bit H2 fingerprints distribute evenly.

Where an exact key must still treat equal columns alike: Klondike, FreeCell, the Yukon family, and Spider all ignore column order (`feed_unordered` in `position.rs`), FreeCell ignores cell order (`freecell/position.rs:141-143`), and Klondike draw 1 ignores the talon cursor (`klondike/position.rs:271-272`). A packed `Store` word must keep concrete column and cell indices and the draw-1 cursor so `Step` replays match the engine; using it directly as `Seen`'s key would break symmetry pruning and multiply explored nodes. Conversely, a canonicalized exact key would still be 16–24 bytes (`>= u128`), saving zero memory over `PositionHash` (collision probability `< 2^-91` at 300k nodes, calculated). Exact keys belong only to fixed-slot games (Golf, TriPeaks, Pyramid), where `Model::Key = u64` halves `Seen`.

## C. The Trait (`crates/core/src/solver/packed.rs`)

Design 1 — Small `Word` trait with concrete implementations for used sizes only (chosen):

```rust
pub(super) trait Word: Copy + Eq {
    const BITS: u32;
    const ZERO: Self;
    fn get(&self, offset: u32, width: u32) -> u64;      // 1..=64 bits at offset
    fn set(&mut self, offset: u32, width: u32, val: u64);
}
pub(super) struct Packed<W: Word>(W);
pub(super) struct Writer<W: Word> { word: W, used: u32, overflow: bool }
pub(super) struct Reader<W: Word> { word: W, at: u32 }
// Packed<W>::open(self, payload_bits) -> Option<Reader<W>>
// Writer<W>::put(&mut self, width, val) / seal(self, payload_bits) -> Option<Packed<W>>
// Reader<W>::take(&mut self, width) -> u64
```

- Implementations: `impl Word for u64` (1 shift + 1 mask; added when Pyramid Relaxed uses it), `impl Word for [u64; 2]` (128 b, for Klondike and Yukon/Australian), and `impl Word for [u64; 3]` (192 b, added with FreeCell). Multi-limb `[u64; N]` delegates to one private non-generic `get_limbs(&[u64], ...)` / `set_limbs(&mut [u64], ...)` touching at most two adjacent `u64` limbs. No `[u64; 4]` (256 b) is added because no game uses it.
- Check bits: `check` XOR-folds slices of width `w = (W::BITS - payload_bits).min(64)` via `word.get(at, take)` starting from `CHECK_SEED = 1` (plus verifying any spare bits above `payload_bits + 64` are 0). Verified bit-for-bit identical to `packed.rs:28-36` on Klondike (117 + 11 bits).
- How `best_first::Store<M>` uses it: `Store<M>` (`best_first.rs:13-19`) is already generic over `type Kept`, so `best_first.rs` needs zero changes. Klondike sets `type Kept = Packed<[u64; 2]>`, FreeCell `Packed<[u64; 3]>`, Pyramid `Packed<u64>`, Spider `PackedSpider`.

Design 2 — Const-generic `Packed<const N: usize>([u64; N])` without a trait: one fewer abstraction, but allows unused sizes (`N = 0, 4, 100`) at compile time (against "no size without a user"), runs limb indexing on 64-bit `N = 1`, and does not match the trait-over-implementations structure.

Comparison on key criteria:

- Code size: both monomorphize `Packed`/`Writer`/`Reader` once per used size (at most 3 small types, ~1–2 KiB estimated); Design 1's shared slice helpers keep multi-limb code compiled once.
- Klondike compatibility: Design 1 keeps identical payload layout, identical 11-bit XOR check, identical `Node` size (32 B; `[u64; 2]` also lowers alignment from 16 to 8), and identical verdicts, node counts, and moves.
- 32-bit processors (x86-32, ARMv7): today's `u128` shifts in `packed.rs:33,66,87` lower to multi-register sequences or `__ashlti3`/`__lshrti3` libcalls on every field and check slice. Limb-indexed `get`/`set` over `[u64; N]` avoids full-word 128/192-bit shifts completely, touching only 1–2 `u64` limbs (`shld`/`shrd` on x86-32).

## D. Algorithms and Processor Load

Measured numbers below come from `decisions.md` (seeds 0–49, release build on the measurement machine, a desktop of about 2014): T-29 (Klondike after P6-14, FreeCell, Spider, Pyramid), T-41 (Yukon family), T-45 (Golf), and T-52 (TriPeaks).

| Variant | Search & Budget | Unk% (meas.) | Avg / Max ms (meas.) | Main CPU and memory bottlenecks (verified in code) |
|---|---|---:|---:|---|
| Klondike 1 | BF 100k | 12% | 40 / 357 | 2 `Vec` allocs/node (`klondike/steps.rs:136-139`); 336 B `Position` clone; 8 DFS-solved deals (0–199, T-29) lost to BF. |
| Klondike 3 | BF 100k | 18% | 87 / 493 | Wasted work (`klondike/steps.rs:116-130`): when `waste_len % 3 != 0`, `talon.same` never matches, looping all `MAX_DRAWS = 64` and emitting up to ~70 duplicate talon steps/node (results are right, but each duplicate is cloned, simulated, hashed, and rejected); 15 DFS deals (0–199, T-29) lost. |
| FreeCell | BF 100k | 2% | 11 / 210 | 288 B `Node` (30.8 MiB peak, measured T-29); 272 B clone; `work_left()` column scans (`freecell/heuristic.rs:25-60`). |
| Spider 1 | DFS 60k | 6% | 39 / 500 | 1,264 B `Position` clone per child (`spider/position.rs:15-22`) + 2 `Vec` allocs/node (`spider/steps.rs:51-53`). |
| Spider 2 / 4 | 4-phase 150k | 0% / 20% | 60/318, 229/882 | Phase 4 `weighted_best_first.rs:39,53` clones 1,264 B parent+children and stores `Vec<Node>` (244–486 MiB calculated); Phases 2–3 unstratified (`multi.rs:18,23`). |
| Pyramid R / C | DFS 500k | 22% / 2% | 117/427, 102/475 | `key()` hashes stock+waste bytes every node (`pyramid/position.rs:169-176`); `Vec::new()`/node (`pyramid/steps.rs:117`); DFS traps Relaxed in deep recycle branches. |
| Yukon Classic | DFS 100k | 32% | 154 / 554 | DFS; 552 B clone; `fits()` builds `Card` structs (`yukon/position.rs:149-153`); `is_safe` nested loops (`:169-183`); 2 `Vec` allocs/node (`yukon/steps.rs:120-123`); `Step::Down` not filtered by `is_safe` (`:149`). |
| Russian / Alaska / Moose. | DFS 100k | 0 / 10 / 4% | 4/137, 94/769, 28/559 | Same Yukon `fits()`/`is_safe`/2-`Vec`/552 B clone costs; Russian reserves 2.13 MiB `Seen` up front for ~4 ms searches. |
| Australian | DFS 300k | 34% | 496 / 1059 | Slowest solver; DFS spends 300k budget; same Yukon overhead + 8.5 MiB `Seen`. |
| Golf | DFS 2M | 0% | 94–136 / 459–714 | No rank-group dead check (P6-16); `u128` `Seen` (102 MiB real peak on 5/1000 deals, T-45); `Vec::new()`/node (`golf/steps.rs:60`); `Step::Play(usize)` is 16 B (`:14`); clones immutable 59 B deal (`golf/position.rs:14-18`). |
| TriPeaks | DFS 2M | 0% | 11 / 169 | 2M budget buys little (max 169 ms ≈ 200–250k nodes estimated) yet reserves 8.5 MiB up front (`hash.rs:99`) and risks a 102 MiB theoretical worst-case spike; `Vec::new()`/node (`tripeaks/steps.rs:60`). |

Improvements ranked by gain against work:

1. Deduplicate Klondike draw-3 talon steps (`klondike/steps.rs:116-130`) — tiny work (~6 lines), high CPU gain: replace `talon.same` with a `u32` bitmask over `talon.waste_len` (`0..=24`); stops at the first repeated waste position (≤17 draws instead of 64), eliminating the wasted child clones and hashes (estimated 25–45% draw-3 speedup, exact same verdicts and node counts).
2. Short depth-first probe before Klondike best-first — small work (~25 lines), high quality and speed gain: run DFS for e.g. 5,000–10,000 nodes (estimated `<5 ms` and `<0.5 MiB`, of which `seen` at 10k nodes is 272 KiB calculated) before best-first. This may recover part of the 8 (draw 1) + 15 (draw 3) deals solved by DFS within 100,000 positions (estimated; none has been measured at 5,000–10,000; note curated draw-3 seed 22 took 126 DFS nodes in `docs/tech/curated-seeds.md:47` vs 3.3M under best-first in `crates/core/tests/curated_seeds.rs:9-10`) and skips packing/heap on easy wins. Only a measurement on seeds 0–199 can pick the probe cap (2k/5k/10k) and confirm whether draw-3 Unknown drops below 18%.
3. Spider `weighted_best_first.rs`: `Chunks`, `u32` indices, and flat 96–128 B `Store` — medium work, largest memory gain: cuts Spider 4-suit Phase-4 peak from 244–486 MiB to 20–24 MiB (calculated).
4. Exact `u64` keys for Golf, TriPeaks, and Pyramid (`Model::Key` + mixed `KeyHasher::write_u64`), P6-16 dead test, and lower 2M budgets — small–medium work, large memory and CPU gain: halves `Seen`, removes `PositionHash`, and lowers Golf/TriPeaks peak from 102 MiB to 13.5 MiB (at 500k) or 4.6 MiB (at 300k, calculated).
5. `packed.rs` `Word` trait + 192-bit FreeCell + 128-bit Yukon/Australian + 64-bit Pyramid Relaxed — medium work, large memory gain: cuts FreeCell 30.8 (measured) to 7.5 MiB (calculated) and enables P6-15 best-first on Yukon (6.8 MiB), Australian (20.8 MiB at 300k; 10.4 MiB at 150k), and Pyramid Relaxed (29.0 MiB at 500k; 9.8 MiB at 200k).
6. Eliminate per-node `Vec` allocations in six `steps.rs` files, use `u8` lengths in `Position`, add fast integer Yukon `fits()`/`is_safe` and safe `Step::Down` filter, and shrink `golf::Step::Play(u8)` — small work, broad 10–30% CPU gain (estimated).
7. Budgets that buy little and `SEEN_RESERVE_CAP`: TriPeaks (2M; measure 300k–500k on 0–999), Golf (2M; re-tune only after P6-16 since 500k leaves 32% Unknown today, T-45), Australian (300k; re-tune to 100k–150k after best-first), Pyramid Relaxed (500k; re-tune to 150k–200k after best-first), Pyramid Classic (check 250k on 0–199). Lowering `SEEN_RESERVE_CAP` (`hash.rs:99`, 262,144 to 16,384–32,768) avoids allocating 8.5 MiB up front on 50-node wins (measure net speed impact).

## E. The Yardstick

Reference hardware (every published number checked on the linked page):

- Ideal — late-1990s PC (1998–1999): Intel Pentium II 450 MHz (Deschutes, [Wikipedia](https://en.wikipedia.org/wiki/Pentium_II)) / Pentium III 500 MHz (Katmai, [Wikipedia](https://en.wikipedia.org/wiki/Pentium_III)), 32-bit x86, 1 core, 16 KiB L1I + 16 KiB L1D, 512 KiB L2, `SPECint_base2000` = 231 ([SPEC CPU2000 Pentium III 500 MHz](https://www.spec.org/cpu2000/results/res2002q1/cpu2000-20020225-01268.html)); 64 MiB RAM (typical 1998–1999 desktop, estimated; Windows 98 minimum 16 MiB, recommended 24 MiB, [Wikipedia](https://en.wikipedia.org/wiki/Windows_98)).
- Worst acceptable — early-2000s PC (2002): Intel Pentium 4 2.4 GHz (Northwood, [Wikipedia](https://en.wikipedia.org/wiki/Pentium_4)), 32-bit x86, 1 core, 12K micro-op L1I + 8 KiB L1D, 512 KiB L2, `SPECint_base2000` = 852 ([SPEC CPU2000 Pentium 4 2.4 GHz](https://www.spec.org/cpu2000/results/res2002q2/cpu2000-20020506-01359.html)); 256 MiB RAM (matches the SPEC system above; Windows XP minimum 64 MiB, recommended 128 MiB, [Wikipedia](https://en.wikipedia.org/wiki/Windows_XP)).
- Measurement machine (a desktop of about 2014): all T-29, T-41, T-45, and T-52 timings were measured there. From the two SPEC sheets above, Pentium III 500 is 852 / 231 = 3.7× slower than Pentium 4 2.4 GHz (calculated from measured SPEC scores). Relative to a desktop of about 2014, single-thread integer scaling is estimated at ~8× slower for the early-2000s PC (range 7–12×) and ~35× slower for the late-1990s PC (range 30–45×), worse on 32-bit `u128` shifts and working sets above 512 KiB L2.

Derived limits per solver run:

- Peak memory: ≤8 MiB ideal (late-1990s: ≤12.5% of 64 MiB RAM), ≤32 MiB worst acceptable (early-2000s: ≤12.5% of 256 MiB RAM, safe with 2–4 threads in P6-13).
- Work / time (single deal): ≤1.0 s avg, ≤5.0 s max on the target CPU. Converted back to the measurement machine (estimated): worst acceptable (early-2000s, ~8×) is ≤125 ms avg / ≤625 ms max; ideal (late-1990s, ~35×) is ≤30 ms avg / ≤140 ms max.

| Solver | Mem now (calc./*meas.) | P4 avg/max (est.) | Meets early-2000s today? | Mem after (calc.) | Meets early-2000s after? | Meets late-1990s after? |
|---|---:|---:|---|---:|---|---|
| Klondike 1 / 3 | 6.8* / 6.8* MiB | 0.32/2.9s, 0.70/3.9s | Yes (both) | 6.8 / 6.8 | Yes | Mem yes; CPU close (~1–2 s avg est.) |
| FreeCell | 30.8* MiB | 0.09 / 1.7s | Borderline (mem ~31 MiB) | 7.5 | Yes | Yes avg (0.4 s est.), max ~7 s est. |
| Spider 1 | ~3.5 MiB | 0.31 / 4.0s | Yes | ~3.0 | Yes | Mem yes; CPU close (~1.2 s avg est.) |
| Spider 2 / 4 | 31 / 244–486 MiB | 0.48/2.5s, 1.83/7.1s | Spider 2 yes; Spider 4 no (mem+CPU) | 7 / 20–24 | Mem yes; CPU borderline (measure P6-17) | No (4-suit budget too heavy) |
| Pyramid R / C | 25.5 / 25.5 MiB | 0.94/3.4s, 0.82/3.8s | Yes (tight on mem and avg) | 9.8–29 / 13.5 | Yes | Mem close (at 200k); CPU ~2–3 s est. |
| Yukon Classic | 2.6 MiB | 1.23 / 4.4s | No (avg CPU; 59 MiB if whole BF) | 6.8 | Yes (BF + 128 b Store) | Mem yes; CPU measure after BF |
| Russian / Moose. | 2.6 / 2.6 MiB | 0.03/1.1s, 0.22/4.5s | Yes | 2.6 / 2.6 | Yes | Russian yes; Moose. avg yes |
| Alaska | 2.6 MiB | 0.75 / 6.2s | No (max CPU) | 2.6 (6.8 BF) | Yes (fast `fits` / BF) | Mem yes |
| Australian | 9.0 MiB | 3.97 / 8.5s | No (CPU; 176 MiB if whole BF) | 10.4–20.8 | Yes (BF + 128 b Store @150k) | No (measure after BF) |
| Golf | 102.0 MiB (real, T-45) | 0.75–1.1 / 3.7–5.7s | No (real 102 MiB on 5/1000, max CPU) | 4.6–13.5 | Yes (needs P6-16 dead test + `u64`) | Likely yes after P6-16 (measure) |
| TriPeaks | 102.0 MiB (worst-case) | 0.09 / 1.4s | Borderline (theoretical 102 MiB cap) | 4.6–13.5 | Yes (`u64` + 300–500k cap) | Yes avg (0.4 s est.) |

## Ordered PR Plan and Open-Card Adjustments

| # | PR | Files | Expected gain | Risk | How to measure |
|---|---|---|---|---|---|
| 1 | Klondike draw-3 dedup + no step allocs | `solver/klondike/steps.rs` | Draw-3 ~25–45% faster (est.); zero verdict/node change. | Very low (exact `u32` `waste_len` mask). | `solver_perf` 0–199 + `exhaustive.rs` + `api.rs` exact node counts. |
| 2 | Klondike short DFS probe before BF | `solver/klondike/mod.rs`, `solver/tests/api.rs` | May recover part of 8+15 lost deals; target draw-3 Unk <18% (est.); fast path on easy deals. | Low (5–10% budget trade-off on borderline BF wins). | Sweep probe 2k/5k/10k on seeds 0–199; check 0 verdict flips, Unk%, avg/max ms. |
| 3 | Exact `u64` keys + zero-alloc steps (Golf, TriPeaks, Pyramid) | `solver/{hash,search/*,golf/*,tripeaks/*,pyramid/*}.rs` | `Seen` peak halved (102→54, 25.5→13.5 MiB, calc.); faster hashing; Golf `Step` 16→2 B. | Low (verify `KeyHasher::write_u64` mixes well). | `solver_perf` + heap profile + exact node/verdict parity on 0–199. |
| 4 | P6-16 (Golf rank-group dead test and budget) + TriPeaks budget | `solver/{face,golf/*,mod}.rs`, `decisions.md` | Golf and TriPeaks peak ≤13.5 MiB (calc.); large Golf speedup (budget cut depends on dead test). | Low (check dead test vs exhaustive engine search). | Seeds 0–999 for Golf and TriPeaks: Unk%, nodes, time, peak heap. |
| 5 | `packed.rs` `Word` trait (`[u64; 2]` for Klondike) | `solver/packed.rs`, `solver/klondike/layout.rs` | Trait in place; faster 32-bit; zero behavior/size regression. | Very low (bit-for-bit identical check). | Existing `packed.rs` and `klondike/layout/tests.rs` + `solver_perf`. |
| 6 | FreeCell 192-bit `Packed<[u64; 3]>` `Store` | `solver/packed.rs`, `solver/freecell/{mod,layout}.rs` | Peak heap 30.8 (meas.) → ~7.5 MiB (calc.); same verdicts/nodes. | Low (round-trip and whole-vs-packed parity tests like Klondike). | Heap profile at 100k + `solver_perf` 0–199 (check unpack CPU overhead). |
| 7 | Spider `weighted_best_first`: `Chunks` + `u32` + flat 96 B `Store` | `solver/search/weighted_best_first.rs`, `solver/spider/{multi,layout}.rs` | Spider 4-suit peak 244–486 → ~20 MiB (calc.). | Low–med (verify identical search order/counts). | Heap profile on Spider 4-suit Unknown deals + `api.rs` pinned counts. |
| 8 | P6-15 (Yukon/Australian 128 b + Pyramid Relaxed 64 b BestFirst) | `solver/{packed,yukon/*,pyramid/*,mod}.rs` | Lower Unk on Yukon (32%), Australian (34%), Pyramid R (22%) at ≤21 MiB instead of 176 MiB (calc.); fast Yukon `fits()` + safe `Down` filter. | Med (new heuristics; check Yukon/Pyramid soundness vs naive). | Seeds 0–199: Unk%, time, peak heap, 0 flips; re-tune budgets. |
| 9 | P6-17 (Spider stratified beam) + P7-13 (`GameOptions`) | `solver/spider/multi.rs`, `solver/{klondike,spider,golf}/*` | Spider 4-suit W% ~80→90% (target); solver covers all P6-06 options (`klondike_passes` stays 128 b; `any_empty` uses 192 b or `Whole`). | Low–med (option model-vs-engine tests). | Seeds 0–49/199 per option + T-29 update. |
| 10 | O-137 and O-138 (shared `Foundations`, `u8` `Columns`/`Talon`, zero-alloc step builders) + curated table regen | `solver/{foundations,board,*}.rs`, `curated/table.rs`, `tests/curated_seeds.rs` | Shrinks `Position` 20–38% (calc., faster clones); removes `PROOF_BUDGET_FACTOR`. | Low (assert `size_of <= old`). | `solver_perf` + `curated_seeds.rs` at 1× default budget. |

Open-card adjustments (do not edit cards in this PR):

- P6-15: run after PR 5 (`Word` trait) so best-first lands directly with 128-bit Yukon/Australian and 64-bit Pyramid Relaxed packing; also add safe-card filtering on `Step::Down` and fast integer `fits()` in Yukon, and re-tune Australian and Pyramid budgets.
- P6-16: use `Model::Key = u64` directly in `Seen<u64>` (with mixed `KeyHasher::write_u64`), not hashed back into `u128`; pair with TriPeaks budget reduction.
- P7-13: run after PR 1 so limited-pass Klondike builds on the deduplicated `talon_plays`; note `klondike_passes` alone adds only +2 b (119 b, still fits 128 b), while `klondike_any_empty` needs 192 b (available after PR 6) or `Whole`.
- O-137 and O-138: keep after PRs 1–9; update O-138's acceptance from `size_of::<Position>() == old` to `<= old` so `len`/`hidden`/`stock_len` can shrink from `usize` to `u8`, and sort steps in-place in `out`.

What only a measurement can decide:

- Optimal Klondike DFS probe cap (2k vs 5k vs 10k nodes) on seeds 0–199, how many of the 8 + 15 deals it recovers, and whether draw-3 Unknown falls below 18%.
- Real wall-clock speedup of draw-3 talon dedup, `u8` `Position` lengths, and unpack cost of 192-bit FreeCell and 96 B Spider stores.
- New Unknown% and budgets for Pyramid Relaxed, Yukon Classic, and Australian Patience under best-first, and for Golf and TriPeaks on seeds 0–999 after P6-16.
- Whether lowering `SEEN_RESERVE_CAP` (`hash.rs:99`) from 262,144 to 16,384–32,768 improves average time via L2 locality without hurting worst-case time.
- Whether 5 check bits in `u64` for Pyramid Relaxed (1/32 random pass, 100% single-bit detection) suffice, or whether 128-bit `Store` (+3.9 MiB at 500k, calculated) is preferred.
