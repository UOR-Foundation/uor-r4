# ORDER: end-to-end-integration, claude-485 (Stage 1 of Path A: causal multi-head integer sparsemax self-attention inside the `UORBFY04` trunk; architecture, kernels, parity and smoke test only)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. Follows [claude-484](../claude-484/REPORT.md) and [claude-486](../claude-486/REPORT.md).

## Owner approval

Casey (owner) sent this in the [claude] top session's chat at `2026-12-04T14:37:32Z` (transcript timestamp), as the second of two pasted directives, with "first … then" around them. The first (fix `main`'s build) merged as claude-486 (#4476, `96e5d8619`). The second, quoted verbatim:

> OWNER DIRECTIVE — Pause `f0` fine-tuning; Stage 1 of Path A: Multi-layer integer sparsemax attention inside the `UORBFY04` trunk (`claude-485`, $0 on Wick)
> Five blind panels (`51`, `15`, `22`, `7`, `21`) plus `claude-479` (`h_last = 55.9%` chance at `"Assistant:"` vs. `81.6%` over the question tokens) show that a no-attention `f0` trunk with a single exit `KvRead` cannot reliably generalize zero-shot across unseen paraphrases. All further synthetic-mix fine-tuning (`v2`/`v3`/`v4`/LR sweeps) and blind panels on `f0`/`fa` are paused.
> We are moving to Path A: putting D94-compliant causal multi-head integer sparsemax self-attention inside the trunk layers (not just one copy read at the exit), while keeping the advancing pointer-copy head at the exit.
> Hard constraints (unchanged):
> * 100% CHARTER + D94 compliant: bounded integer dot products + top-`K` + exact integer `sparsemax` only; zero floats, zero softmax/exp/sigmoid/tanh/GELU, zero float/div/MMA in PTX.
> * One unified native integer train/serve state with 0-diff GPU ↔ CPU ↔ M1 replay and backward parity.
> * $0 rented GPU (Wick local 4090 only).
> Stage 1 scope (`claude-485` — architecture, CUDA/CPU kernels, parity, and smoke test ONLY; no full `D87` pretraining yet):
> 1. Wait for `main` build fix (or base cleanly once `uor-r4-integer` / `uor-chat` compiles on `main`).
> 2. In-trunk integer sparsemax attention: Reuse the proven `butterfly_kvread.rs` / `butterfly_kernels_v4.cu` integer primitives (`kv_score`, `kv_top_k`, `kv_sparsemax`, `kv_combine`, `kv_residual_add`) to add causal multi-head integer sparsemax self-attention (e.g., 4 heads × 64-dim = 256-dim, with integer QK-Norm via `rmsnorm_forward_fast_q15` / `rmsnorm_backward_fast_q15` on `q` and `k` before scoring so key-norm drift is impossible by construction) inside the trunk layers (propose exact placement—e.g., layers 2–5 or all 6 layers—in the SHEET before coding). Keep the advancing `kv-ptr-adv` copy head at the exit.
> 3. Parity & speed gate:
>    * Verify 0-diff GPU ↔ CPU ↔ M1 forward replay across all attention layers and the exit copy head, plus CUDA backward parity against CPU finite/reference gradients.
>    * Run a short smoke pretrain on `D87` on Wick (~500–1,000 steps) to confirm clean loss descent, 0 PTX float/div/MMA, and measure M1 laptop CPU decode tok/s (target: comfortably above 200+ tok/s).
> 4. Stop after Stage 1 and report the architecture spec, parity results, smoke loss curve, and M1 tok/s.
> What happens next (Stage 2, separate approval after Stage 1 passes): Pretrain this trunk on `D87` English on Wick ($0) and run `probe479` on the untouched pretrained checkpoint—we will only move to M2 fine-tuning and a blind panel once untouched pretrained `h_last` at `"Assistant:"` jumps from `f0`'s `55.9%` (chance) to ≥ 80–85%+ leave-one-wording-out.

[claude]'s reading:
- Step 1 is met: `main` at `96e5d8619` checks and tests `uor-r4-integer` (all serving features), `uor-r4-tokenizer` and the claude-457 `butterfly-v4` kit with no borrowed commit (claude-486).
- "All 6 layers" in the directive is an example; the trained `UORBFY04` trunk has 10 layers (kit `main.rs` defaults: `--dim 512 --layers 10`). The SHEET proposes the placement against 10.
- "Zero float/div … in PTX" is read as no hardware divide instruction in the compiled kernels; integer division done by shift-and-subtract (`div_u64_nodiv`, already used by the kit's RMSNorm and sparsemax tau) is allowed, as it was for every `UORBFY04` kernel so far. The SHEET states this and the PTX scan checks it.
- Stage 1 trains only the ~500–1,000-step smoke run. No probe479, no M2 fine-tuning and no blind panel.

## What [claude] checked before this ORDER

- The trunk today (kit `claude-457/butterfly-v4`, `butterfly_kernels_v4.cu:2009-2135`): per token and layer, RMSNorm, an 8-tap causal shift-mix, a gated S³ quaternion carry, ReGLU ×4 and a multi-head product-key read. It is a token-sequential recurrence with no cross-token attention. The exit `KvRead` (flags `kv_on`, `kv-ptr-adv` = bit 4) reads the final trunk state; its value is the current token's embedding row.
- The integer primitives exist on CPU (`crates/uor-r4-native-vector/src/butterfly_kvread.rs:25-110`) and as device functions in the fused kernel (`block_kv_read_forward` 1431, `block_kv_read_backward` 1680). `rmsnorm_forward_fast_q15` / `rmsnorm_backward_fast_q15` are in `butterfly_rotor_v3.rs:60,86`.
- Baseline laptop decode for `kv-ptr-adv`: 1,526 tok/s on one M1 core (claude-467).
- Unit number: claude-485 had no folder, branch, PR or Wick folder.

## Work

1. SHEET: placement, Q/K/V sources, causal rule, window, checkpoint section, backward plan, parity oracles, smoke recipe, falsifiers; a non-author FIT before any GPU run.
2. CPU reference (forward, backward) in `crates/uor-r4-native-vector`, sharing the existing `kv_*` primitives; `UORBFY04` block flag and section; prepared M1 decode path.
3. CUDA forward and backward inside the kit's fused kernel; PTX scan for float, hardware divide and MMA.
4. Parity: GPU ↔ CPU ↔ M1 forward replay bit-identical; CUDA backward equal to the CPU reference gradient; CPU gradient checked against finite differences.
5. Smoke pretrain on `D87` on Wick (≤ 1,000 steps), loss curve; M1 decode tok/s.
6. REPORT; PR; fresh review; queue; verify on fresh `main`. Stop.

## Native-space contract (D85)

One integer state: the new attention keys, values and per-layer parameters are i32/i16 in the same scales as the trunk (Q15 activations, Q12 gains), serialized losslessly in `UORBFY04`. Training and serving use the same integer operators. Oracle: replay digests equal on GPU, Wick CPU and M1 for the same checkpoint and prompts.

## Scope

- `crates/uor-r4-native-vector/src/` (new attention module; `butterfly_rotor_v4.rs` flag, section, step paths)
- `crates/uor-r4-integer/src/butterfly_v4_chat.rs` only if the serving path needs it
- `docs/loop/tasks/end-to-end-integration/claude-485/**` (ORDER, SHEET, REPORT, evidence, the kit copy with the CUDA changes)

Cost: $0 (Wick's own 4090; no rented pod, per D94).
