# claude-494 H0 protocol — a confident copy vote picks the coarse cell, zero training, frozen before the scorer is built or run [claude]

This copies the H0 thresholds from `ORDER.md` (commit `3caf3a49f`) and fixes what the ORDER leaves open, marked **(fixed here)**.

**Release.** The ORDER is marked DRAFT, "do not run until it is ranked and Casey agrees". The coordinator session ranked it and released H0 to this machine at 12:31Z on 5 Dec 2026, under Casey's 12:19–12:24Z messages that the coordinator makes the program's calls. H0 is CPU only with zero training. H1 (GPU training) is not released by this.

## Model, tokenizer, panels (as claude-492 and claude-493)
- **Model:** Stage 2 `stage3.uorbfy04`, sha256 `c35f974e302c6fdd48e6b50aa72bb23814a589ae32fb1d11df55b835a18dba1a`.
- **Tokenizer:** `a9fb13f7…`.
- **Panels:** strict heldout 24 and Codex's `lexical_heldout32` DEV panel, both asserted against the S58 seal line (`6bc60dcc…`).
- **TRAIN:** articles 0, 2, 3, which stay in the stream only for the running query mean.
- **Not opened:** the S21 TEST and every blind M2 panel.
- **Stream order:** as claude-492.

## The election set (fixed here)
- **The claude-493 D-old-k\* set.** The read is the claude-492 A2-0 read:
  - query Φ(ā − m) over the 12 frames ending at L;
  - keys Φ(mean of frames max(0, s_e − 6)..s_e − 1);
  - candidates with s_e − 1 < L − 11.
- Its top-8 scores are left-shifted by **k\* = 8**, the scale claude-493 fitted on TRAIN, before `kv_sparsemax`.
- **The set is the strict and rephrased elections where the gold value entry is rank 1.** claude-493 measured 15 strict + 6 rephrased = **21**.

## The rule (kappa = 0, tau fixed now)
- **Confidence:** c = p₁, the top sparsemax weight of the read, in Q15.
- **Threshold:** tau = ⌊0.9 × 32768⌋ = **29491**. With kappa = 0 the gate is today's g, and the rule reads c directly, as the ORDER's H0 states.
- **If c ≥ tau, the coarse cell is forced** to the top pick's token cell, `vocab_perm[mem.tokens[top pick]] / HIER_FINE`. That is the head's own fixed token-to-cell table, the same one `kv_head_slots` uses.
- **If c < tau,** today's mixed coarse argmax is used unchanged.
- **The fine choice inside the chosen cell is today's**, unchanged: `CopyVotes::mix_fine` over admissible tokens.
- The copy votes are `kv_head_slots(picks, p, cursor, …)` with the model's own cursor and gate. When the cursor is non-empty, production votes the cursor's entries and not the picks; that is kept.
- **The residual read** is `kv_combine` over the picks, then `kv_residual_add`, unchanged.
- **Where the code lives.** The rule is applied in the standalone harness's head recompute, which instrument gate 3 ties to production. No file under `crates/` is edited, and none needs to be: the cell table (`vocab_perm`, `vocab_inv`), the coarse centroids, the readout embeddings, the head projections and `CopyVotes` are all public.

## Measures, per election in the set
- **(c):** the chosen coarse cell is the gold token's cell.
- **(d):** the greedy next token is the gold value BPE.
- **Where each loss goes (fixed here):**
  - **gate:** the rule did not fire (c < tau) and today's mix chose another cell;
  - **cell table:** the rule fired but the top pick's cell is not the gold cell;
  - **value path:** the cell is right, but the copy votes in that cell put no weight on the gold slot (for example, a non-empty cursor voting elsewhere);
  - **fine head:** the cell is right and the gold slot has a positive copy vote, but the fine head's mixed score picks another token.

## Gates (copied from the ORDER)
- **PASS:** (d) ≥ 15/21, **and** the no-source control fires ≤ 2/24.
- **KILL:** (d) ≤ 6/21. The coarse cell is then not the only head failure; stop and write the pivot.
- **Otherwise:** unresolved.

## No-source control (fixed here)
- It uses the same 24 strict prompts, with both value entries (the gold and the exchanged entry) removed from the memory the read sees. Concretely, they are dropped from the candidate list before `kv_top_k`. They also cannot be picked, so neither can reach the copy votes or the residual through the picks.
- Everything else is as above: the A2-0 keys, k\* = 8, the rule, the model's own cursor and gate.
- **Reported:**
  - how many of the 24 elections fire the rule;
  - for each firing, what it would copy (the top pick's token id and its decoded text, and its step offset from L);
  - the greedy token with and without the rule.

## Ordinary-text diagnostic (not a gate)
- **Texts:** Codex S44's four ordinary held-out sentences (`ORDINARY_HELDOUT` in `ncq-001s/s44/src/main.rs` at main `8c628d3c8`):
  1. "The river flowed beneath the ancient bridge"
  2. "Soft rain settled across the distant valley"
  3. "Quiet footsteps echoed along the empty corridor"
  4. "Bright stars appeared above the mountain ridge"
- **Encoding:** each is tokenized raw with no dialogue wrapper, as S44 does. The step that predicts the last token is the read step L = len − 2.
- **The read at L:**
  - the query is Φ of the mean of frames max(0, L − 11)..L, minus the final running mean m of the panel stream;
  - the candidates are every visible entry with writer step < L, with no window exclusion, since these texts are shorter than 12 frames;
  - the scores are k\* = 8, then the rule.
- **Reported:** how often the rule fires, the token it copies, and whether the greedy token changes from the native model's or matches the true last token.

## Instrument gates (no result unless all pass)
1. The model and tokenizer shas match, and the model has a KV read with a copy gate.
2. The S58 seal matches, 24 strict + 32 rephrased.
3. **Head parity:** with the model's own picks, p and cursor, and the rule off, the recomputed head gives `step_greedy`'s token and `model.step`'s greedy token and coarse cell on all 80 prompts.
4. **claude-493 reproduction:** the D-old-k\* read gives gold first in 15 strict + 6 rephrased = 21 elections, with all weight on gold (support 1, p₁ = 32768) in 20 of them. With the rule off, (c) and (d) must be 0/21, matching claude-493.

## Compute and conduct
- Wick CPU only: `taskset` 4 cores, nice 10, `-j 4`, TMPDIR in the work dir. No GPU or CUDA.
- Read nvidia-smi and Stage 2's tok/s before and after, and record any other GPU process without touching it.
- The scorer is standalone under `claude-494/h0/`, built from claude-493 `a30`.
- One run. Nothing is edited after it prints counts.
