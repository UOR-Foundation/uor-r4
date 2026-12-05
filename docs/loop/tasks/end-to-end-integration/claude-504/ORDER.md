# ORDER: end-to-end-integration, claude-504 (workstream E, unit E10: divide and rescale audit; first site, the Givens beta table per step)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). Coordinator direction 2026-12-05T21:05Z: "E10 divide/rescale audit. List every remaining integer divide, modulo, sqrt and rescale-and-round … convert to a power-of-two shift, or a precomputed reciprocal … wherever the result is provably bit-identical … ORDER + fresh-context red-team first." Casey 21:04Z asked whether the Chinese remainder theorem (CRT) would help cut the butterfly divides.

## What the inventory found

Full table in the REPORT.

- **The CUDA kernel has no native `/` or `%`.** Every divide is a bit-serial shift-subtract loop: `div_u64_nodiv` and `div_u128_nodiv` (`butterfly_kernels_v4.cu:133–188`). Each runs `clz(den) − clz(num) + 1` iterations, and the trip count varies from thread to thread. Every square root is a bit-by-bit `isqrt_*_nodiv`: up to 32 or 64 iterations.
- **The hottest divide by call count is `givens_beta_q15_dev(alpha)`** (`:366`). It is called once per butterfly pair, per stage, per butterfly, per layer, per token, in `block_lifting_forward` (`:415`). `block_lifting_backward` (`:451–452`) adds `givens_dbeta_dalpha_q15_dev`.
  - At D = 512 there are 256 pairs × 9 stages = 2,304 divides per butterfly pass. The 18 lifting call sites run that many on every token in forward and backward.
  - Both functions depend only on the int16 shear `alpha`. The shears change once per step, in `bfy_v4_adamw_update_kernel`.

## Change (this unit's code)

- A new kernel `bfy_v4_givens_table_kernel(weights, n, beta_tab, dbeta_tab)` writes `beta_tab[k] = givens_beta_q15_dev(weights[k])` and `dbeta_tab[k] = givens_dbeta_dalpha_q15_dev(weights[k])` for every weight index `k`.
  - It runs over all weight indices, not only shears, because it costs one pass per step. It calls the same device functions, so its values are equal by construction.
- The host launches it after every AdamW update and after every weight upload, before the next `fwd_bwd` or eval launch.
- `block_lifting_forward` and `block_lifting_backward` read `beta_tab` and `dbeta_tab` at the shear's weight index instead of calling the divide.
  - The table kernel also writes a device descriptor `g_givens_tab = {weights, beta_tab, dbeta_tab, n}`. The lifting functions take the index as `shears − g_givens_tab.w0`.
  - **Provenance (red-team finding 1):** every shear pointer that reaches a lifting function is derived from the `weights` kernel argument. This was traced statically: the direct `weights + lo.*` sites; `kv_weights(weights + kv_off)` (wq, wk, wv); `attn_weights(weights + attn_off + …)` (wq, wk, wv, wo); `up_w`, `gate_w` and `out_w = weights + lo.ffn_base + …`; `out_bout = out_diag + dim` from `weights + out_off`; and `head_proj_*_w` from `coarse_centroids`, which comes from `weights`. Both `fwd_bwd` and `eval` receive `self.d_weights`, the buffer the table was built from.
  - A gate build defines `BFY_GIVENS_TABLE_RANGE_CHECK`, so every lifting call traps (`__trap`) if its shear range falls outside `[w0, w0 + n)`.
  - I chose this over threading two pointers through the four helpers and the two weight structs (about 70 call sites). The arithmetic is identical; only the way the base reaches the function differs.
- **Writers of `d_weights` (red-team finding 3):** `new()` (`clone_htod`) and `bfy_v4_adamw_update_kernel`, and nothing else in the crate (`grep d_weights`). There is no reload path: checkpoints, stages, SFT and the eval-only paths each build a new engine, which fills the table in `new()`. Every launch uses the engine's one default stream. The refresh runs at the end of `new()` and right after the AdamW launch, before its `synchronize`.
- **Storage:** `beta_tab` is `int16` (beta is clamped to the int16 range) and `dbeta_tab` is `int32` (up to ±65,536), allocated once: 3 × 41 MB about 124 MB total on a 24 GB card.
- Nothing else changes: no other divide, rounding or launch configuration.

## Gates

1. **Exhaustive equality:** for all 65,536 int16 values of alpha, the GPU table equals the CPU reference `givens_beta_q15` and the CPU derivative function, compared value by value.
2. **Bit-identical training:** at batch 64 on the claude-499 argv, the final window loss is 1,186,737 and the model sha256 is `79917e2c…`, the same as main (A).
3. **Staleness, measured directly (red-team finding 2):** after each stage, `bfy_v4_givens_table_check_kernel` counts the weight indices whose entry differs from a fresh computation, printed as `givens_table_stale=N`. Arm B must print 0.
   - **Negative arm C** is B with the refresh after AdamW deleted. It must print N > 0 and miss the gate 2 loss. Both conditions together show that the table is the path being read and that the check can see staleness.
   - **Range arm R** is B built with `BFY_GIVENS_TABLE_RANGE_CHECK`. It must complete without a trap and reach gate 2's loss.
4. **Speed:** 3 interleaved A/B pairs at batch 64 and one pair at batch 128 on the same pod. The bar is a median B/A of at least 1.10 at batch 64, with every pair at least 1.05. tok/s is defined as in claude-503 (3,276,800 tokens / `stage 1 DONE` seconds). Clocks and co-tenants are logged around each run.
5. **Static:** ptxas `-v` registers and spills for both arms. Removing the inlined divide loops may lower the register pressure found in claude-499.
6. No float, MMA, softmax or matmul. The existing `ptx_scan` test passes.

## What the REPORT also covers (no code)

- **Remaining sites,** each with its kind and why it stays:
  - per-row reciprocals already hoisted (rmsnorm `(1<<40)/rms`);
  - per-call divides by sums and counts (PKM weights, sparsemax τ, kv read, stereographic gate);
  - AdamW `m·lr/(isqrt(v)+eps)`, once per weight per step;
  - the CPU-path sites, rmsnorm per element and isqrt Newton loops.
  For each, I'll say whether a multiply-high reciprocal can be proved exact over its operand range.
- **CRT/RNS:** it cannot carry rescale-and-round, clamp, sign/ReGLU or compare without base extension. So it is a candidate only for wide exact accumulators with no rounding inside. I'll list the accumulators found (rmsnorm `sum_sq`, gradient sums by `atomic_add_i64`) with their widths and term counts, and whether any needs more than 64 bits.

## Outcomes

- **Pass:** merge; the next unit takes the next site by measured share.
- **Speed bar missed but exact:** keep if the gain is at least 1.00× in every pair (the bit-serial divides are removed for free), and record that divides are not the limiter.
- **Any bit-identity failure:** do not merge; classify the cause.

## Compute

Second pod `vast-64296771` (2 × RTX 4090, $1.669/h, lease `claude/c504-e10`), rented at Casey's 21:07Z direction so this unit runs in parallel with claude-503. The A/B pairs all run on GPU 0. Gate 1 and arms C and R run on GPU 1. About 90 min, under $3. The pod is released when done.

## Scope

- `butterfly_kernels_v4.cu`, `cuda_backend.rs` (table allocation and launches), and one test.
- The claude-504 ORDER, REPORT and evidence, and one notebook row.
