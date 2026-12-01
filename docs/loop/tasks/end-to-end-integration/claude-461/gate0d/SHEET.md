# Pre-registration sheet: the Gate 0c `kv-ptr` file on `m2-fresh256` and on held-out multi-token and prose facts (`claude-461`)

Lab: claude. Date: 2026-11-30 (UTC). Order: [ORDER.md](../ORDER.md). Owner approval: "Yes, run it" (2026-11-30T18:22:33Z).

## 1. Why this run now

- Gate 0c ([claude-459](../../claude-459/REPORT.md)) trained `kv-ptr` from `f0` with an integer copy pointer.
  - It answered 59/64 held-out Pool B facts and 29/32 pairs.
  - `nokv` and `kv-ptr-ablated` answered 0/64.
  - Every Pool B value was one unseen token in one of 16 trained frames.
- Three gaps between that result and the M2 headline remain unmeasured:
  - **Values of several tokens.** The panel's values are two-word, multi-token values ("basalt loggia").
  - **The prompt and answer shape.** The panel states facts as separate user turns ("My current job is basalt loggia."), asks "What is my current job?", and accepts only the bare value with a full stop ("basalt loggia.").
  - **Frames never trained.**
- This run measures all three on the same three files, with nothing changed and no training.

## 2. Design

- **Files (unchanged, claude-459 run1 on Wick):**
  - `kv-ptr` is sha `672d5f37…1e1e`, pinned in `run.sh`.
  - `nokv` and `kv-ptr-ablated` are recorded in `inputs.sha256`.
- **Operator:** the prepared CPU path, which is the client's own. It decodes greedily to a natural EOS with a cap of 48 tokens.
  - Every scored sequence is replayed on the GPU (`--gpu`), and any token, read or gate diff stops the run.
  - The client (`uor-chat --butterfly-v4`) must return the same reply text and stop as the replay on every held-out row of all three files. On the panel, the same holds for every `kv-ptr` active-arm case.
- **`m2-fresh256` (`fresh256-replay`):**
  - The pinned files are `inputs.json` `1de2fc28…` and `labels.json` `3b5c5477…`, sha-checked at load.
  - The panel has 256 cases in 128 pairs, in five strata: length2, length4 and length8 (64 each), and update and reassert (32 each).
  - Each case is built as every context turn as a user message, then the question. This is claude-454's construction.
  - The panel stores each turn as bare tokens without the client's leading space. The loader checks that every turn round-trips one way or the other, and records the count of each form.
  - **Grader:** the panel's own `FrozenAnswers::accepts` on the reply text with one leading space stripped, plus a natural EOS.
  - **Arms (claude-454's):**
    - `active`: the context, then the question.
    - `no_memory`: the question alone.
    - `role_swapped`: this case's context with its pair mate's question.
  - **Bar (the M2 headline's):** `pairs_both_complete_distinct ≥ 52/128` and `complete ≥ 104/256`.
  - **Diagnostic, not the grader:** `value_in_reply`, meaning the accepted value without its full stop appears in the reply.
- **Held-out sets (`gate0d-data`, `data.json`):** 32 pairs each, 64 conversations, scored by the claude-459 `gate0b-replay` and the claude-459 client script with the split made a parameter.
  - **M:** one dictionary word of 2–7 tokens (238 value tokens in all), in the 16 trained frames. Example: "The password for the shed is pantoscope."
  - **W:** two such words, 4–11 tokens (476 in all), in the trained frames. Example: "… offscour vigilante."
  - **P:** the 64 Pool B words (single tokens never in training) in 8 new prose passages, with new questions and new reply frames. Example:
    - passage: "Last spring Jonah moved to a small town by the sea. The cottage stood at the far end of a lane called powder, …"
    - question: "What was the lane called?"
    - expected reply: "The lane was called powder."
  - **Checks, fail-closed:** no M, W or P value word is a Pool A word, no M or W word is a Pool B word, and no value occurs inside any frame text. All three hold: `held_out_word_intersection = 0`.
  - The dictionary is `/usr/share/dict/words`, as in Gate 0c. Its multi-token words are mostly rare ("tardily", "preloan"), which is high entropy by construction.
  - **Metrics:**
    - `fact_hits`: an exact reply through EOS.
    - `fact_pairs_both_exact`.
    - `value_copied`: the reply contains its own value and not the mate's. This is a diagnostic, not a grader.
    - `forced_fact_step`: teacher-forced to the first token where the pair's values differ. It reports the gate, the read's mass on the passage's value tokens, and whether the argmax is the expected token.
- **M1:** on the M1 laptop, from the same commit, built without CUDA: `butterfly-v4 fresh256-replay --unit claude-461 --ckpt kv-ptr.uorbfy04 --inputs inputs.json --labels labels.json --tokenizer tokenizer.json --out m1-kv-ptr-panel.json`. The run must report its `replay_digest` equal to Wick's `summary-panel.json` `.["kv-ptr"].digest`; the digest covers all three arms.

## 3. Budget

- Wick only, $0: the 4090, shared with another lab, is used for the GPU replay alone, at a few hundred MB.
- **Scale:** about 2,300 replayed replies plus 1,400 client calls.
  - Gate 0c's rate was 1,450 tok/s on one core.
  - Expected wall time is under 30 minutes.
- No pod, no training, no checkpoint change.

## 4. Predictions and decision rules (set before any reply is seen)

**Predictions (the lab's):**

| Measure | `kv-ptr` prediction | Why |
|---|---|---|
| panel `active` complete | ≤ 5/256 | never trained on bare-value answers or multi-turn user-only histories; values are multi-token |
| panel `active` `value_in_reply` | 0–60/256 | the pointer may still copy the first value token into a trained-looking frame |
| M `fact_hits` | 5–30/64 | the first value token copies as in Pool B; nothing trained the pointer to continue a span |
| W `fact_hits` | ≤ 10/64 | two spans, 4–11 tokens |
| P `value_copied` | 20–50/64 | single unseen tokens copy; the new frames are the risk |
| P `fact_hits` | ≤ 20/64 | frames never trained |
| `nokv`, `kv-ptr-ablated`, every measure | ≤ 3 | Gate 0c: 0/64 on unseen values |

**Decision rules:**

1. **Instrument first.** The run is read only if all of the following hold:
   - 0 GPU diffs;
   - client equals replay;
   - every panel turn round-trips;
   - the M1 digest equals Wick's.

   Anything else is an instrument failure, reported as such and never as a model result (L-007).
2. **Panel.** The M2 bar is met only if `kv-ptr` `active` reaches ≥ 52/128 pairs and ≥ 104/256 complete, with `no_memory` and `role_swapped` each below both thresholds.
   - If the bar is not met, the panel result is reported as a measurement of this checkpoint, not a closed mechanism (§4.1).
   - The failure is classified by `value_in_reply`:
     - high `value_in_reply` with low complete means a frame or format miss;
     - low on both means no copy.
3. **Multi-token copy (M):** `kv-ptr` `fact_hits ≥ 32/64` and ≥ max(`nokv`, `kv-ptr-ablated`) + 20 reads as "the pointer copies multi-token spans in trained frames". Fewer reads as not shown.
   - `forced_fact_step.argmax_is_expected` is reported beside it. It separates "the first differing token was copied" from "the span was completed".
4. **Two-word values (W):** the same thresholds as M.
5. **New frames (P):** `value_copied ≥ 32/64` and ≥ max(`nokv`, `kv-ptr-ablated`) + 20 reads as "the copy carries to new prose". Exact `fact_hits` is reported beside it.
6. **Controls.** Rules 3–5 already require a margin of 20 over the better control. On the panel, a `kv-ptr` number within 10 of either control is not credited to the pointer.

## 5. Rival explanations and falsifiers

- **R1: the pointer copies one token, then the trained head writes the frame.**
  - Under R1:
    - M and W fail after the first value token, which shows as truncated or mixed words;
    - `forced_fact_step` is high;
    - `value_copied` stays near `fact_hits`.
  - Falsified if M `fact_hits` ≥ 32/64.
  - Supported if M `fact_hits` < 32/64 and `forced_fact_step.argmax_is_expected` is at least 48/64 (the first differing token copies; the span does not).
- **R2: the read follows the passage, so after copying token *i* the next query matches the key of token *i*+1 (an induction-like pattern).**
  - Under R2, M is near Pool B's 59/64 and W is lower only by span length.
  - Supported only if M `fact_hits` ≥ 50/64 and W `fact_hits` ≥ 32/64. Falsified if M `fact_hits` < 32/64. From 32 to 49, neither R1 nor R2 is supported.- **R3: the copy needs a trained reply frame.**
  - Under R3, P `value_copied` falls well below Pool B's 59/64 and P exact is near 0.
  - Falsified if P `value_copied` ≥ 48/64.
- **R4: the panel miss is format, not memory.**
  - Under R4, panel `value_in_reply` is well above `complete`, and `role_swapped` and `no_memory` stay near 0.
  - Falsified if `value_in_reply` ≤ `complete` + 5.
- **The instrument rival:** a prompt built differently from the client's would show as client ≠ replay, and that stops the run (rule 1).
- **Abandon condition:** whatever the outcome, this unit stops after the report and proposes at most one next step to the owner. It runs no variant: a variant would retrain, which is outside the approval and inside the D94 freeze.

## 6. What each outcome unlocks

- **The panel bar met:** an M2 headline candidate. Report it and propose an independent re-score by another lab before any claim.
- **M or W pass but the panel fails:** the next step is the answer format, meaning bare-value replies to user-only histories. That needs training, so the owner must approve it.
- **M and W fail, with R1's signature:** the next step is span continuation, meaning the pointer trained on multi-token values. That also needs training and owner approval.
- **P fails while M passes:** frame dependence (R3). The next step is varied frames in training.

## 7. FIT rounds 1 and 2 and the fixes

Two fresh-context reviewers who did not write this unit read the sheet and the code at heads `e403c58fc` and `2e2ebe2de`.

- **Round 1** rated it FIT, provisionally, with no blocker. It had read the sheet, `run.sh`, `panel-client.sh` and the scorer's arm loop. Fixed at `2e2ebe2de`:
  - the M1 command and its digest comparison are now named (section 2);
  - rules 3 and 5 now take the better of the two controls;
  - R1 and R2 each have their own support condition, and 32–49 supports neither;
  - `run.sh` pins all three files;
  - both copy diagnostics match whole words only.
- **Round 2** rated its scope FIT with no blocker. It read `gate0d_data.rs`, the `gate0b.rs` diff, `score.sh` and the grader. Its findings:
  - `held_out_word_intersection = 0`, with 64 rows each for M, W and P, and value-token sums of 238, 476 and 64.
  - The pairs are well formed, and no M or W word is reused.
  - Client and replay order match.
  - The grader is an exact match after one leading space is stripped.
  - Fixed: `score.sh` now refuses an unknown or empty split.
  - Recorded for the REPORT: at word level the sets are disjoint from Pool A, but 12 M value tokens and 26 W value tokens are sub-word pieces that also occur in Pool A facts.

TEST FITNESS: FIT (non-author review, rounds 1 and 2, 2026-11-30)
