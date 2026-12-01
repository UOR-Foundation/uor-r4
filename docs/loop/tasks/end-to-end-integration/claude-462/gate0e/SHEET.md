# Pre-registration sheet: Gate 0d, `kv-ptr` retrained on multi-token values and varied frames (`claude-462`)

Lab: claude. Date: 2026-11-30 (UTC). Order: [ORDER.md](../ORDER.md). Owner approval: "Yes, run Gate 0d" (2026-11-30T19:27:56Z).

## 1. Why this run now

- **Gate 0c ([claude-459](../../claude-459/REPORT.md))** trained `kv-ptr` from `f0` with the integer copy pointer on one-token values in 16 frames. It answered 59/64 held-out Pool B facts; `nokv` and `kv-ptr-ablated` answered 0/64.
- **[claude-461](../../claude-461/REPORT.md)** scored that file, unchanged, on values and frames it was never shown:
  - M (multi-token words, trained frames): 0/64 exact. It copies the first token and closes the frame ("The password for the shed is p."); forced argmax 62/64.
  - W (two words): 0/64 exact.
  - P (Pool B words in new prose): 0/64 exact, 3/64 copied.
- Both misses match what the training never showed: spans longer than one token, and frames outside the 16. This run changes the **training data only** and asks whether the same pointer, trained on both, copies held-out spans in held-out prose.

## 2. Design

- **Data (`gate0d-train-data`, [`data.json`](data.json), byte-identical on regeneration):**
  - **Training split A:** 1,650 rows (825 orig/edit pairs), against Gate 0c's 1,652, so the step budget covers the same number of conversations.
    - Value kinds, one third each: single-token Gate 0c Pool A words (550 rows), multi-token dictionary words of 2–7 tokens (550 rows, 2,090 value tokens), two-word values of 4–12 tokens (550 rows, 4,127 value tokens).
    - Frames: the 16 Gate 0c templates (832 rows) and 16 new training prose passages ([`train-prose.json`](train-prose.json), 818 rows). Pair *k* uses frame *k* mod 32 and kind *k* mod 3, so every frame sees every kind.
  - **Held-out split Q:** 64 rows: 64 new multi-token words (2–6 tokens, 236 value tokens) in the 8 claude-461 held-out prose passages, with their own questions and reply frames. Example: "… a lane called alexanders …" → "The lane was called alexanders."
  - **Fail-closed checks, all 0:** no training value word is a held-out word (Gate 0c Pool B, claude-461 M, W and P words, Q words); no held-out word appears as a whole word in any training text; no training word is used twice; no training prose question or reply frame equals a held-out one.
  - **Recorded overlap:** 218 of Q's 236 value tokens are sub-word pieces that also occur in training values. Word-level disjointness holds; piece-level does not, and cannot for a 4,096-piece tokenizer. The `nokv` control trains on the same pieces, so a piece-memory effect shows up in `nokv` too.
- **Training:** the claude-459 recipe, unchanged:
  - `gate0b-train --steps 2000 --batch 32 --lr-q8 8192 --sft-eos-shift 2 --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256`, from `f0` (sha `8b67ccef…a90f`, pinned in `run.sh`).
  - Arms `kv-ptr` (with the copy pointer) and `nokv`. The two must share a batch order (`batch_order_sha256`), checked in `run.sh`.
  - `kv-ptr-ablated` is `gate0b-ablate --target copy` on the trained `kv-ptr` (gate `g` = 0).
  - No operator, trainer or recipe change.
- **Held-out sets, scored for all three files:**
  - **S:** Gate 0c Pool B (claude-459 `data.json`, split B), unchanged. The regression check.
  - **M, W, P:** claude-461 `data.json`, unchanged. Each is a before/after comparison with the claude-459 file.
  - **Q:** this unit's file.
- **Operator:** the prepared CPU path, the client's own: greedy to a natural EOS, cap 48.
  - Every scored sequence is replayed on the GPU (`--gpu`); any token, read or gate diff stops the run.
  - The client (`uor-chat --butterfly-v4`, [`score.sh`](score.sh)) must return the same reply text and stop as the replay on every row of every set and file, and the same counts.
  - Each set must be 64 turns. The ablated file's gate must be 0 on every set.
- **Metrics (`gate0b-replay`):** `fact_hits` (exact reply through EOS), `fact_pairs_both_exact`, `value_copied` (the reply contains its own value and not the mate's, whole words), `partner_hits`, the mean gate, the read's mass on the value at the first differing step, and `forced_fact_step.argmax_is_expected`.
- **M1:** on the M1 laptop, from the same commit, built without CUDA: `butterfly-v4 gate0b-replay --unit claude-462 --split Q --ckpt kv-ptr.uorbfy04 --data claude-462/gate0e/data.json --tokenizer tokenizer.json --out m1-kv-ptr-Q.json`, and the same for split M on the claude-461 file. Each `replay_digest` must equal the Wick `summary.json` digest for `kv-ptr` on that set.
- **Diagnostic, not graded:** the first 512 training conversations of split A, CPU, after the verdict.

## 3. Budget

- Wick only, $0: the shared 4090. No pod (D94).
- **Training:** Gate 0c took 3,122 s per arm. The prose rows are longer, so 60–80 minutes per arm is expected; about 2.5 hours for both.
- **Scoring:** 15 set-file combinations of 64 conversations, replayed and run through the client; under 40 minutes at Gate 0c's 1,450 tok/s.
- A completion watcher is armed on the run; GPU memory is read before and after.

## 4. Predictions and decision rules (set before any reply is seen)

**Predictions (the lab's):**

| Measure | `kv-ptr` prediction | Why |
|---|---|---|
| M exact | 10–45/64 | the pointer now sees span targets; whether its read advances token by token is the open question |
| W exact | 5–35/64 | two spans, longer |
| P copied | 20–55/64 | the read is the same; varied frames remove the trained-frame cue |
| P exact | 5–40/64 | P's reply frames were never trained |
| Q copied | 10–45/64 | both gaps at once |
| Q exact | 0–30/64 | |
| S exact | 45–62/64 | Gate 0c was 59; a third of the budget is still single tokens |
| `nokv`, `kv-ptr-ablated`, M, W, P, Q | ≤ 5 each | unseen values; Gate 0c and claude-461 controls were 0 |

**Decision rules:**

1. **Instrument first.** The run is read only if: batch orders are equal; `kv-ptr` has a copy pointer; 0 GPU diffs; client equals replay on every row; every set is 64 turns; the ablated gate is 0; and both M1 digests equal Wick's. Anything else is an instrument failure, reported as such and never as a model result (L-007).
2. **Spans in trained frames (M):** `kv-ptr` exact ≥ 32/64 and ≥ `nokv` + 20.
3. **Two-word spans (W):** the same thresholds as M.
4. **New prose (P):** `kv-ptr` `value_copied` ≥ 32/64 and ≥ `nokv` + 20. Exact is reported beside it.
5. **Spans in new prose (Q):** `kv-ptr` `value_copied` ≥ 32/64 and ≥ `nokv` + 20. Exact is reported beside it.
6. **No regression (S):** `kv-ptr` exact ≥ 48/64.
7. **The pointer carries it:** `kv-ptr-ablated` ≤ `nokv` + 5 on M (exact, `fact_hits`) and on Q (`value_copied`).
8. **Verdict:** PASS only if rules 1–7 all hold. Every rule's number is reported whatever the verdict; a FAIL names the rules that missed.

## 5. Rival explanations and falsifiers

- **R1: the pointer still copies one token, then the head writes the frame.** Training on spans did not teach the read to advance.
  - Supported if M exact < 32 while `forced_fact_step.argmax_is_expected` on M stays ≥ 48/64 and the replies show first-token truncation, as in claude-461.
  - Falsified if M exact ≥ 32.
- **R2: the gain is piece memory in the head, not copy.** The training values' sub-word pieces (218 of 236 Q tokens) are learned as continuations.
  - Under R2, `nokv` also gains on M, W and Q, and `kv-ptr-ablated` keeps part of `kv-ptr`'s score.
  - Falsified if rules 2 and 7 both hold (a 20-point margin over `nokv` and an ablated file at `nokv`'s level).
- **R3: the copy still needs a trained reply frame.** Under R3, P and Q `value_copied` stay low while M passes.
  - Falsified if P `value_copied` ≥ 32 and Q `value_copied` ≥ 32.
- **R4: mixing span and prose training costs the single-token copy.** Falsified if S exact ≥ 48.
- **The instrument rival:** a prompt or a decode path that differs between client and replay shows as client ≠ replay, which stops the run (rule 1).
- **Abandon condition:** whatever the outcome, this unit stops after the report and proposes at most one next step to the owner. It runs no variant: no second recipe, no data change, no extra steps.

## 6. What each outcome unlocks

- **PASS:** the pointer copies held-out multi-token spans in held-out prose. The next step is the answer format of the M2 panel (bare-value replies to user-only histories) and the client's consecutive-user-turn refusal found in claude-461, proposed to the owner.
- **M and W pass, P or Q fail:** frame dependence remains (R3). The next step is a wider frame set, proposed to the owner.
- **M fails with R1's signature:** span continuation needs a mechanism, not data. The next step is a read that advances along the passage after a copied token (a geometric position step), proposed to the owner as a design unit, not a run.
- **R2 supported:** the gain is not copy. Reported as such; no next run on this line without a design change.
- **S regresses:** reported; the mix ratio is a configuration, not a closed mechanism (§4.1).

## 7. FIT and the fixes

A fresh-context reviewer who did not write this unit read the sheet, `run.sh`, `score.sh` and the data file at head `740176f34`, and rated it **FIT** with no blocker.

- **Its own leak check:** the 320 held-out value words (claude-459 B, claude-461 M, W and P, Q) against every string of the 1,650 training rows, as whole words: empty intersection. The recorded overlap fields agree.
- **Fixed after the review:**
  - `run.sh` now exits 9 if a replay report lacks `fact_hits`, `value_copied` or `fact_turns`, so a missing field cannot read as a model FAIL (L-007);
  - rule 7 now names its metric on each set;
  - `inputs.sha256` now records `run.sh`, `score.sh` and both binaries.
- **Recorded, not changed:** the M1 digest is checked after the run, so the script's verdict is `PASS_PENDING_M1`; a failure in the post-verdict Pool A diagnostic leaves `reports.sha256` unwritten, to be hashed by hand.

TEST FITNESS: FIT (non-author review, 2026-11-30)
