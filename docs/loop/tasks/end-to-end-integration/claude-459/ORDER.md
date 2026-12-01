# ORDER: end-to-end-integration, claude-459 (Gate 0c: integer pointer/copy readout on the merged `UORBFY04` read, high-entropy novel facts)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24. Follows [claude-458](../claude-458/REPORT.md), where Gate 0b failed.

## Owner approval

Casey (owner) gave this directive in the chat of the [claude] top session at about `2026-11-30T15:09Z`, titled "OWNER DIRECTIVE — GATE 0c (DIRECT INTEGER POINTER/COPY READOUT + HIGH-ENTROPY NOVEL-FACT TEST)". Verbatim in part:

- "I am authorizing **Gate 0c** on Wick ($0 rental, local RTX 4090 only) to fix both."
- "Extend the merged `KvRead` … with a **direct integer pointer/copy path** from the retrieved past token IDs into the output distribution"
- "`P_final(tok) = ((32768 - g_copy) * P_head(tok) + g_copy * P_copy(tok)) >> 15`"
- "Initialize `g_copy`'s bias nonzero (e.g., around `8192` Q15 ≈ `0.25`)"
- "Plant a key match to an **unseen** token ID with high `g_copy` and verify it emits that exact unseen token ID with 0 diffs across GPU and CPU. Verify finite-difference gradient sign checks pass for `wq`, `wk`, and `g_copy`."
- "**Pool A (Train):** Draw target fact values from **≥ 1,500 distinct single-token vocabulary words** (each word used as a target fact at most 1–2 times across ~1,500–2,000 training conversations)"
- "`kv-ptr` scores **≥ 32/64** exact held-out fact replies through natural EOS and **≥ 16/32** complete switched held-out pairs"
- "`nokv` stays strictly below `kv-ptr` by ≥ 20 replies"
- "`kv-ptr-ablated` (`g_copy = 0` at inference) drops back down to `nokv`'s level"
- "**0** GPU ↔ CPU ↔ M1 replay diffs on held-out eval replies."
- "If Gate 0c FAILS: **STOP immediately.** Do not run another variant."
- "If Gate 0c PASSES: Merge the PR, keep the D94 pod freeze until I review, and propose the single smallest next step"

The D94 freeze stays in force: no rented pod, no full-corpus run.

## Goal

The M2 headline: complete correct replies. Gate 0c asks whether a direct integer pointer from the read's picks into the output head lets a fine-tuned `f0` answer from the passage with words it was never taught to say.

## Work

The lab's readings are marked.

- **The pointer readout** (in `crates/uor-r4-native-vector`, CPU reference, and the claude-457 CUDA kernels):
  - The read keeps its causal key/query lookup: `kv_score`, top-8 and exact integer sparsemax `p_i` (Q15).
  - Each memory entry stores its token id. The id is the token whose embedding is the entry's value; its `(coarse, fine)` slot comes from the model's vocab permutation.
  - **Copy gate.** `g = clamp(b + round_shift(w · x), 0, 32768)` (Q15). It is a bounded integer dot product of a learned vector `w` with the trunk's final normalized state, plus a bias `b` starting at `8192`. The clamp is piecewise linear.
  - **Copy score per coarse cell and per slot.** `C_copy(c) = Σ p_i` over picks whose token is in cell `c`, and `F_copy(slot) = Σ p_i` over picks of that token.
  - **The lab's reading of `P_head`.** `f0` trains with the Hui–Belkin rescaled square loss, which regresses the 64 coarse and 64 fine scores toward one-hot. So the mixture is applied to those scores, at both levels:
    - coarse: `s'_c = ((32768 − g)·s_c + g·C_copy(c)) >> 15`;
    - fine, within the cell: `s'_f = ((32768 − g)·s_f + g·F_copy(slot)) >> 15`.
  - Training puts the same loss on `s'`. Its gradient reaches `g`, `w`, `b`, the picks' `p_i`, and through the sparsemax Jacobian `wq` and `wk`, with no `wv` in the path. Greedy decode reads `s'`. An unseen token picked by the read can therefore win its cell and its slot.
  - **Unchanged:** the read's existing residual (`o_gain · wv`) stays, starting at 256 Q12 as in Gate 0b. Only the pointer is new.
  - **Serialization:** `UORBFY04` serializes `w` and `b` losslessly behind a new header flag, and files without it read as before.
- **Pre-checks before any training:**
  - a planted key match to an unseen token emits exactly that token, CPU and GPU, with 0 diffs;
  - finite-difference gradient signs for `wq`, `wk`, `w` and `b`;
  - CUDA ↔ CPU parity of forward, loss and gradients;
  - the kernel audit: no float, exp, softmax or MMA; ≤ 48 KB static shared memory.
- **Data** (`gate0c-data`):
  - Pool A has at least 1,500 distinct single-token words as fact values, each used at most twice, over about 1,500–2,000 training conversations.
  - Pool B is 32 passages × 2 versions, with fact tokens disjoint from Pool A, checked by a fail-closed token check.
  - Every reply is a complete sentence ending in EOS.
  - **The lab's reading:** templates whose slot takes any word (a name, a code word, a label), so that 1,500+ values read as English.
- **Arms**, from `f0` on Wick with a matched budget: `kv-ptr`, `nokv`, and `kv-ptr-ablated` (the trained `kv-ptr` file with `w = 0` and `b = 0`, so `g = 0`).
- **Score:** as Gate 0b. Pool B is scored self-fed and greedy through the ordinary client to natural EOS, and the replay must agree with it. The report adds Pool A accuracy, `g` at fact steps against frame steps, and `fact_mass_q15` on both pools.

## Scope

- `crates/uor-r4-native-vector/src/{butterfly_kvread.rs,butterfly_rotor_v4.rs}`: the pointer, gate, mixture, backward and codec.
- `crates/uor-r4-integer` (`uor-chat --butterfly-v4`), only as far as it must read the new block.
- `docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src/**`: the kernels, the engine and the `gate0c-*` subcommands.
- `docs/loop/tasks/end-to-end-integration/claude-459/**`.
- `docs/research/notebook/m4-serving.md` (one row).

## Stop list

- Never rent a pod; never touch another session's GPU job or files.
- No training before the pre-checks pass and the sheet is rated FIT by a non-author.
- On FAIL, stop with no variant and report what the owner asked for. That includes the bottleneck: key addressing (`wq`/`wk`), `g_copy` gating, or the mixture loss.
- On PASS, merge, keep the freeze, and propose one next step.
