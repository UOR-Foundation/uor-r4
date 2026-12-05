# REPORT: end-to-end-integration, claude-496 (workstream E, unit E2: x86-64 runtime SIMD dispatch for the UORBFY04 CPU serve and eval path): **HEADLINE MET. One binary now serves the Stage 2 snapshot at a median of 1,044 tok/s decode on one Wick core (ctx 512), against 652 for main's binary in the same session (5 A/B pairs, 1.60×). Eval of the 64-prompt set drops from 53.1 s to 34.4 s. Every level gives digest `b29b03cf…6286`. Gate 2 (WASM byte-identical) failed as written; the reason is an instrument fault in the ORDER, and a wasm32 run gives the same digest before and after.**

## What did not work, first

- **Gate 2 failed as written.** The ORDER asked for a byte-identical `.wasm` from `cargo build --release --target wasm32-unknown-unknown -p uor-r4-integer --lib --features butterfly-v4-serving`. Before (`a3d56802`) is `419e2cad…`, 1,807,854 B. After (`ebc94d2a`) is `e8966b32…`, 1,807,961 B. Both were built from the same path with the same toolchain, and the after build is deterministic: a rebuild into a fresh target dir gives `e8966b32…` again. [claude] reading of the `wasm-tools print` diff:
  - The function count is the same (1,899).
  - Most differences are data-segment addresses shifted by the panic-location strings, which carry source line numbers that this change moves.
  - Two closures are renamed (`step_greedy` → `step_greedy_body`, `attn_step_serve` → `attn_step_serve_body`).
  - The `.llvm.<hash>` suffixes changed.
  - There is LLVM inlining drift in a few non-arithmetic functions, mainly `ButterflyV4Prepared::new_session` (its `HashMap` seed is now called rather than inlined).
  - Class: `instrument`. Any edit that moves a line in these files changes the `.wasm` bytes, so the gate could not have passed for any change to this crate.
  - Evidence in its place: the claude-485 kit built for `wasm32-wasip1` and run under Node's WASI (`evidence/wasi-run.mjs.txt`) gives digest `b29b03cf…6286` at main and at this head, on the same 64 prompts and 35,968 positions.
  - Decision ([claude], decision review in this unit): gate 2 is recorded as not met as written. The wasm32 digest stands as the behavioural check. A future ORDER should name that check, not byte identity.
- **Dispatch reaches 88%, not 100%, of a static v4 build.** Forced v4 ran at 1,039/1,053/1,051 tok/s against 1,193/1,181/1,192 for `-C target-cpu=x86-64-v4` of the same commit. That passes the cancel probe's 85% line. The rest of the gap is code outside the five entry points (RMSNorm, ReGLU, PKM, KV read), which still compiles for baseline x86-64.
- **AVX-512 buys nothing over AVX2 here.** Forced v3 gave 1,062 tok/s in one run, against 1,044 median for auto (which picks v4). This is not retuned, as the ORDER says. The claim is for Zen 5 (9950X) only.
- **Clocks were not recorded.** My per-pair probe read an empty `cpu MHz` field. Tctl was recorded: 63.4–65.1 °C across all ten runs, load 4.3–5.3 (Stage 2 training holds the GPU and one host thread).
- **First test run on Wick failed as an instrument fault.** My trimmed source archive lacked `docs/labs/*/instrument`, which the workspace needs. A full archive fixed it; the code was unchanged.
- **The first F1 test run on Wick hit a per-user quota on `/tmp`** (a shared 30 GB tmpfs, 81% full with other sessions' files, which I left alone). rustc could not write its temporary files. With `TMPDIR` in my own folder the run passed. Class: instrument.

## What changed

- `crates/uor-r4-native-vector/src/simd_level.rs` (new):
  - `SimdLevel` (baseline, v3, v4), detected once with `is_x86_feature_detected!` and cached in a `OnceLock`.
  - `UOR_R4_SIMD=baseline|v3|v4` forces a level. An unknown or unsupported value panics, and the chosen level is printed to stderr.
  - `call2`/`call3`/`call4` dispatchers.
  - Test-only `call*_at` hooks that assert the level is available.
  - The only `unsafe` in this change is the two call sites in these dispatchers, each reached only for a level that detection confirmed.
- **Five entry points dispatch:**
  - `PreparedButterflyV4::forward_inplace_with_norm` and `forward_inplace_clamped`;
  - `LiftingButterfly::forward_inplace`;
  - `attn_step_serve`;
  - `ButterflyV4Prepared::step_greedy`.
- **How each entry point dispatches:**
  - Each original body moved unchanged into an `#[inline(always)]` `*_body`.
  - Safe `#[target_feature]` wrappers (`*_v3`, `*_v4`) compile that body for each level.
  - The butterfly modules keep `#![forbid(unsafe_code)]` (CHARTER §3.13): the wrappers hold no `unsafe`, and only the dispatchers in `simd_level.rs` call them.
- On aarch64 and wasm32 the macro calls the body directly, so the M1 and wasm paths run the same code as before.
- Test `simd_level_tests::every_level_matches_baseline_on_both_branches`:
  - It covers every available level at dim 64 and 512, with 400 inputs per dim (small, large, wrapped full-range, and the `ACT_CLAMP` / `i32::MIN` / `i32::MAX` edges).
  - Prepared outputs are compared on both branches, and `LiftingButterfly` outputs too.
  - It asserts that at least 100 inputs per dim take the clamped branch; 200 do.
  - After review finding F1 it also calls each level's `forward_inplace_clamped` directly (through `call2_at`) on every input and compares it with the clamped body. That entry point otherwise re-dispatches on the process-wide level, so a fault in one level's clamped wrapper could hide behind the reference. Each level runs 400 direct clamped calls per dim.
  - `UOR_R4_SIMD_REQUIRE=v3,v4` makes it fail when a named level is missing.
- No model, checkpoint, training, GPU or float change. No new dependency.

## Measurements

Wick (Ryzen 9 9950X), core 12, `bench-cpu --context 512 --gen 128 --runs 5`, Stage 2 snapshot `stage4.uorbfy04` (`1e4b0e81…`), prompts `c1953f8e…`.

- Baseline binary: main `a3d56802ed0a7d0d9147470f4546e985f1754736`, default release, empty `RUSTFLAGS`, sha `0a6d651e…`.
- New binary: `ebc94d2a`, the same build settings, sha `99ff8f81…`.

| Pair | main tok/s | E2 auto (v4) tok/s |
|---|---|---|
| 1 | 652 | 1,034 |
| 2 | 649 | 1,038 |
| 3 | 649 | 1,044 |
| 4 | 654 | 1,055 |
| 5 | 653 | 1,053 |
| **median** | **652** | **1,044** (bar 1,000) |

Each auto run also cut prefill(512) from 746–753 ms to 472–479 ms.

| Check | Result |
|---|---|
| Eval, 64 prompts, 35,968 positions | main 53.1 s, E2 34.4 s |
| Cancel probe | forced v4 1,039 / 1,053 / 1,051 vs static v4 1,193 / 1,181 / 1,192 (88%; line 85%) |
| Forced levels, one run each | baseline 658, v3 1,062 |
| Digest, every Wick run | `b29b03cfc285ad2faf2ad61b09e3fadde3498c77ceb92849ca152e76188de286` for main, forced baseline/v3/v4 (each printed its level) and auto |
| Digest, M1 (aarch64, sha `72dbd63e…`) | `b29b03cf…6286` |
| Digest, wasm32-wasip1 under Node WASI | `b29b03cf…6286` at main and at this head |
| `bench-cpu` replay_diffs | 0 in every run |

All raw logs and scripts are in [evidence/](evidence/).

## Checks run at the head

- `cargo test --release -p uor-r4-native-vector --features butterfly-research`: Wick 153 passed, M1 152 passed (the level test is x86-only), 0 failed.
- `UOR_R4_SIMD_REQUIRE=v3,v4 … -- simd_level_tests` on Wick at `622a2dee` (a shallow clone of the pushed branch): passed. Levels tested: baseline, v3, v4. Clamped-branch inputs: 200 per dim per level; direct clamped calls: 400 per dim per level ([evidence/f1-level-test.log](evidence/f1-level-test.log)).
- **Negative gate (gate 5).** I applied [evidence/sabotage.patch.txt](evidence/sabotage.patch.txt), which makes v4 add one to `x[0]` after the prepared butterfly. Results:
  - the level test failed (`prepared dim 64 case 0 level v4`);
  - forced v4 gave digest `cfeb62a9…` and forced baseline `b29b03cf…`.

  The patch was then reversed, and `grep SABOTAGE` finds 0 lines.
- **Second negative gate (F1).** [evidence/sabotage2.patch.txt](evidence/sabotage2.patch.txt) adds one to `x[0]` in `forward_inplace_clamped_v4` only. The level test failed with `clamped dim 64 case 0 level v4` ([evidence/neg2-clamped-v4.log](evidence/neg2-clamped-v4.log)). The patch was reversed; `grep SABOTAGE2` finds 0 lines and the clone has no changes.
- Unsafe placement: `#![forbid(unsafe_code)]` is still in `butterfly_rotor.rs`, `butterfly_rotor_v3.rs` and `butterfly_rotor_v4.rs`, and the crate builds for x86_64 and aarch64.

## Skills used

- `native-space-cycle` (read): this unit changes no state, operator or training path. Replay digests stand in for the bit-identical oracle.

## Still open

- E3 (`claude-497`): prepared attention projections, measured against this build.
- RMSNorm, ReGLU, PKM and the KV read are not dispatched yet. They hold most of the remaining 12% to a static v4 build.
- Gate 2 wording for future units: use the wasm32 execution digest, not byte identity.

## Plain summary

The CPU serving path now picks the fastest instruction set the processor has when the program starts. On Wick this takes the snapshot from 652 to 1,044 tokens a second on one core, and eval from 53 to 34 seconds. Answers are bit for bit the same on Wick, the M1 and WebAssembly. The one gate that failed asked for an identical WebAssembly file, which no source edit could give. A run of the WebAssembly build on the full eval gives the same answers instead.
