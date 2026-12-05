# claude-492 A2-0 protocol — frozen before the harness is built or run [claude]

This copies the A2-0 thresholds from `ORDER.md` (commit `71959aab9`) and fixes the details the ORDER leaves open. Those details are marked **(fixed here)**. They were fixed knowing claude-490 and claude-491. I knew no number from this read at the assistant end, and no number on the rephrased panel under any averaged read.

## Model, tokenizer, panels
- **Model:** Stage 2 (claude-488) `stage3.uorbfy04`, sha256 `c35f974e302c6fdd48e6b50aa72bb23814a589ae32fb1d11df55b835a18dba1a` (s150, gstep 4566). Its exit head is `kv-ptr-adv`: one KV read, copy pointer, advancing copy.
- **Tokenizer** `a9fb13f7…`. Both files are sha-pinned in the binary.
- **Strict heldout:** S25 articles 1, 4, 5. Prompt `"{passage} What did {X} carry?"` with the `literal_roles_v2` assistant prefix: 3 articles × reverse × swap × side = 24 elections, 12 order pairs (article, swap, side).
- **Rephrased (lexical heldout 32), fixed here:** Codex's S58 `identity_panel(rephrase = true)`. It covers articles 1, 4, 5, 6 with the same passages and the question `"{passage} Which item did {X} carry?"`, giving 32 elections and 16 order pairs. Gold is the asked actor's value BPE.
  - Provenance: Codex S58, `docs/loop/tasks/end-to-end-integration/ncq-001s/s58/src/main.rs` at `84cad9f65` (unchanged at `26ca7d118`).
  - Codex's own docs mark it a DEV panel, not sealed. S58 and S59 report results on it, and their seal flag covers only the S21 TEST.
  - Wording difference from strict: "Which item did" in place of "What did". The passage template is the same, and article 6 is added.
  - The S58 `input_seal` record (first line of S58 `native-once.jsonl`, line sha256 `6bc60dcc60e185e258d0030d2ee4213b517e18d997fe3a43df7840d36704e22e`) seals every prompt's `prefix_sha256` (sha256 of the u16 LE token ids) and target. The binary asserts all 24 strict and 32 lexical prompts match that seal.
  - These S25 identities were used in earlier research (Codex S58/S59, claude-490/491). Neither panel is a pristine blind panel.
- **Not opened:** the S21 TEST and every blind M2 panel.
- **Stream order (fixed here):** TRAIN articles 0, 2, 3 (24 prompts, mean warm-up and reported only), then strict, then lexical. Within each panel the order is (article, reverse, swap, side). The first prompt is unscored.

## The read, at the assistant end, the last prompt step `L` (fixed here)
- **Frames** u_t = `KvStepCache.n[..64]` at step t, as in claude-490/491.
- **Query:** Φ(ā_q − m), where ā_q is the integer floor mean of the 12 frames t ∈ [L − 11, L], the 12 frames ending at the read step, as a served read would see them. m is the running integer floor mean of the earlier prompts' ā_q in stream order.
- **Keys:** for each visible memory entry e with value step s_e (`entry_step`), key_e = Φ(integer floor mean of frames t ∈ [max(0, s_e − 6), s_e − 1]), the 6 frames ending at the writer step. Keys are not centred.
- **Candidates:** visible entries whose key span ends before the query window starts: s_e − 1 < L − 11. This is the A1b self-pair exclusion: a frame matched against itself says nothing. It tests position equality and supplies no position.
- **Score:** z_e = `kv_score(Φq, Φk_e)`, the production integer score (exact i64 sum, rounded right shift by 18, clamped to i32). Then `kv_top_k` (top 8, ties to the lower entry), then `kv_sparsemax` (exact integer, Q15). No softmax, no matmul, no parameter, no gold index.
- **Copy votes, production path:** slots = `kv_head_slots(picks, p, cursor, mem, vocab_perm)`. The cursor is the model's own advancing-copy cursor at step L, which production uses when it is not empty. The gate g is the model's own gate at L. The run reports how many elections have a non-empty cursor.
- **Residual and head, production path:** r = `kv_combine(p, values of picks)`, x = x_trunk with `kv_residual_add(o_gain, r)`, then the final RMSNorm, the residual head projections, the 64-cell coarse head mixed with the copy votes and the 64-slot fine head in the winning cell mixed likewise, over admissible tokens.
  - Only step L is replaced. The read sits after the trunk, and its residual feeds only that step's head, so every earlier step and the trunk state at L are unchanged.
  - The only state not replaced is the cursor, which comes from the native read's previous votes.

## Measures, per scored election
- **(a)** Gold source entry (the entry at the gold value step) is rank 1 among the candidates by z, under `kv_top_k`'s tie rule.
- **(b)** Gold entry is among the picks with p > 0 after `kv_sparsemax`.
- **(c)** The mixed coarse argmax is the gold value token's cell.
- **(d)** The greedy next token is the gold value BPE.

## Gates (copied from the ORDER)
- **PASS:** (a) ≥ 20/24 on strict **and** ≥ 22/32 on lexical, **and** (a) in both orders for ≥ 10/12 strict pairs.
- **KILL:** (a) ≤ 16/24 on strict, **or** ≤ 15/32 on lexical. The read does not carry to other wording. Write the pivot (L-008).
- Otherwise: unresolved.
- **Diagnostic that decides A2-1 (no threshold):** among (a)-passes, how many fail (b); among (b)-passes, how many fail (c); among (c)-passes, how many fail (d). This is reported per panel, negatives first.

## Instrument gates (no result unless all pass)
1. Model and tokenizer shas match; the model carries a KV read with a copy gate.
2. All 24 strict and 32 lexical prompt prefixes and targets match the S58 seal.
3. **Head parity:** for every prompt, the harness's production-path head recomputed with the model's **own** picks, p and cursor at step L must give the same greedy token that `ButterflyV4Prepared::step_greedy` returned at L, and the same mixed coarse cell as `ButterflyV4Model::step`.

## Also printed (diagnostics, not gates)
- **D-native:** (a)–(d) for the model's own read at L.
- **D-two:** the claude-491 R3 two-entry election at this window.
- **D-q:** R3 with the window ending at `?` (strict only, where the template places it).
- **D-all:** (a) with no candidate exclusion.
- Also: per-election candidate count, gold rank, support size, gate g, and the cursor flag.

## Compute and conduct
Wick CPU only, `taskset` 4 cores, nice 10, `-j 4`, TMPDIR in the work dir. No GPU or CUDA. First check that Stage 2 has no probe running, and read its tok/s before and after. The harness is standalone under `claude-492/a20/` and edits no production file. One run; the binary is not edited after it prints counts.
