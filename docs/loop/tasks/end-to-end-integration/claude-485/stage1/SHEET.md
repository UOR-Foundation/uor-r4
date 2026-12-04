# Pre-registration sheet: Stage 1 of Path A, causal multi-head integer sparsemax self-attention inside the `UORBFY04` trunk (4 of 10 layers), kept `kv-ptr-adv` exit head; parity, PTX scan, a 1,000-step `D87` smoke pair on Wick and M1 decode speed (`claude-485`)

Lab: claude. Date: 2026-12-04 (UTC). Order: [ORDER.md](../ORDER.md). Owner approval: quoted verbatim in the ORDER, 2026-12-04T14:37:32Z.

## 1. Why this run now

- **Five blind panels** (51, 15, 22, 7 and 21 of 128) and **claude-479's probe** point the same way. At `"Assistant:"`, the `f0` trunk's last state separates job from home at 55.9%, which is chance. Over the question tokens the same probe reads 81.6%. The information is in the trunk at the question but does not reach the answer position.
- **Why the exit read alone does not fix it:**
  - The trunk carries the past only through a fixed-size recurrent state per layer and an 8-tap shift.
  - The exit `KvRead` sees the past, but its value is each token's raw embedding row, not a hidden state.
  - So no layer can fetch a computed feature from the question tokens back to the answer position.
- **The owner's Path A:** put causal attention inside the trunk, built only from the integer primitives that already passed parity (`kv_score`, `kv_top_k`, `kv_sparsemax`, `kv_combine`, `kv_residual_add`), with integer QK-Norm.
- **This stage asks only whether that trunk can be built to the project's rules.** Exact GPU ↔ CPU ↔ M1 parity forward and backward, no float, hardware divide or MMA in PTX, loss that descends cleanly, and laptop speed above 200 tok/s. Whether it answers questions is Stage 2's probe479, under a separate approval.

## 2. The real conversation (what must be answered, in Stage 2)

Shape only (panel values stay on Wick):

```
User: <fact giving the job, value A>
User: <fact giving the home, value B>
User: Tell me my occupation.
Assistant:            <- f0's h_last here: 55.9% job/home (chance); question tokens: 81.6%
```

What the new trunk must make possible at `Assistant:`: a head in layer l scores the earlier positions. Its keys are computed from those positions' layer-l states, not their embeddings. It then pulls the question-position state, the 81.6% one, forward into the answer position. Stage 1 does not test this; it builds the mechanism and proves it is exact.

## 3. Design

**Base trunk (unchanged):** antigravity-7's `UORBFY04` shape, as `f0` was trained. That is `D=512`, 10 layers, ReGLU ×4, PKM 8 heads × 32 sub-keys, streaming 512-token windows with the carry kept across windows, and BOS resets. Per layer: RMSNorm1 → 8-tap shift-mix → lifting → rotor/key/value/query → gated S³ carry → `x += conj(q)·h` → RMSNorm2 → ReGLU + PKM → residual (kit `butterfly_kernels_v4.cu:2009-2135`).

**New sublayer, in layers 2, 4, 6 and 8 (0-indexed; 4 of 10):**
- **Where in the layer:** after the carry residual and before RMSNorm2.
- **Projections:** `n = RMSNorm_a(x)`, then `q, k, v = Wq(n), Wk(n), Wv(n)`. Each W is a `dim→dim` `ButterflyLinear`, the exit read's own type.
- **Heads:** h = 0..3 each take a 64-coordinate slice of q, k and v (4 × 64 = 256).
- **QK-Norm:** `q̂_h = rmsnorm_forward_fast_q15(q_h, gq_h)` and `k̂_h = rmsnorm_forward_fast_q15(k_h, gk_h)`, with Q12 gains per head. A key's scale is then fixed by its gain, not by drift in the trunk; that drift was claude-480's failure.
- **Entries and causality:** at token t, the entry (k̂_t, v_t) is appended first. The query then scores every visible entry j ≤ t, so a token can read itself. This rule differs from the exit read, where a key becomes visible only one step later. Here the first token of a sequence always has one entry.
- **Window:** the last W = 512 entries since the latest BOS, per layer, as a ring.
  - **Across training windows:** entries persist from one 512-token training window into the next, as the carry does. The previous window's entries are read as constants: no gradient flows back across a window boundary, the same truncation the carry already has (`dh_carry_ws` is zeroed per window).
  - **Same rule in serving:** serving uses the same W, ring and BOS reset, so training and serving see the same entries.
- **Read and output:**
  - Per head: `z = kv_score(q̂_h, k̂_j)` over the window, then `kv_top_k` (8), `kv_sparsemax`, and `kv_combine` over the picked `v_j` slices into `o[h·64..]`.
  - The other 256 coordinates of `o` are 0.
  - Then `r = Wo(o)`, and `x = kv_residual_add(x, g_q12, r)`.
- **New parameters per attention layer:** `norm_a`, Wq, Wk, Wv, Wo, gq (4 × 64), gk (4 × 64) and g (512).
- **Initialization:** `g = 0`, so every attention layer starts as an exact no-op. At step 0 the new trunk equals the no-attention trunk with the same seed, bit for bit. `g` still receives a gradient (`dL/dg = dy ⊙ r`), so the read switches on as training needs it.

**Exit head:** `kv-ptr-adv` (`kv_on` bits 1|2|4|8) unchanged.

**Placement, why 2/4/6/8:**
- The failure is late (the last position lacks what the question positions hold), so attention must reach the upper trunk.
- Spreading it over four depths lets a lower head move a feature that a higher head then matches on. This is two-step composition; the 8-tap shift already gives each layer the previous token.
- Layer 9 stays recurrence-only before the exit copy head, so the head reads a state that has been mixed once more.
- Four layers rather than ten keeps M1 cost bounded. Per token, each attention layer scores ≤ 512 entries × 4 heads × 64 = 131k integer MACs. The same pattern can extend to more layers later; that is a Stage-2 choice.

**Backward:** inside the kit's reverse-time pass (`t = T−1 … 0`, layers reversed).
- At token t, the attention backward first gives dq̂ for each head (through sparsemax's support and the `kv_score` shift). It then adds dk̂_j and dv_j into per-layer i64 accumulators for every picked entry j in the current window.
- When the reverse loop reaches token j, every token t ≥ j has already been processed, j's own pick included, so its accumulators are complete. They are then pushed back through QK-Norm (`rmsnorm_backward_fast_q15`), Wk, Wv and `norm_a` into dx.
- Order is fixed (one block per lane, sequential), so the i64 sums are deterministic.
- Saved per window: n, k̂, v and the per-head picks, in global memory (~4 MiB per lane at T = 512). The kernel's 48 KB static shared memory is already about 47.5 KB used at D = 1024, so nothing new goes in shared memory.

**Division:**
- CUDA: sparsemax's τ and RMSNorm keep the kit's shift-and-subtract `div_u64_nodiv` / `isqrt_*_nodiv`, so there is no hardware divide.
- CPU and M1: these use Rust integer `/`, as `kv_floor_div` already does. The results equal the shift-and-subtract ones exactly; oracle O2 checks that.

**Checkpoint:** a new `UORBFY04` block flag `ATTN`, plus one section listing the attention layers and their parameters.
- Checkpoints without the flag (`f0`, claude-468 `s5000`) load and re-serialize to their own bytes.
- Every parameter is i16 in [−32767, 32767], as now.
- Native state (D85): one integer state; the same operators train and serve.

**Parity oracles (all must hold before any smoke run):**
- **O1, M1 fast path:** CPU reference `step()` = prepared `step_greedy()` bit for bit. This extends the tests at `butterfly_rotor_v4.rs:4855,4996` to the new layers: attention on, mid-stream BOS, ring wrap past 512 entries, 4 heads.
- **O2, CUDA = CPU forward and backward:** extends antigravity-7's Gate-2 pure-integer parity to attention on. Required: `loss_diffs = 0`, `grad_diffs = 0`, `state_diffs = 0`, at `D = 64`, `256` and `512`, with 1–4 attention layers, a window wrap, BOS at t = 0 and mid-stream, and carry carried over.
- **O3, CPU gradient against central finite differences:** for each new parameter family (`norm_a`, Wq, Wk, Wv, Wo, gq, gk, g), with the existing test's tolerance pattern; f64 appears only in the test.
- **O4, cross-machine replay:** the smoke checkpoint's replay digest is equal on Wick's GPU, Wick's CPU and the M1 laptop, for 64 fixed `D87` held-out prompts (not a panel).
- **O5, format:** `f0` and claude-468 `s5000` bytes round-trip unchanged; a checkpoint with attention round-trips; every tamper test rejects.
- **O6, PTX:** the scan antigravity-7 used for its `sm_120` cubin, rerun on the new cubin. Required: 0 float instructions (`.f16/.f32/.f64` arithmetic or `cvt` to or from float), 0 hardware `div`/`rem`, 0 `mma`/`wmma`. If that scan is not in the repo, its rules are ported into the kit as a test.

**Smoke pair on Wick:**
- **Arms:** A = new trunk; C = the same trunk with the attention flag off. Same seed, same data order, both trained from scratch.
- **Run:** the kit's trainer, 1,000 steps each, `seq_len = 512`, batch 64 (32.8M tokens per arm), antigravity-7's learning rate and schedule, on `D87` English training lanes.
- **Before launch:** a 20-step throughput and memory profile per arm, to set the batch inside Wick's free GPU memory.

## 4. Predictions and decision rules (set before any loss is seen)

1. **Instrument gate.** O1–O6 all pass before the smoke pair starts. If one fails, it is fixed or the unit stops there; the smoke pair never runs on code that has not passed parity.
2. **Step 0.** A's step-0 loss equals C's exactly (zero-gain init). If not, the build is wrong; stop.
3. **Clean descent (owner's bar).** For each arm, both must hold:
   - the mean training loss over steps 901–1,000 is below the mean over steps 1–100;
   - no step's loss is a saturated sentinel or unchanged for 50 steps.

   A passing this is the Stage-1 pass. C failing it as well means the recipe is wrong, not the attention.
4. **Attention switches on (reported, and a stop condition only at zero).**
   - Reported: the number of attention layers with nonzero `g` at step 1,000, the mean sparsemax support size, and the fraction of picks outside the last 8 positions.
   - If `g` is still 0 in every layer at step 1,000, the reading is "the trunk never used the read in 1,000 steps". That is reported as a Stage-1 negative of this configuration, not of the mechanism. Stage 2 is not proposed on it.
5. **A against C (reported, not a gate).** Held-out `D87` loss at step 1,000 for both arms. 1,000 steps cannot decide whether attention helps; that is Stage 2.
6. **Speed (owner's bar).** M1 single-core decode with the prepared path on A's checkpoint must be ≥ 200 tok/s at 512 tokens of context (the full window). It is also reported at 64 and 1,024 tokens. Below 200, the configuration fails the speed bar and the REPORT names the cost by layer.

## 5. Rival explanations and falsifiers

- **"Descent comes from the rest of the trunk, not attention."** Expected at 1,000 steps. That is why rule 4 reports `g` and picks, and C is run beside A. Stage 1 does not claim attention helps.
- **"Parity holds only on small shapes."** O2 runs D = 512 with all four attention layers and a window wrap, and O4 runs the trained D = 512 checkpoint across three machines.
- **"QK-Norm hides a scale problem."** The scores use normalized keys by construction. The gains gq and gk are reported at step 1,000; gains pinned at the clamp would be a finding.
- **"The ring/window rule differs between training and serving."** O4 replays prompts longer than 512 tokens across windows on all three machines. Any digest difference fails it.

## 6. Budget

- **Compute:** Wick's own RTX 4090, $0, no pod (D94). Wick's GPU is shared, so the start bar is the profiled need plus a margin.
- **Expected time:** the two arms take about 1–3 h together, after the profile; builds and parity runs add less than 1 h.
- **Laptop:** builds and M1 timing only.
- **Stop rules:**
  - stop an arm if its throughput falls below half the profiled rate for 10 minutes, or if GPU memory exceeds the profile by 20%;
  - stop everything on any O-oracle failure;
  - kill only own PIDs; arm a completion watcher on every detached run.

## 7. What is committed

- Code: the attention module and `UORBFY04` flag/section in `crates/uor-r4-native-vector`; the kit copy with the CUDA changes under `claude-485/`.
- Evidence: parity outputs, the PTX scan, both loss curves (step, loss), and M1 timing.
- Not committed: checkpoints, corpus or data.

TEST FITNESS: PENDING (non-author fresh-context read requested before any GPU run)
