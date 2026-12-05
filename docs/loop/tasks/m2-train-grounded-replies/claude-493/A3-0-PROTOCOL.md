# claude-493 A3-0 protocol — segment keys and a TRAIN-fitted score scale, frozen before the scorer is built or run [claude]

This copies the A3-0 thresholds from `ORDER.md` (commit `32e143d8b`) and fixes the details the ORDER leaves open, marked **(fixed here)**. They were fixed knowing claude-490/491/492. I knew no number from segment keys or from any score scale other than the production one.

## Model, tokenizer, panels (as claude-492 A2-0)
- **Model:** Stage 2 `stage3.uorbfy04`, sha256 `c35f974e302c6fdd48e6b50aa72bb23814a589ae32fb1d11df55b835a18dba1a`. **Tokenizer:** `a9fb13f7…`. Both are sha-pinned in the binary.
- **Strict heldout:** S25 articles 1, 4, 5, `"{passage} What did {X} carry?"`, 24 elections, 12 order pairs.
- **Rephrased:** Codex's S58 `lexical_heldout32` DEV panel, articles 1, 4, 5, 6, `"{passage} Which item did {X} carry?"`, 32 elections, 16 order pairs.
- Both panels are asserted against the S58 `input_seal` line (sha256 `6bc60dcc…`).
- **TRAIN:** articles 0, 2, 3, 24 prompts. The first prompt is a warm-up and is unscored, so 23 are scored.
- **Not opened:** the S21 TEST and every blind M2 panel.
- **Stream order:** TRAIN, then strict, then rephrased, each in (article, reverse, swap, side) order.

## The read at the last prompt step L
- **Frames:** u_t = `KvStepCache.n[..64]` at step t.
- **Query:** exactly as A2-0. q = Φ(ā − m), where ā is the integer floor mean of frames L−11..L, and m is the running integer floor mean of the earlier prompts' ā, over all panels in stream order.
- **Entries:** the visible memory entries e with `entry_step` s_e > 0, in memory order. Entry e's writer step is w_e = s_e − 1, the step whose state wrote it (claude-491/492 convention).
- **Segment key, fixed here:** key_e = Φ(integer floor mean of frames lo_e..w_e).
  - lo_e = max(w_prev + 1, w_e − 7), where w_prev is the writer step of the previous visible entry in memory order. The cap is the last 8 frames.
  - For the first entry, w_prev is taken as −1.
  - The first entry whose writer step is at or after the passage start (step 4, the first passage token) uses lo_e = max(4, w_e − 7). Frames from before the passage are not included.
  - Segments are disjoint by construction. The run reports their length distribution. The memory writes an entry at most steps, so many segments are expected to be a single frame. That is a property of the model's own writer events, not a choice made here.
- **Candidates:** as A2-0. Entries with w_e < L − 11, so the key span ends before the query window starts.
- **Score:** z_e = `kv_score(Φq, key_e)`, the production score. `kv_top_k` then takes the top 8, ties to the lower entry.
- **Score scale, fixed here:** the top-8 scores are left-shifted by an integer k before `kv_sparsemax`, z' = z << k in i64, then cast to i32.
  - The grid, listed here in advance, is **k ∈ {0, 1, 2, …, 14}**. kv_score is bounded by |z| ≤ 2^16 (16 unit-quaternion blocks, shift 18), so z << 14 fits i32.
  - The binary asserts that no shifted score leaves the i32 range.
  - A left shift keeps order, so `kv_top_k`'s picks and rank 1 are unchanged; only the sparsemax weights sharpen.
  - k = 0 is the production read.
- **Fitting k on TRAIN only (fixed here):**
  - For each k in the grid, score the 23 TRAIN elections and count (a), gold first.
  - Pick the k with the most (a). Break ties by the smallest total sparsemax support summed over the 23 elections, then by the smallest k.
  - Because a left shift preserves order, (a) does not depend on k. So the rule reduces to: the smallest k that reaches the minimum total TRAIN support.
  - The chosen k* is printed before any heldout count is computed. It is then applied once to strict and rephrased. No heldout number is computed under any other k for the segment read.
- **Copy votes and head, production path (as A2-0):**
  - slots = `kv_head_slots(picks, p, cursor, mem, vocab_perm)`, with the model's own cursor and gate g at L.
  - r = `kv_combine(p, values)`, then x = x_trunk with `kv_residual_add(o_gain, r)`.
  - Then the final RMSNorm, the residual head projections, the coarse head mixed with the copy votes, and the fine head mixed in the winning cell, over admissible tokens.
  - Only step L is replaced. No parameter is trained in A3-0; g is the model's own.

## Measures, per scored election (as A2-0)
- **(a)** The gold value entry is rank 1 among the candidates.
- **(b)** The gold entry is in the picks with p > 0.
- **(c)** The mixed coarse argmax is the gold token's cell.
- **(d)** The greedy next token is the gold value BPE.
- **Also reported:** the cascade (a)→(b)→(c)→(d), the support width and the top weight p₁ under k*, and pairs right in both orders.

## Gates (copied from the ORDER)
- **PASS:** (a) ≥ 20/24 strict, **and** ≥ 22/32 rephrased, **and** ≥ 10/12 strict pairs with (a) in both orders, **and** (b) in ≥ 90 % of the (a)-passes. The 90 % applies on each panel, fixed here.
- **KILL:** (a) ≤ 16/24 strict, **or** ≤ 15/32 rephrased. Per the ORDER this stops the line, with no third key variant, and the finding goes to Stage 2.
- **Otherwise:** unresolved.

## Instrument gates (no result unless all pass)
1. The model and tokenizer shas match, and the model carries a KV read with a copy gate.
2. All 24 strict and 32 rephrased prompts match the S58 seal (`prefix_sha256` and target).
3. **Head parity:** for every prompt, the recomputed head with the model's own picks, p and cursor gives the same greedy token as `ButterflyV4Prepared::step_greedy` and `ButterflyV4Model::step`, and the same coarse cell as `ButterflyV4Model::step`.
4. **Control, reproducing claude-492 A2-0:** the A2-0 read is recomputed in the same binary at k = 0. That read uses the old 6-frame averaged keys over frames max(0, s_e − 6)..s_e − 1.
   - It must give (a) 15/24 strict and 6/32 rephrased.
   - It must match A2-0's committed `a20.jsonl` (sha256 pinned) row by row on a, b, c, d, gold rank and support for all 79 scored rows.

## Also printed (diagnostics, not gates)
- **D-native:** the model's own read.
- **D-two:** the two-value-entry election with segment keys.
- **D-old-k\*:** the A2-0 averaged keys under k*. This shows what the sharper scale alone does to (b) and (c).
- **TRAIN only:** the grid table (a, total support, b, c, d for every k).

## Compute and conduct
- Wick CPU only: `taskset` 4 cores, nice 10, `-j 4`, TMPDIR in the work dir. No GPU or CUDA.
- Before the run: read nvidia-smi and Stage 2's tok/s, and record any other GPU process without touching it. Read Stage 2's tok/s again after.
- The scorer is standalone under `claude-493/a30/`, built from the claude-492 `a20` harness. No file under `crates/` is edited.
- One run. Nothing is edited after it prints counts.
