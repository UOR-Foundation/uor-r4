# claude-514 order — ceiling probe: a read keyed on pooled sentences, frozen trunk (M2, CPU, $0) [claude]

M2, #2030. Headline: **blind complete correct replies, 21/128 (claude-484), bar 52/128.** This unit moves no headline; it is the first gate of a trained in-context read and decides whether that read is built. Parents: `docs/program/TRUNK-PLAN.md` "P2 result" (computed addresses for told facts closed, claude-512/513), claude-499 (bet 3, closed "on information at the native positions": a closed configuration, not a closed mechanism). Assignment: the coordinator (not the owner) gave this unit to the chief architect on 6 Dec with four conditions: carry the no-source dialog kind and the claude-511 gate label, train keys with no softmax, do not retrain the trunk, pre-register and red-team. Written before any code or data for it exists.

## Why this is not another variant (L-008)
Every told-fact read so far formed its query and its key from **one frame each**: the query at the assistant end, the key at the step before the value. The trunk is measured to carry about two tokens of context (TRUNK-SPEC E2). A single frame therefore cannot hold a name or an attribute word that sits three or more tokens away, and claude-499 showed that directly: even a full-rank map fit with local credit on those two frames reaches 67% on new identities and 13/24 strict.

The same record says where the information is. Averaged over the question, the frames give the asked slot on 82 to 92% of held-out wordings (claude-479, claude-488), against 56 to 62% at the assistant end. A parameter-free read on averaged frames scores 24/24 strict (claude-491 R3). It failed when served (claude-492, 15/24) for two reasons that are named in its report: the averaged keys of neighbouring positions share five of six frames, so neighbours tie with the gold entry; and the copy gate sat at 13%, so a right pick still lost to the head.

This unit tests the one configuration the record points at and no unit has run: **query and key pooled over whole sentences, with trained maps.** Sentences do not overlap, so two statements never share a frame.

## The read under test
- **Segments** are the sentences of the user's messages, cut at the full-stop token and at message ends. Boundaries are computed from token ids; no label, name position or typed field is used.
- **Query** = the integer mean of the normalised trunk frame `n` over the last sentence of the latest user message (the question).
- **Sentence key** = the integer mean of `n` over one stated sentence. One key per sentence.
- **Score of a sentence** = `q̃ · k̃` after a trained map on each side, of the same class as the model's own Wq and Wk (`ButterflyLinear`: shears and a diagonal). No softmax, no dense layer, no matrix product; the dot is the bounded in-context read dot of CHARTER 3.3.
- The read's job at this level is only **which statement answers the question**. Which position inside the statement holds the value is left to the existing single-frame read and the advancing cursor, and is not tested here.

## What runs (the claude-499 pattern: offline fit on frozen frames, float allowed for a probe under D37)
The claude-499 instrument (`claude-499/u`) is copied to this folder and given one new extraction: per prompt, the pooled query and the pooled key of every stated sentence. Its instrument gate is re-run first and must reproduce claude-499's U0 numbers; otherwise there is no result.
- Snapshot: the same `stage5` file claude-499 used (sha256 3b69df82…397b), so the two units differ only in positions. Reported beside it, not gated: `f0`.
- Data: claude-499's TRAIN and TRAIN-val exactly (256 and 64 identity pairs, names and values disjoint, four templates T0 to T3), same hashes. Two statements per prompt, so chance is 50%.
- Fits, by claude-499's fixed recipes (PROTOCOL copies them before the fit): the full-rank bilinear map as an upper bound and the butterfly-class map as the candidate. Also reported with no fit at all: the raw pooled dot (claude-491 R3's idea at sentence level).
- **Two held-out axes, both open, no sealed panel is read:**
  - new identities: fit on TRAIN, score TRAIN-val (2,048 prompts);
  - new wordings: fit on three templates of TRAIN, score the fourth on TRAIN-val identities, for each of the four templates (512 prompts each).
- Controls, same splits: names shuffled between the two statements (the map must fall to chance); labels shuffled in the fit.

## Gates (recorded now; n is large, so the bars are rates)
- **PASS:** butterfly-class map ≥ 90% on new identities, and ≥ 80% on **each** of the four held-out templates, and the shuffled-name control within 45 to 55%.
- **KILL:** butterfly-class map < 80% on new identities, or < 65% on any two held-out templates, or the shuffled-name control above 60%.
- **Between:** reported as unresolved with the per-template table; one decision review by the lab, no second probe variant.
- For reference, claude-499 at native positions on the same TRAIN-val: butterfly 1,347/2,048 (66%), bilinear 1,379 (67%).

## What each outcome does
- **PASS:** a build ORDER (claude-515) for the two-level read inside the model, trained with integer gradients on a frozen trunk: sentence score plus the existing fine score, an explicit margin label on the scores (the hinge of claude-499 U2, which was never run), key-norm control (claude-480), the claude-511 vote-once gate with its local label and the top score as gate input (claude-512 revision item 1), the no-source dialog kind (items 3 to 5). Its panel is the unread `strict-fresh-20261205c`, then one blind read.
- **KILL:** frozen frames do not carry the binding even pooled over the sentence. Then no read over this trunk's frames is left to try: reads over one frame (claude-499), averaged windows (491 to 493) and whole sentences (this unit) are all closed, and the computed addresses are closed. M2 waits on the trunk (plan units P0, P4, P7); the lab says so to the coordinator and the owner and orders no further read.

## Rival explanations, stated before the numbers
- The pooled map passes by memorising template word order, not by matching the name: the shuffled-name control and the held-out-template axis are there for this.
- It passes on two statements and would fail on five: not tested here; the build ORDER must carry a multi-statement set before any sealed read.
- The claude-499 data binds by **name** (two actors, one attribute). The base dialogs' other failure is binding by **attribute** in other words ("current residence"). This probe does not measure that. If it passes, the build ORDER's first gate repeats this probe on first-person attribute dialogs with held-out wordings.

## Scope
A copy of `claude-499/u` in this folder with the pooled extraction, PROTOCOL, evidence, REPORT. Wick CPU, 4 pinned cores, nice 10, at most 6 CPU-hours. No GPU, no pod, no sealed panel, no file under `crates/` edited, no binaries or data rows in git.

## Red-team revision (fresh context, 6 Dec; binding, overrides the text above where they differ)
Verdict of the review: proceed with listed edits. Two blockers and six should-fix items, all accepted.

**What the review found that changes the unit.** claude-492 already measured the two-statement case with averaged frames and no trained map ("D-two": 24/24 strict, 32/32 rephrased). The read failed only when it had to choose among **many** entries. And on the claude-499 data the asked name sits in exactly one statement, so a pass shows name matching, which the exact-repeat rule already does (claude-510), not the attribute binding the base dialogs fail on. A two-statement, name-keyed probe was close to settled before it ran. The probe therefore moves to the data where the open question lives.

1. **Data (replaces "Data" above).** The claude-477 `v2-noack` TRAIN dialog file (hash in the claude-512 REPORT): first-person and third-person told facts, one to three stated attributes per dialog, small-talk turns, questions in other words than the facts. An **election** is one reply: the candidates are every sentence of the user's messages before the question; gold is the sentence that holds the reply's value (the longest reply run found in the user text, as in `value-census`). Elections with one candidate are counted and left out of every rate. `passage` dialogs are reported separately (their two questions share one message).
2. **Held-out axes (replace the two above), split fixed in PROTOCOL before any fit:**
   - new dialogs: fit on 80% of dialogs by id hash, score the rest (values are fresh per dialog);
   - new question wordings: the distinct question strings of each attribute are split 75/25 by hash; fit on dialogs whose question is in the 75%, score dialogs whose question is in the 25%. This is the "current residence" case.
3. **Baselines the map must beat, same elections:** chance (mean of 1/candidates); the raw pooled dot with no map; "most recent statement"; and the native single-frame score (max over the sentence's entries of the model's own `kv_score` at the assistant end).
4. **Controls (replace the two above).** (i) Question from another dialog of a different attribute: the map's pick rate for the original gold must fall to within 5 points of chance. (ii) Labels shuffled in the fit: a pipeline check only, no gate. The claude-499 crossing of side, order and swap does not exist in this data; instead the rate is reported by gold position (first, middle, last statement) and **each position with at least 200 elections must clear the KILL bar on its own**.
5. **Gates (replace the gates above), on elections with at least two candidates, butterfly-class map:**
   - **PASS:** new dialogs ≥ 90%; new question wordings ≥ 80%; at least 10 points above the best baseline on both axes; ≥ 75% on elections with four or more candidates (if under 200 such elections exist, PROTOCOL adds a draw of the same generator with three to five stated attributes before the fit); control (i) holds.
   - **KILL:** new question wordings < 65%, or under 5 points above the best baseline on either axis, or control (i) fails.
   - **Between:** unresolved, one decision review, no second probe.
6. **Instrument gate before any number:** every election has at least one candidate; the gold sentence holds every token of the gold span; sentence cuts use the user-content range only (no BOS, no role-marker tokens in any mean); pooled means recomputed from stored per-step frames agree with a second independent pass on 100 dialogs; the native baseline reproduces the model's own stored key at `value_step − 1` (claude-499 U0 (d)).
7. **Snapshot.** Gated on `f0` (the base of the claude-468 lineage, never trained on these dialogs; the trunk a build would freeze). Reported beside it: claude-468 s5000 (trained on this data) and Stage 2 `stage5`.
8. **Consequences (replace both bullets above).**
   - PASS: a build ORDER staged **one part per gate**, in this order: sentence score added to the read with a margin label, frozen trunk (gate: native election rate on a fresh draw); then the vote-once gate with its label and the no-source kind (gate: silence and told value, as in the claude-512 revision); then one fresh sealed panel and one blind read. Key-norm control enters only if the first stage shows the norm gap.
   - KILL: **this configuration closes** (sentence-pooled frames of this trunk under a butterfly-class map). The lab's recommendation in that case is to order no further read on frozen frames and to tell the coordinator and the owner that M2 waits on the trunk; closing the mechanism is the owner's (CHARTER 4.1).
9. **What a PASS would and would not show.** It would show that pooled frames let a small trained map choose the right statement for questions in unseen words, among several statements. It would not show that the model can copy the value from the chosen statement, nor that the gate lets it win the head; those are the build's gates.
10. **Citations corrected:** claude-491 R3's 24/24 was on `stage3`. The 56 to 62% at the assistant end is `f0` and Stage 2; the fine-tuned claude-468 and claude-477 files read 74 to 84% there.
