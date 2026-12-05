# ORDER: end-to-end-integration, claude-496 (workstream E, unit E2: x86-64 runtime SIMD dispatch for the UORBFY04 CPU serve and eval path)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). Workstream E (D95, owner 5 Dec 15:27Z: "we should always be optimizing our training to be faster, same with our testing and serving"). Brief from the PM coordinator session, 5 Dec 15:43Z. Not a bar, status or scope change.

## What [claude] measured before this ORDER (Wick 9950X, core 12, same session, 5 Dec)

- Today's binaries build for baseline x86-64 (SSE2). `bench-cpu` on Stage 2 snapshot `stage4.uorbfy04` (sha `1e4b0e81…`) at 512 tokens of context: 634–649 tok/s decode. Static builds: x86-64-v2 982, v3 1,079, v4 1,225, native 1,072–1,079.
- Eval (`replay-digest --engine cpu`, 64 prompts `c485/o4/prompts.json` sha `c1953f8e…`, 35,968 positions): generic 53.9–54.3 s, native 32.8 s. Digest `b29b03cf…6286` in both, so the integer path is bit-identical across builds.
- The KV read is 4.6% of step time; lifting butterflies are about 74% (profile in the e-profile notes).

## Headline

Serve decode tok/s on Wick CPU, ctx 512, one core, from today's 648 to at least 1,000, from **one** binary that still runs on any x86-64. Eval positions/s reported beside it.

## Design

`uor-r4-native-vector` gains a CPU level (`baseline`, `v3` = AVX2/BMI1/BMI2/FMA/LZCNT/MOVBE, `v4` = v3 + AVX-512 F/BW/CD/DQ/VL), found once with `is_x86_feature_detected!` (the house pattern in `crates/uor-r4-simd`) and cached in a static `OnceLock`. Hot calls never re-detect: each reads the cached byte, one relaxed load per butterfly call, never per stage. Five entry points dispatch: the `#[inline(never)]` leaves `PreparedButterflyV4::forward_inplace_with_norm` and `forward_inplace_clamped`, `LiftingButterfly::forward_inplace`, plus `attn_step_serve` and `ButterflyV4Prepared::step_greedy`. Each calls one `#[inline(always)]` body through a `#[target_feature]` wrapper per level. A leaf called from a dispatched caller dispatches again, because target features do not cross an `#[inline(never)]` boundary. Each `unsafe` wrapper is reachable only after detection says the level is present; that precondition is written on it.

`UOR_R4_SIMD=baseline|v3|v4` forces a level so one binary can run every level. An unknown value, or a level the CPU lacks, panics at first use: no silent fallback. When the variable is set, the crate prints the level it selected to stderr once, so every parity row records the level that actually ran.

No hand-written intrinsics; compiler code generation only. The integer arithmetic is unchanged: no matmul, softmax or float is added (§3), and D85 replay must stay bit-identical. Everything is `cfg(target_arch = "x86_64")`, so aarch64 (M1) and wasm32 compile the same code as today.

Callers (grep): `butterfly_rotor{,_v3,_v4}.rs`, `butterfly_attn.rs`, `uor-r4-integer` butterfly-v4 chat, the claude-485 kit, `examples/ncq001s_*`. CUDA does not call them; CPU training references use `LiftingButterfly`, so the tests cover every level.

## Cancel probe (run first, committed before code outside this folder)

Dispatch on all five entry points. Same session, A/B/A/B. If forced-v4 decode tok/s is under 85% of the static `-C target-cpu=x86-64-v4` build of the same commit, this design is cancelled. The fallback is then multi-target builds (baseline/v3/v4 binaries plus a cpuid launcher in a kit), under a repair ORDER. Class `instrument` if the shortfall is the bench, `mechanism` if it is dispatch.

## Gates (done when, all `host`)

1. **Parity.** Every build below gives digest `b29b03cf…6286` on the 64-prompt eval, with the printed level recorded:
   - baseline = main at `a3d56802ed0a7d0d9147470f4546e985f1754736`, `cargo build --release` (default profile: opt 3, no LTO, 16 codegen units), empty `RUSTFLAGS`, binary sha recorded;
   - the new binary forced to baseline, v3 and v4, and auto;
   - an M1 (aarch64) build on the laptop.
   `bench-cpu` replay_diffs must be 0 everywhere.
2. **WASM unaffected.** `cargo build --release --target wasm32-unknown-unknown -p uor-r4-integer --lib --features butterfly-v4-serving` gives a byte-identical `.wasm` before and after.
3. **Speed.** Fair baseline = the gate 1 baseline binary. Same session, 5 A/B pairs, pinned to core 12. The binding bar is median serve tok/s ≥ 1,000; 1.4× of 648 is only 907. Report eval seconds, spread, load, Tctl and clocks under v4 (AVX-512 frequency). The claim is Zen 5 (9950X) only. Below the bar: report and stop, no retuning.
4. **Tests.** `cargo test -p uor-r4-native-vector --features butterfly-research` green on Wick and on the M1. A new test runs every level on random inputs and asserts equal outputs, including inputs above the `SAFE_NORM2` bound. It asserts that the clamped branch ran at least 100 times per level. On Wick it fails if v3 or v4 is not detected, and it prints the levels tested.
5. **Negative gate.** Route v4 to a body with a deliberate off-by-one, confirm that both the gate 4 test and the gate 1 digest fail, then restore.

## Not in scope

GPU (Stage 2 holds the card), training numerics, model or checkpoint changes, the prepared attention projections (E3, claude-497), any new dependency.

## Scope

- `crates/uor-r4-native-vector/src/**`
- `docs/loop/tasks/end-to-end-integration/claude-496/**`

Cost: $0, Wick CPU and the laptop. Branch `claude/project-thread-nn04j7`.

Red team (fresh-context reviewer, 5 Dec): START WITH CHANGES; changes applied in this text (dispatch at all five entry points, no silent fallback, clamped-path and negative gates, exact baseline).
