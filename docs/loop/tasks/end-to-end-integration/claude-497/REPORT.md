# REPORT: end-to-end-integration, claude-497 (workstream E, unit E3: prepared attention ButterflyLinear projections): **SPEED GATE MET. With the attention projections' Givens coefficients computed once per model, Wick serves the Stage 2 snapshot at a median of 1,498 tok/s decode on core 12 (ctx 512), against 935 for the E2 build in the same session (5 A/B pairs, 1.60×; bar 1.15×). The M1 goes from 1,182 to 1,298 tok/s (1.10×). The eval digest `b29b03cf…6286` is unchanged at every level on Wick and on the M1.**

## What did not work, first

- **The ORDER's design was not used as written.** The ORDER proposed `PreparedButterflyV4` for the projection butterflies. That type saturates intermediates at `ACT_CLAMP` on its clamped branch, but the attention reference (`LiftingButterfly::forward_inplace`) wraps. On large inputs the two would differ. [claude] decision in this unit: a new `PreparedLifting` keeps the reference's own arithmetic, in the same order, and only reads each pair's `(alpha, beta)` from a table. It equals the reference by construction, so there are no offending inputs to route to the reference path. The cancel probe confirms it.
- **Wick was loaded during the A/B.** Other users' Python jobs kept the load average at 11 on 32 threads, and Tctl was 78–82 °C. The E2 build ran at 687–977 tok/s here, against 1,034–1,055 in claude-496's quieter session. The pairs are interleaved, and E3 is faster in every pair (smallest pair ratio 1.45×). Absolute numbers from this session are low for both arms.
- **The forced-level single runs are noise.** Baseline gave 491 and v3 gave 895, each one run under that load, against 1,498 for auto (v4). They are reported but not used.
- **My first probe-test command hung for 20 minutes.** A stray `python3 -` read stdin, and the test never started. Class: instrument (my command). The test was then added with the editor and run.

## What changed

- `butterfly_rotor.rs`:
  - `PreparedLifting`: a `LiftingButterfly` with `(alpha, beta)` stored per pair. Its forward pass is the reference loop, reading the table instead of calling `givens_beta_q15` (an i64 divide) for every pair on every call.
  - `PreparedButterflyLinear` and `ButterflyLinear::prepare()`: `b_in`, the Q12 diagonal through the reference `round_shift_q12`, then `b_out`. It skips the `z_mid` copy that only the backward pass needs.
- `butterfly_attn.rs`:
  - The `AttnProjections` trait. `attn_step_serve` is unchanged for callers; `attn_step_serve_with<P>` runs the same E2-dispatched body over any projection source.
  - `PreparedAttn` is built from a `TrunkAttn`. Its doc says to rebuild it after any weight change.
- `butterfly_rotor_v4.rs`: `ButterflyV4Prepared` builds one `PreparedAttn` per attention block in `from_model`, and `step_greedy` uses it. Training, `step`, backward, CUDA and the checkpoint format are untouched.
- Tests:
  - `prepared_projection_equals_reference` (the cancel probe): dims 256 and 512. It asserts `stages <= 12`, and the shear sets are seeded, all +32767, all −32767, all `i16::MIN`, all zero, and alternating extremes. Diagonals are random, with `i16::MIN`/`i16::MAX`. Inputs are 100,800 random vectors at three magnitudes, plus edge fills, single spikes and norm² just either side of `SAFE_NORM2`. 102,048 vectors in total.
  - `attn_prepared_projections_follow_a_rebuilt_model` (staleness): one attention shear is changed. A rebuilt `Prepared` matches `step` token by token, and the old one is shown to differ.
  - `stage4_prepared_attention_matches_reference`: runs when `UOR_R4_STAGE4` names a checkpoint, and is skipped otherwise. It does 40,000 projection probes on the real shears of every block's four projections, and checks that `step` equals `step_greedy` on hidden states and greedy token for 600 tokens.

## Measurements

Wick (Ryzen 9 9950X), core 12, `bench-cpu --context 512 --gen 128 --runs 5`, snapshot `stage4.uorbfy04` (`1e4b0e81…`), prompts `c1953f8e…`.

- E2 binary: the claude-496 build, sha `99ff8f81…`, the same binary claude-496 measured.
- E3 binary: E2 at `622a2dee` plus this change, sha `f127f986…`.
- Both are default release builds with empty `RUSTFLAGS`, at auto level (v4).

| Pair | E2 tok/s | E3 tok/s | E2 prefill(512) | E3 prefill(512) |
|---|---|---|---|---|
| 1 | 915 | 1,538 | 541 ms | 320 ms |
| 2 | 935 | 1,467 | 528 ms | 327 ms |
| 3 | 974 | 1,498 | 506 ms | 355 ms |
| 4 | 687 | 1,505 | 737 ms | 324 ms |
| 5 | 977 | 1,421 | 511 ms | 337 ms |
| **median** | **935** | **1,498** (1.60×; bar 1.15×) | 528 ms | 327 ms |

| Check | Result |
|---|---|
| Digest on Wick: forced baseline, v3, v4 (each printed its level), and auto | `b29b03cfc285ad2faf2ad61b09e3fadde3498c77ceb92849ca152e76188de286` |
| Digest on the M1 (aarch64) | `b29b03cf…6286` |
| `bench-cpu` replay_diffs | 0 in every run, both hosts |
| M1 decode at ctx 512, 3 back-to-back pairs | E2 1,182 / 1,172 / 1,188 vs E3 1,301 / 1,287 / 1,298 (median 1,182 → 1,298, 1.10×) |
| wasm32 `butterfly-v4-serving` build | compiles (1,825,420 B) |

The raw logs, binary hashes and the Wick script are in [evidence/](evidence/).

## Checks run at the head

- `cargo test --release -p uor-r4-native-vector --features butterfly-research` with `UOR_R4_STAGE4` set:
  - Wick 156 passed (with the x86-only level test);
  - M1 155 passed;
  - 0 failed. Both printed `stage4: 40000 projection probes, 600 tokens step == step_greedy`.
- **Negative gate (gate 5).** I sabotaged the prepared Q12 diagonal by one LSB (`i64::from(g) + 1`). On the M1, three tests failed:
  - `prepared_projection_equals_reference`;
  - `attn_prepared_projections_follow_a_rebuilt_model`;
  - `attn_prepared_matches_reference_through_wrap_and_reset`.

  The sabotage was then reverted, and `grep SABOTAGE3` finds 0 lines.
- **Reviewer negative gates (M1).** Two more sabotages, each reverted afterwards:
  - Reading `coef[pair_idx ^ 1]` in `PreparedLifting` fails `prepared_projection_equals_reference`.
  - Using `attn_prep.get(0)` for every slot fails `attn_prepared_projections_follow_a_rebuilt_model`.
- After review, the stage4 test draws full-range probes over both signs (`seed >> 32`) and takes token ids modulo the vocabulary without a narrowing cast. It was rerun on the M1 with `UOR_R4_STAGE4` set and passed.
- `#![forbid(unsafe_code)]` is unchanged in the butterfly modules. This change adds no `unsafe`.

## Skills used

- `native-space-cycle` (read): one integer operator with cached coefficients. The training path and its state are unchanged. The bit-identical oracle is the per-token `step == step_greedy` test plus the eval digest.

## Still open

- Each `PreparedAttn` holds a copy of its `TrunkAttn` beside `ButterflyV4Prepared.attn`. That is about 160 KB extra for the 4 blocks of this model, so it was left as is. Only the norm and gain arrays are needed.
- From the claude-496 review: label the level test's `clamped_runs` floor as a reachability check.
- RMSNorm, ReGLU, PKM and the KV read are still not dispatched by SIMD level (from E2).
- Studio does not serve attention checkpoints yet, so a WASM parity run was not required. The serving build compiles.

## Plain summary

Each attention step used to redo a small division for every pair of numbers in its four projections. Those values never change while the model is served, so they are now worked out once when the model loads. On Wick that takes the snapshot from 935 to 1,498 tokens a second on one core, measured side by side, and the M1 gains about 10%. Every answer is bit for bit the same as before, on both machines and at every instruction-set level.
