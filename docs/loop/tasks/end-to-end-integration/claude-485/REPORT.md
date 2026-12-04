# REPORT: end-to-end-integration, claude-485 (Stage 1 of Path A: causal 4-head integer sparsemax self-attention inside the `UORBFY04` trunk at layers 2/4/6/8, `kv-ptr-adv` exit head kept): **STAGE 1 BARS MET. Every oracle and its negative gate held; GPU, Wick CPU and M1 replay digests are equal before and after training (`5eaf85d7…` on A's step 1,000). PTX and SASS have 0 float, 0 divide and 0 MMA lines. Both arms descend cleanly over 1,000 `D87` steps (A 1,367,636 → 288,455 mean loss, C 1,371,417 → 293,377); A is not worse than C. All four layers' g are nonzero. M1 decode at 512 tokens of context is 1,111 tok/s (bar 200). Attention roughly halves M1 decode against the same trunk without it. Its picks are no more local than an untrained model's.**

Lab: claude. Date: 2026-12-04 (UTC). Order: [ORDER.md](ORDER.md). Sheet: [stage1/SHEET.md](stage1/SHEET.md) (non-author FIT, round 4, at `78065c75`). Evidence: [stage1/evidence/](stage1/evidence/).

## What did not work, first

- **[claude] Attention costs about half of M1 decode speed.** At 512 tokens of context, timed back to back on the same laptop, A decodes 903 tok/s and C 1,878 tok/s (prefill 493 ms against 279 ms). Speed bar met with room to spare, but the cost is real. Per token, each attention layer adds four `ButterflyLinear`s (three of them half wasted, below) and 4 heads × up to 512 scores of 64 coordinates.
- **[claude] At step 1,000 the picks are no more local than at random init.** On the O4 prompts, 904–914‰ of A's top-8 picks are 8 or more positions back. The untrained live checkpoint, with random gains, gives 906–909‰. The sparsemax support grew from 3.57–3.69 to 4.00–4.64 picks per head-step, so the weights spread over more picks. Neither number shows a learned read pattern yet. This is [claude]'s reading of two counts, not a test.
- **[claude] A's gain over C is small and within what 1,000 steps can decide.** A's mean loss over steps 901–1,000 is 1.7% below C's; held-out chat-v0-p2 differs by 0.1%, E1_all by 1.0%. The SHEET reports this (rule 5); it is not evidence that attention helps.
- **[claude] The switch-on check on real `D87` data is a run guard.** The SHEET (§3) asks for a test of the step-1 AdamW update of `g` at lr_q8 550 on a real `D87` batch. The unit test `attn_gain_switches_on_from_zero` checks the same switch-on on a synthetic stream; the real-batch check runs inside the trainer: `train-int` stops with an error if every attention layer's step-1 Δg is 0, and refuses `--attn-layers` without `--step-log` and `--g-log-steps ≥ 1`. Arm A logged Δg = 1 in all four layers at step 1 (lr_q8 550).
- **[claude] O2's negative-gate run exited 1 after its result.** With sparsemax τ shifted by +1 on the GPU only, every attention case reported diffs (16 cases with nonzero diffs, e.g. the D = 512 four-layer case: 8,619,116 diffs, loss 2, grad 2,656,223). The run then failed writing its JSON summary to a folder that did not exist. The diff counts in [o2-negative-tau-plus-1.log](stage1/evidence/o2-negative-tau-plus-1.log) are the evidence; the restored build passed again (80 cases, 0 diffs, [o2-finite-pass.log](stage1/evidence/o2-finite-pass.log)).
- **[claude] An instrument fault was found and fixed before the smoke pair.** The trainer's Bar-A CPU spot-check (stage 0) reported 64 mismatches on the attention checkpoint. Cause: the spot-check's mass ignored the exit copy head's votes, which the GPU eval mixes in. O4 with votes already matched the GPU. The spot-check now steps a prepared session beside the reference and uses its votes; the profile then ran clean.
- **[claude] The SHEET's rounding wording is looser than the code.** SHEET §3 says "every product is rounded on its own". In the attention backward, `dp` (the 64-coordinate dot of `d_o` with each picked v) sums exact products and rounds once per pick, on CPU and CUDA alike, so O2's 0 diffs still hold; only the wording differs. Fresh review also raised three points that need no change: the device window bound is enforced at both call sites (`lo_step ≥ cur − 511`); `dz · k` is an unclamped i64 product on both sides; with activations clamped to 2^22, `dp` is at most 2^35, `dz` 2^36 and the product 2^58, below 2^63, and it is shifted before it is summed; and the residual clamp passes the gradient straight through, the same rule as the existing exit read (`kv_backward_step`).
- **[claude] The last review round changed code after the runs.** None of these changes alter a computed value; the runs above used the build before them.
  - The window test now compares the windowed backward state with an all-step state, entry by entry. Reversing the slot order makes it fail.
  - The GPU constructor now refuses attention layers that are not strictly increasing, are outside the trunk, or do not match their blocks one to one. The kernel finds block i at the i-th set bit of the layer mask.
  - AdamW refuses moments or gradients without the model's attention slots.
  - `train-int` now refuses an unparsable `--max-steps` or `--g-log-steps`.
- **[claude] Three review points are covered by other checks rather than their own unit test.**
  - No finite-difference test targets the attention shears alone. Wq, Wk, Wv and Wo are the existing `ButterflyLinear`, whose backward is reused unchanged, and O2 compares the attention gradients end to end, CPU against CUDA.
  - No test separates the attention seeds from the trunk seeds. The smoke pair's equal step-1 loss is the evidence: g = 0 at init makes A's first forward equal C's.
  - The GPU's carry and shift download leaves out the attention ring. It is used only for the parity check; no run resumes a stream's state, and `reset_stream_states` zeroes the ring.
- **[claude] Wasted width (SHEET §3, "Width").** Wq, Wk and Wv are `dim → dim` `ButterflyLinear`s that produce 512 coordinates; only the first 256 are read. Each attention layer therefore computes 3 × 256 unused outputs per token, and those halves get zero gradient.

## What changed

**Architecture (as built; SHEET §3):**
- Base trunk unchanged: `UORBFY04`, D = 512, 10 layers, ReGLU ×4, PKM 8 heads × 32 sub-keys, 512-token streaming windows with the carry kept across windows, BOS resets.
- New sublayer in layers 2, 4, 6 and 8 (0-indexed), after the carry residual and before RMSNorm2:
  - `n = RMSNorm_a(x)`; `q, k, v = Wq(n), Wk(n), Wv(n)` (`ButterflyLinear`, D → D).
  - 4 heads × 64 coordinates (the first 256 of q, k, v).
  - Integer QK-Norm per head: `q̂_h = rmsnorm_forward_fast_q15(q_h, gq_h)`, `k̂_h = rmsnorm_forward_fast_q15(k_h, gk_h)`, Q12 gains.
  - Causal ring of the last 512 entries since the latest BOS, per layer; token t appends (k̂_t, v_t) first, then reads every entry j ≤ t. Entries persist across training windows as constants (no gradient across a window boundary, as for the carry).
  - Per head: `kv_score` → `kv_top_k` (8) → exact integer `kv_sparsemax` → `kv_combine` over the picked v slices; `r = Wo(o)`; `x = kv_residual_add(x, g_q12, r)`.
  - New parameters per layer: `norm_a` (512), Wq, Wk, Wv, Wo (5,120 each), gq (256), gk (256), g (512): 22,016 per layer, 88,064 in all. Arm A has 10,298,625 parameters (20,605,530 B); arm C 10,210,561 (20,429,382 B).
  - Init: g = 0, so each attention layer starts as an exact no-op; its parameters come from their own seed stream (`seed ^ 0x485A_7754_4E00_0000`), drawn after the trunk's.
- Backward: exact, inside the kit's reverse-time pass; dk̂/dv for every picked entry accumulate in per-layer i64 buffers and flush when the reverse loop reaches the entry. Sparsemax backward is the exact Jacobian with the floor rule for negative sums.
- Exit head `kv-ptr-adv` (`kv_on` bits 1|2|4|8) unchanged.
- Division: CUDA keeps the kit's shift-and-subtract `div_u64_nodiv` / `isqrt_*_nodiv` (no hardware divide); CPU and M1 use Rust integer `/` with equal results (O2).
- Checkpoint: a new `UORBFY04` block flag `ATTN` and one section (4 + 4·blocks + 2·params bytes, before the 8-byte checksum; 176,148 B for the four D = 512 blocks).

**Code:**
- `crates/uor-r4-native-vector/src/butterfly_attn.rs` (new): the CPU reference forward and backward, the prepared serving step, AdamW state, tests (O1, O3, the forced tie, the negative-sum floor).
- `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs`: the `ATTN` flag and section, the attention in the reference, BPTT, AdamW and fast paths; `step_attn_picks` for the pick statistics.
- Kit copy `claude-485/butterfly-v4/` (from claude-457's): CUDA forward and backward in the fused and eval kernels; `ptx-scan` (O6, antigravity-7's Gate-1 rules in Rust); `replay-prompts`, `replay-digest`, `replay-live-ckpt`, `o5-roundtrip`, `attn-stats`; `train-int` flags `--attn-layers`, `--exit-head`, `--kv-trunk-grad`, `--max-steps`, `--smoke`, `--step-log`; the Bar-A spot-check votes fix.

**Runs (Wick's own RTX 4090, $0, no pod, D94):** the parity and O4/O6 runs, two 20-step profiles, then the smoke pair: A 16:30–18:21Z (6,551 s of training, ~5,000 tok/s), C 18:21–19:50Z (5,284 s, ~6,200 tok/s). Wick's GPU had no other process at launch.

## Measurements

### Parity (SHEET §3 oracles; all before the smoke pair, except O4's second run)

| Oracle | Result | Negative gate |
|---|---|---|
| O1, M1 fast path = CPU reference | pass (mid-stream BOS, ring wrap past 512, 4 heads, forced tie at the 8th pick) | tie rule reversed in the prepared path: fails ([o1-o3-negative-gates.md](stage1/evidence/o1-o3-negative-gates.md)) |
| O2, CUDA = CPU forward and backward | 80 cases, 0 diffs (loss, grad, state, weights, m, v, eval, read), D = 32 to 1,024, up to four attention layers, window wrap, picks into the previous window ([o2-finite-pass.log](stage1/evidence/o2-finite-pass.log)) | τ + 1 on the GPU: 16 cases with diffs ([o2-negative-tau-plus-1.log](stage1/evidence/o2-negative-tau-plus-1.log)) |
| O3, CPU gradient vs central finite differences | pass for `norm_a`, Wq, Wk, Wv, Wo, gq, gk, g, and the input; negative-sum floor case asserted | mean term dropped: 3 tests fail |
| O4, replay digest, live random checkpoint | Wick GPU = Wick CPU = M1: `fd63ef6e…`, 64 prompts, 35,968 positions, 16 prompts over 512 tokens ([wick-gpu](stage1/evidence/o4-pre-smoke-live-wick-gpu.json), [wick-cpu](stage1/evidence/o4-pre-smoke-live-wick-cpu.json), [m1-cpu](stage1/evidence/o4-pre-smoke-live-m1-cpu.json)) | — |
| O4, replay digest, A's step-1,000 checkpoint | Wick GPU = Wick CPU = M1: `5eaf85d7…`, the same 64 prompts and 35,968 positions; artifact `d27fd7ef…` ([wick-gpu](stage1/evidence/o4-a1000-wick-gpu.json), [wick-cpu](stage1/evidence/o4-a1000-wick-cpu.json), [m1-cpu](stage1/evidence/o4-a1000-m1-cpu.json)). The smoke result stands (rule 1). | — |
| O5, format | `f0` (`8b67ccef…`) and claude-468 `s5000` (`2770e0d0…`) round-trip byte-identical; the live attention checkpoint (`81bb3ac9…`) round-trips; every byte flip and the truncation are refused ([o5-roundtrip-tamper.json](stage1/evidence/o5-roundtrip-tamper.json)) | — |
| O6, PTX and SASS (`sm_89`) | 89,996 PTX code lines and 296,819 SASS lines: 0 float, 0 divide, 0 MMA, 0 HFMA2 aliases exempted; static shared memory 46,512 B (fused), 34,356 B (eval), 0 (AdamW), all ≤ 49,152 ([o6-ptx-sass-scan.json](stage1/evidence/o6-ptx-sass-scan.json)) | a one-line float kernel is flagged ([o6-negative-float-probe.json](stage1/evidence/o6-negative-float-probe.json)) |

### Smoke pair (D87, 1,000 steps, batch 64, seq 512, 32.8M tokens per arm)

Training loss (q15, per supervised token), from [smoke-A-steps.log](stage1/evidence/smoke-A-steps.log) and [smoke-C-steps.log](stage1/evidence/smoke-C-steps.log):

| Step | 1 | 100 | 200 | 300 | 500 | 700 | 900 | 1,000 |
|---|---|---|---|---|---|---|---|---|
| A | 1,907,019 | 681,578 | 560,075 | 455,641 | 343,215 | 304,012 | 284,124 | 302,954 |
| C | 1,907,019 | 686,107 | 561,477 | 459,075 | 347,291 | 307,568 | 289,384 | 308,401 |

| Rule (SHEET §4) | A | C | Result |
|---|---|---|---|
| 2. Step-1 loss equal | 1,907,019 | 1,907,019 | holds (also equal stage-0 evals and supervised counts every step) |
| 3. Mean steps 901–1,000 below mean steps 1–100 | 288,455 < 1,367,636 | 293,377 < 1,371,417 | holds for both |
| 3. No sentinel, no loss unchanged for 50 steps | 0, 0 | 0, 0 | holds |
| 3b. A's mean 901–1,000 ≤ C's × 1.02 | 288,455 | 299,244 (C × 1.02) | holds |
| 3b. A step after 100 above A's mean 1–100 | 0 steps | 0 steps | holds |
| 5. Held-out chat-v0-p2 at step 1,000 (micro-bpb) | 2,456,954 | 2,459,989 | reported |
| 5. Held-out E1_all at step 1,000 (micro-bpb) | 2,704,943 | 2,732,794 | reported |

The trainer's Bar-A CPU spot-check gave 0 diffs at stage 0 and at step 1,000 in both arms ([smoke-A-report.json](stage1/evidence/smoke-A-report.json), [smoke-C-report.json](stage1/evidence/smoke-C-report.json)).

### Attention at step 1,000 (rule 4)

- **g:** nonzero in all four layers, every entry (512/512 each). Ranges, Q12: layer 2 [−1,148, 1,253], 4 [−1,100, 1,166], 6 [−1,434, 1,316], 8 [−1,603, 1,930] (`attn_final` in [smoke-A-report.json](stage1/evidence/smoke-A-report.json)). Steps 1–10 Δg log: |Δg| = 1 in every layer from step 1.
- **QK-Norm gains:** gq 3,065–4,966, gk 3,247–5,475 across layers; none near the clamp.
- **Picks** on the 64 O4 prompts, CPU reference path ([attn-stats-a1000.json](stage1/evidence/attn-stats-a1000.json); untrained live checkpoint for comparison, [attn-stats-live-ckpt.json](stage1/evidence/attn-stats-live-ckpt.json)):

| Layer | mean support (picks with p > 0 per head-step), A s1000 | live init | picks ≥ 8 back, all picks (‰), A s1000 | live init | same, supported picks only (‰), A s1000 |
|---|---|---|---|---|---|
| 2 | 4.00 | 3.57 | 904 | 908 | 918 |
| 4 | 4.17 | 3.59 | 906 | 908 | 922 |
| 6 | 4.64 | 3.59 | 907 | 906 | 926 |
| 8 | 4.06 | 3.69 | 914 | 909 | 934 |

"≥ 8 back" is attention step minus picked step ≥ 8. 144,128 head-steps per layer.

### M1 decode (rule 6), prepared path, one core

| Checkpoint | Context | Decode tok/s (median of 5, 128 tokens) | Prefill | Replay diffs |
|---|---|---|---|---|
| A s1000 | 64 | 1,238 | 50 ms | 0 |
| A s1000 | **512** | **1,111** (bar ≥ 200: met) | 438 ms | 0 |
| A s1000 | 1,024 | 1,161 | 891 ms | 0 |
| A s1000, paired run | 512 | 903 | 493 ms | 0 |
| C s1000, paired run | 512 | 1,878 | 279 ms | 0 |
| live init (pre-smoke) | 64 / 512 / 1,024 | 1,258 / 1,168 / 1,155 | — | 0 |

Laptop (M1, one core) load average was 4–7 during these runs. The two "paired" rows ran back to back, so they compare A with C; the absolute numbers move with load. Files: [m1-bench-a1000-ctx*.json](stage1/evidence/), [m1-bench-c1000-ctx512-paired.json](stage1/evidence/m1-bench-c1000-ctx512-paired.json).

## Checks run at the head

- **[claude] Tests at the head:** `uor-r4-native-vector` with `--features butterfly-research`: 152 passed, 0 failed. The kit (`claude-485/butterfly-v4`): 42 passed, 0 failed, after one fix. The kit copy's gate0 test read `../gate0/passages.json`, which exists only in claude-457's folder, so it failed in the copy; it now reads claude-457's file.
- **[claude] The CUDA build used for the pair and for O4's second run** is the one O2, O6 and O4's first run passed on (Wick `target-cuda`, not rebuilt during the pair). The `attn-stats` command was added after the pair; it runs on the laptop CPU build only.
- **[claude] Wick GPU:** free before each launch (4 MiB used, no other process); only own PIDs run. Cost: $0, no pod (D94).
- **[claude] Nothing sealed or private was read or committed:** no `dev-test.*` file was opened; the O4 prompts (`D87` dev-tune ids) and every checkpoint stay on Wick and in laptop scratch.

## Skills used

- [claude] `native-space-cycle`: one integer state; the same operators train and serve; the replay digests on Wick GPU, Wick CPU and M1 are equal.
- [claude] L-007: every oracle had a negative gate that failed when broken before any smoke loss was read.
- [claude] Pre-registration: the SHEET's rules, predictions and stop rules were rated FIT (round 4) before the first GPU run.

## Still open

- [claude] **Stage 2 is not started.** It needs the owner's separate approval (ORDER). This unit stops after Stage 1.
- [claude] **What Stage 2 would have to show,** per the owner's directive: probe479 on the untouched pretrained trunk, `h_last` at "Assistant:" moving from `f0`'s 55.9% to ≥ 80–85% leave-one-wording-out. Nothing in this unit measures that.
- [claude] **Options the owner may weigh for Stage 2,** as [claude]'s reading only, none tested: a narrower projection (256 outputs) would remove the wasted half of Wq, Wk and Wv, but needs a new linear type; the pick-locality count above is the cheapest early sign of whether attention learns a read pattern in a longer pretrain.
- [claude] Checkpoints stay on Wick (`~/work/claude/c485/run-A`, `run-C`); none is committed.

## Plain summary

The owner asked for attention inside the model's trunk, built to the project's rules, and tested before any real training. It is built: four of the ten layers can now look back over the last 512 tokens and pick up to 8 of them. The arithmetic is integer only, and the GPU, the Wick CPU and the laptop give exactly the same answers, before and after training.

A 1,000-step practice run on English text trained cleanly, and the version with attention ended slightly better than the same model without it, by too little to mean anything yet. The laptop decodes about 1,100 tokens a second with attention, far above the 200 required, but about half as fast as without it. Whether attention helps the model answer questions is Stage 2, which needs the owner's approval.
