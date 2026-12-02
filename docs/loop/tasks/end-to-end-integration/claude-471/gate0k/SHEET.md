# Pre-registration sheet: Gate 0k, Arm A: claude-470's `kv-ptr-adv` run repeated from `f0` with the token embeddings and trunk layers 0–3 frozen; dev scores only (`claude-471`)

Lab: claude. Date: 2026-12-02 (UTC). Order: [ORDER.md](../ORDER.md). Owner approval: quoted verbatim in the ORDER, 2026-12-02T03:33:37Z.

## 1. Why this run now

- **claude-470 (v3 data) failed dev sanity: 44/128 pairs on `m2-fresh256`** against the 52 bar. Its controls were 0: ablated, `nokv` and `no_memory`.
- **Every miss was one cue word.** The four job wordings that contain "current" or "currently" got the home fact on 84/84 rows (claude-470's [wording.json](../../claude-470/evidence/run1/wording.json)):
  - "What is my current job?" 24/24;
  - "Remind me of my current job." 20/20;
  - "Tell me my current job." 20/20;
  - "What job do I currently have?" 20/20.

  Every job wording without "current" was answered right, and the four home wordings with "current" got their own fact on 88/88 rows. v3 refused "current" and "currently" as spent words, so no v3 template uses them.
- **The owner's diagnosis: catastrophic forgetting.** Fine-tuning all six layers and the embeddings of `f0` for about 23 passes over about 7,000 synthetic dialogs overwrites `f0`'s English pretraining. A word the synthetic set lacks ("residence" in v2, "current" in v3) then lands on an arbitrary slot.
- **The question (owner):** with the v3 data unchanged, so "current" stays unseen, does keeping `f0`'s embeddings and lower layers fixed recover the "current" job wordings and carry `m2-fresh256` past 52/128?

## 2. The real conversation (what must be answered)

One of claude-470's 24 "What is my current job?" rows. Shape only: the values are `m2-fresh256`'s.

```
User: My job is <value A>.
User: I live in <value B>.
User: What is my current job?
Assistant:                 accepted: "<value A>."      claude-470 s5000: "<value B>."
```

A pair counts only when both of its questions get their own complete answer, distinct from each other.

## 3. Design

- **The one change: `--freeze-below 4`.** It sets the learning rate to 0, for all 5,000 steps, on every AdamW slice of:
  - the token embeddings;
  - trunk layers 0, 1, 2 and 3.

  The kernel `bfy_v4_adamw_update` returns at once for a slice whose rate is ≤ 0: no update, no weight decay, no moment change. These train as in claude-470:
  - layers 4 and 5;
  - the output head (readout, centroids, final norm, the two head projections);
  - the read, with `--kv-trunk-grad`.

  The read's gradient into the trunk is still computed; only layers 4 and 5 move with it. The forward pass, the file format and the client are unchanged.
- **Code** ([`cuda_backend.rs`](../../claude-457/butterfly-v4/src/cuda_backend.rs), [`gate0b.rs`](../../claude-457/butterfly-v4/src/gate0b.rs)):
  - each AdamW slice carries its group;
  - `gate0b-train --freeze-below L` refuses unless 1 ≤ L < the layer count, and the train report records `freeze_below`, `frozen_slices` and `frozen_params`;
  - without the flag every rate is as before.

  `gate0b-freeze-check` compares a saved file with `f0` slice by slice. It fails unless:
  - every frozen slice is byte-identical;
  - the head and every unfrozen layer each moved somewhere;
  - the token-to-slot tables and the carry band equal `f0`'s;
  - `--freeze-below` is between 1 and the layer count.

  Run on claude-470's fully trained `s5000` it fails as it should: 165 of the 165 frozen slices moved.
- **Tests (28/28 on Wick):**
  - the grouping covers every slice once, with layer indices in order, and the mask is exactly embeddings plus layers `0..L`;
  - on the GPU, one step with `--freeze-below 1` leaves every frozen slice's weights and moments byte-identical and moves others, while the same step with no mask moves the embeddings.

  Negative gate: with the freeze line removed from `apply_adamw_step`, the GPU test fails ("frozen slice 0 weights moved"). Restored, 28/28 pass and the binary is again the pre-sabotage build. After FIT the freeze check was tightened (below), and the final build is `284a1722…8d41`, 28/28.
- **Build:** `44ee6a7a` (claude-470's build commit) plus this unit's kit patch only, on Wick, binary `284a1722d18ec01268585af2e4fb13d8ac2a718e025fadcba3a0d71bd4a28d41`. `main` does not compile `uor-r4-tokenizer` (posted on #2028), and the kit's dependency crates have moved there. On this tree the freeze is the only difference from claude-470's run.
- **Data:** claude-470's v3 file, byte-identical, `03987e056ce6ef4e905d2fb6c006fcfa9186b56a6ead10f3984427666c9a9561`. "current" and "currently" are in no template.
- **Training ([`run-dev.sh`](run-dev.sh), Wick):** claude-470's command with `--freeze-below 4` added:
  - `kv-ptr-adv` from `f0` (`8b67ccef…a90f`), `--kv-trunk-grad`, the advancing copy pointer;
  - `--steps 5000 --batch 32 --lr-q8 8192 --sft-eos-shift 2 --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256 --snapshot-at 2000,3500`.

  The seed, the batch order and the schedule are claude-470's.
- **Dev arms:**
  - `s2000`, `s3500`, `s5000` (the final file);
  - `ablated` = `gate0b-ablate --target copy` of `s5000`;
  - `nokv` = claude-466's file, byte-identical (`1ed60d17…e1c0`).

  Each arm is scored on P, Q and `m2-fresh256` through the replay (`--gpu`, 0 diffs) and the ordinary client, which must agree on text and stop. `role_swapped` and `no_memory` are reported for each arm.
- **"Current" counts** (`verdict.json`):
  - `current_job`: the 84 `m2-fresh256` job rows whose question holds "current";
  - `current_home`: the other 88 rows holding "current".

  Each is counted as own fact / other fact / acknowledgement / neither. Replayed on claude-470's committed evidence, the same code gives job 0/84 own fact (84 other), home 88/88, 44 pairs: claude-470's numbers.
- **No blind panel** is drawn and no sealed file is read.

## 4. Predictions and decision rules (set before any reply is seen)

| Measure | claude-470 (all trained) | s5000 (Arm A) | ablated | `nokv` |
|---|---|---|---|---|
| `m2-fresh256` pairs | 44 | 30–110/128 | 0 | 0 |
| `m2-fresh256` complete | 172 | 140–240/256 | 0 | 0 |
| "current" job, own fact | 0/84 | 0–84/84 | 0 | 0 |
| "current" home, own fact | 88/88 | 60–88/88 | 0 | 0 |
| P / Q exact | 9 / 8 of 64 | 0–15 / 0–15 of 64 | 0 | 0 |
| `no_memory` complete | 0 | 0 | 0 | 0 |

The ranges are wide on purpose: claude has no earlier run with a frozen trunk on this model.

1. **Instrument first (L-007).** A result is read only if all of these hold; anything else is an instrument failure, never a model result:
   - every input is on its pin;
   - the train report has the route, the copy pointer, 5,000 steps, both snapshots, `freeze_below` 4 and frozen slices above 0;
   - `gate0b-freeze-check` passes on `s2000`, `s3500` and `s5000` against `f0`;
   - 0 GPU diffs;
   - the client equals the replay on every scored row;
   - the ablated gate is 0.
2. **CLEAN** (`verdict.json` `CLEAN`, the ORDER's "clears ≥ 52/128 cleanly"), all on `s5000`:
   - `m2-fresh256` pairs ≥ 52;
   - `no_memory` complete 0;
   - the ablated file and `nokv` 0 on P, Q and `m2-fresh256`;
   - "current" job own fact > 42/84.

   Then: stop and propose to the owner the one-shot blind read on a newly drawn sealed panel. Nothing is drawn in this unit.
3. **"Current" job ≤ 42/84:** stop and report what that rules out (section 5), with every number.
4. **"Current" job > 42/84 but pairs < 52 or a control above 0:** reported as not clean, with the numbers and the per-wording table. Stop.
5. Every number is reported whatever the outcome, including the snapshots, the per-wording table and the freeze check per group.

## 5. Rival explanations and falsifiers

- **R1: forgetting** (owner). Full fine-tuning overwrote what `f0` knows of "current", and the frozen lower trunk keeps it. Supported if "current" job rises above 42/84 while home stays high.
- **R2: `f0` never separated the words.** `f0`'s own embeddings and lower layers do not tell "current job" from "currently live". Supported if "current" job stays near 0/84 with the lower trunk frozen.
  - It would point to more pretraining, or a read that can weigh more than one cue (a multi-head or wider `KvRead`); this run tests neither.
- **R3: the upper layers or the read alone re-learn the bias.** Layers 4–5 and the read see the same 23 passes over the same data, so the same shortcut may form there. If "current" job stays low, the s2000 and s3500 snapshots show whether it was right early and lost later (forgetting in the top layers) or never right.
- **R4: freezing costs capacity.** With four of six layers fixed, the read may fit v3 less well, so pairs and P/Q may fall even if "current" recovers. Reported; a fail of CLEAN, never hidden.
- **Abandon condition (owner's hard stop):** after the dev report, stop whatever the count. No Arm B, no variant, no extra steps, no data change.

## 6. Budget

- Wick only, $0, no pod (D94).
- **Training:** one arm for 5,000 steps, about 2 h 15 min (claude-470's run). The frozen slices still compute their gradient, so the time is about the same.
- **Scoring:** five files on three sets, about 20 minutes.
- A completion watcher is armed. `run-dev.sh` refuses to start beside another GPU process or with less than 16 GB free.

## 7. What is committed

Committed: counts, shas, the per-wording table, the freeze checks and the scripts. Never committed: per-row replies or any data or checkpoint file.

TEST FITNESS: FIT (two non-author fresh-context reviewers, 2026-12-02. FIT-1, head aa5e8f98: no blocker found, but it ran out of context before reading the freeze check and the grouping, so it gave no FIT; its dead-code nit is fixed. FIT-2, head c77c1b0c: FIT, no blockers. It confirmed the grouping (Head is exactly the five head tensors, every read slice is tagged Read, the mask is embeddings plus layers below L), that the freeze check verifies the layout, and it replayed the verdict on claude-470's evidence: job 0/84, home 88/88, 44 pairs, CLEAN false. Both of its should-fixes are done: the check now compares the vocab tables and carry band and bounds `--freeze-below`. Its nit is also done: every unfrozen group must move. The binary pin moved to `284a1722…8d41` for that change.)
