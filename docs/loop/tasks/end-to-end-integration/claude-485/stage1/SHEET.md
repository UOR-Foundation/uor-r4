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
- **Initialization:** `g = 0`, so every attention layer starts as an exact no-op. `g` still receives a gradient (`dL/dg = dy ⊙ r`), so the read switches on as training needs it. While `g = 0` every other attention parameter gets exactly zero gradient (`dr = g ⊙ dy`), so the oracles below never use this init (FIT finding 1).
- **Seeds:** the trunk draws its parameters exactly as today. The attention parameters come from their own stream (`seed ^ 0x485A_7754_4E00_0000`), drawn after every trunk parameter. So the step-0 trunk of arm A equals arm C's bit for bit.
- **Width:** Wq, Wk and Wv produce 512 coordinates and only the first 256 are used. `ButterflyLinear` is fixed at dim → dim, so this waste is deliberate; the unused half gets zero gradient, and the REPORT counts its cost.

**Exit head:** `kv-ptr-adv` (`kv_on` bits 1|2|4|8) unchanged.

**Placement, why 2/4/6/8:**
- The failure is late (the last position lacks what the question positions hold), so attention must reach the upper trunk.
- Spreading it over four depths lets a lower head move a feature that a higher head then matches on. This is two-step composition; the 8-tap shift already gives each layer the previous token.
- Layer 9 stays recurrence-only before the exit copy head, so the head reads a state that has been mixed once more.
- Four layers rather than ten keeps M1 cost bounded. Per token, each attention layer scores ≤ 512 entries × 4 heads × 64 = 131k integer MACs. The same pattern can extend to more layers later; that is a Stage-2 choice.

**Backward:** inside the kit's reverse-time pass (`t = T−1 … 0`, layers reversed).
- At token t, the attention backward first gives dq̂ for each head (through sparsemax's support and the `kv_score` shift). It then adds dk̂_j and dv_j into per-layer i64 accumulators for every picked entry j in the current window.
- When the reverse loop reaches token j, every token t ≥ j has already been processed, j's own pick included, so its accumulators are complete. They are then pushed back through QK-Norm (`rmsnorm_backward_fast_q15`), Wk, Wv and `norm_a` into dx.
- **Order inside one (t, l):**
  1. The query side runs first: dq̂ per head, plus dk̂_j and dv_j added for every pick j, including j = t itself.
  2. Then token t's own accumulators are flushed through QK-Norm(k), Wk and Wv.
  3. Then dq̂ goes through QK-Norm(q) and Wq.
  4. The three dn sums go through `norm_a` into dx.
- **Window boundaries:**
  - Picks of entries from the previous training window add nothing: they are detached, and the CPU reference truncates at exactly the same boundary.
  - A BOS starts a new window, so no entry before it can be picked after it.
  - O2 has a case whose picks reach into the previous window, and checks that both sides give those entries zero gradient.
- **Sparsemax backward:** the exact Jacobian, `dz_i = dp_i − mean_{j∈S} dp_j` for i in the support S (p_i > 0), else 0. The mean is the floor of the signed sum over |S| ≤ 8, the same rule as `kv_floor_div`: CPU uses `kv_floor_div`; CUDA takes the magnitude through `div_u64_nodiv` and applies the same floor for negative sums. The exit read's existing backward, which averages over all 8 picks, is left unchanged.
- **Determinism:** every product is rounded on its own and summed in i64. Values are clamped only once, when an accumulator is flushed (`clamp_i64_act`), as `kv_backward_step` already does. So the sums do not depend on order, and one block per lane runs them in a fixed sequence anyway.
- Saved per window: n, k̂, v and the per-head picks, in global memory (~4 MiB per lane at T = 512). The kernel's 48 KB static shared memory is already about 47.5 KB used at D = 1024, so nothing new goes in shared memory.

**Division:**
- CUDA: sparsemax's τ and RMSNorm keep the kit's shift-and-subtract `div_u64_nodiv` / `isqrt_*_nodiv`, so there is no hardware divide.
- CPU and M1: these use Rust integer `/`, as `kv_floor_div` already does. The results equal the shift-and-subtract ones exactly; oracle O2 checks that.

**Checkpoint:** a new `UORBFY04` block flag `ATTN`, plus one section listing the attention layers and their parameters.
- Checkpoints without the flag (`f0`, claude-468 `s5000`) load and re-serialize to their own bytes.
- Every parameter is i16 in [−32767, 32767], as now.
- Native state (D85): one integer state; the same operators train and serve.

**Parity oracles (all must hold before any smoke run).** Every O1–O4 case uses live attention:
- `g` is drawn at random from [−2048, −64] ∪ [64, 2048] Q12, so no entry is near 0.
- `gq` and `gk` are drawn from [2048, 3840] ∪ [4352, 6144], so none is within 256 of 4096.
- Each case asserts that the final state differs from the same model with the flag off.
- Each case asserts that every attention parameter family has at least one nonzero gradient.

The oracles:
- **O1, M1 fast path:** CPU reference `step()` = prepared `step_greedy()` bit for bit. This extends the tests at `butterfly_rotor_v4.rs:4855,4996` to the new layers: mid-stream BOS, ring wrap past 512 entries, 4 heads.
- **O2, CUDA = CPU forward and backward:** extends antigravity-7's Gate-2 pure-integer parity to attention on.
  - Required: `loss_diffs = 0`, `grad_diffs = 0`, `state_diffs = 0`.
  - Cases: `D = 64`, `256` and `512`; 1–4 attention layers; a window wrap; BOS at t = 0 and mid-stream; carry carried over, with picks into the previous window.
- **O3, CPU gradient against central finite differences:** for each new parameter family (`norm_a`, Wq, Wk, Wv, Wo, gq, gk, g), with the existing test's tolerance pattern. f64 appears only in the test. At least one case has a negative signed sparsemax sum that |S| does not divide, and asserts that it occurs, so the floor rule for negative sums is exercised (O2 then compares it with CUDA).
- **O4, cross-machine replay:** the replay digest must be equal on Wick's GPU, Wick's CPU and the M1 laptop, for 64 fixed `D87` held-out prompts (not a panel), 16 of them longer than 512 tokens.
  - Run before the smoke pair on a random live-attention `D = 512` checkpoint.
  - Run again on A's step-1,000 checkpoint.
- **O5, format:** `f0` and claude-468 `s5000` bytes round-trip unchanged; a checkpoint with attention round-trips; every tamper test rejects.
- **O6, PTX and SASS:** antigravity-7's Gate-1 audit rules (`antigravity-7/dispatch.sh:96-126`), ported to a Rust check in the kit and run on the new `sm_89` PTX and SASS. Required: zero matching code lines for each of:
  - PTX float: `\.(f16|f16x2|bf16|bf16x2|f32|f64|tf32|e4m3|e5m2|e4m3x2|e5m2x2|approx|ftz)\b`
  - PTX divide: `\b(div|rem)\.(u|s|b)(16|32|64)\b`
  - PTX MMA: `\b(mma|wmma|wgmma|tcgen05\.mma)\b`
  - SASS float: antigravity-7's opcode list (`FADD … MUFU|RRO`), with its move-alias exemption widened for sm_8x printing: `\bHFMA2(\.MMA)?\s+R\d+,\s*-RZ,\s*RZ,` (a register zeroing move, not float arithmetic). The count of exempted lines is reported. Baseline, measured 2026-12-04: the current claude-457 kernel compiled for `sm_89` on Wick (`nvcc -cubin -O3`, 225,395 SASS lines) has 0 lines matching the SASS float list, 0 MMA lines and 0 `HFMA2` lines; its register moves print as `IMAD.MOV`.
  - PTX lines are filtered as antigravity-7's `ptx_code_lines` does: comments and directives are dropped before matching.
  - SASS MMA: `(HMMA|IMMA|BMMA|DMMA|QMMA|GMMA|WMMA|UTCMMA)`

  Static shared memory must also stay within 49,152 B.
- **Negative gates (each oracle must be able to fail):**
  - O2 is rerun with sparsemax τ shifted by +1 on the GPU only, and must fail.
  - O1 has one case built so that two entries tie exactly at the 8th pick (identical keys written at two positions, with different values). The case asserts three things: the tie happens, the two tied entries' values differ, and the 8th pick is inside the sparsemax support (p > 0). Without all three, reversing the tie rule cannot change the output. O1 is then rerun on that case with the prepared path's tie rule reversed, and must fail.
  - O3 is rerun with the mean term dropped from the sparsemax backward, and must fail.
  - O6 is run on a deliberately compiled one-line float kernel, and must flag it.
  - Each restored build is rebuilt and passes again.

**Smoke pair on Wick:**
- **Arms:** A = new trunk; C = the same trunk with the attention flag off. Same seed, same data order, both trained from scratch.
- **Run:** the kit's trainer, 1,000 steps each, `seq_len = 512`, on `D87` English training lanes.
- **Recipe:** antigravity-7's flags, `--lr-q8 8192 --wd-shift 20 --eps 16 --seed 20261128`.
- **Schedule:** `schedule_lr_q8_v4` (kit `main.rs:2072`) with 1,000 total steps. That is a linear warmup from 512 to 8192 over steps 0–200, then linear decay to 512 at step 1,000 (floor 128).
- **Batch:** 64 (32.8M tokens per arm) if arm A's profiled peak memory fits in Wick's free GPU memory minus 2 GiB at launch. Otherwise 48, otherwise 32. Both arms use the batch chosen for A. If even 32 does not fit, the arms wait until Wick's GPU frees, without running smaller.
- **Before launch:** a 20-step throughput and memory profile per arm.
- **Switch-on check:** a unit test asserts that the step-1 integer AdamW update of `g` is nonzero on a real `D87` batch, with the run's own optimizer settings: `lr_q8 = schedule_lr_q8_v4(false, 1, 1000, 8192)` (550), wd-shift 20, eps 16. The run logs, for steps 1–10, the largest |Δg| and the count of nonzero `g` entries per attention layer.

## 4. Predictions and decision rules (set before any loss is seen)

1. **Instrument gate.** O1–O6, O4's pre-smoke run included, and their negative gates all pass, and the switch-on unit test passes, before the smoke pair starts. If one fails, it is fixed or the unit stops there. The smoke pair never runs on code that has not passed parity. O4's second run, on A's step-1,000 checkpoint, comes after the smoke pair and must also pass. If it fails, the smoke result is void and counts as an instrument failure.
2. **Step 0.** A's step-0 loss equals C's exactly (zero-gain init, separate attention seed stream). If not, the build is wrong; stop.
3. **Clean descent (owner's bar).** For each arm, both must hold:
   - the mean training loss over steps 901–1,000 is below the mean over steps 1–100;
   - no step's loss is a saturated sentinel or unchanged for 50 steps.

   C failing as well means the recipe is wrong, not the attention. A's Stage-1 pass also needs rule 3b.

   **3b. Stability of A against C.** Both conditions are measured on the logged training loss, and each one fails Stage 1 for this configuration:
   - A's mean over steps 901–1,000 exceeds C's by more than 2% of C's;
   - A has any step after step 100 whose loss is above A's mean over steps 1–100, and C has no such step.

   The first failure is reported as "attention worse at step 1,000 in this configuration". The second is reported as "attention destabilises training in this configuration".
4. **Attention switches on (reported, and a stop condition only at zero).**
   - Reported: the number of attention layers with nonzero `g` at step 1,000, the mean sparsemax support size, and the fraction of picks outside the last 8 positions.
   - If `g` is still 0 in every layer at step 1,000, first check the steps-1–10 Δg log.
     - If Δg was 0 from step 1, the update is the fault: an instrument failure, fixed and rerun.
     - Otherwise the reading is "the trunk never used the read in 1,000 steps". That is a Stage-1 negative of this configuration, not of the mechanism, and Stage 2 is not proposed on it.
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
- **Launch check:** read `nvidia-smi` for other users' processes and memory, and start only if free memory is at least the profiled need plus 2 GiB.
- **Stop rules:**
  - at 2× an arm's profiled time estimate, check its health. A healthy run is extended and the extension logged (AGENTS.md: never cancel a healthy run on a self-set budget); only the throughput or memory rules stop it;
  - stop an arm if its throughput falls below half the profiled rate for 10 minutes, or if GPU memory exceeds the profile by 20%;
  - stop everything on any O-oracle failure;
  - kill only own PIDs; arm a completion watcher on every detached run.

## 7. What is committed

- Code: the attention module and `UORBFY04` flag/section in `crates/uor-r4-native-vector`; the kit copy with the CUDA changes under `claude-485/`.
- Evidence: parity outputs, the PTX scan, both loss curves (step, loss), and M1 timing.
- Not committed: checkpoints, corpus or data.

TEST FITNESS: FIT (round 1 at 0055366b, non-author fresh context, 2026-12-04: NOT FIT. Blocker: with g = 0 the oracles could not see the attention; fixed by live-attention cases, nonzero-gradient and flag-off-difference asserts, and negative gates. Should-fix 2–8 and nits 9–11 taken: O4 before and after the smoke run, a separate attention seed stream, a g switch-on test and Δg log, the pinned recipe and batch rule, rule 3b, the backward order and window rule, a wall-clock cap and launch check, the width note, the O6 regexes, the clamp rule. Round 2 at ef90095f: NOT FIT on four should-fix findings, all taken: a forced-tie O1 case before its tie-rule negative gate; the switch-on test at the run's step-1 optimizer state (lr_q8 550); a health check and logged extension at 2× the estimate instead of a hard cap; the SASS move-alias exemption and PTX comment filter ported. Nits taken: g, gq, gk ranges exclude the avoided values; O4's second-run failure voids the smoke result; a wait rule below batch 32; rule 3b's two failures named apart; an O3 negative gate; the floor rule for the sparsemax mean. Round 3 at dc7b7d86: NOT FIT on two should-fix findings, both taken: the forced-tie case also asserts different values and a tied 8th pick inside the support; the SASS alias exemption is widened to `HFMA2(.MMA)?` for sm_8x, with a measured sm_89 baseline of 0 float, 0 MMA and 0 HFMA2 lines. Nit taken: an O3 case with a negative sum that |S| does not divide. Round 4 at 12403cd0: FIT, no findings. Checked: the forced-tie case asserts the tie, distinct values and p > 0 before its reversed-tie rerun must fail; the widened alias regex cannot hide an MMA hit; the negative-sum O3 case; the sm_89 baseline is a baseline only, not an O6 pass for the new kernel.)
