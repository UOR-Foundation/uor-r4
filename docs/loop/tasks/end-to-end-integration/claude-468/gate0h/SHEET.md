# Pre-registration sheet: Gate 0h, `kv-ptr-adv` trained 5,000 steps on wording-balanced data, scored through `uor-chat` on P, Q and `m2-fresh256` (`claude-468`)

Lab: claude. Date: 2026-12-01 (UTC). Order: [ORDER.md](../ORDER.md). Owner approval: quoted verbatim in the ORDER, 2026-12-01T17:10:17Z.

## 1. Why this run now

- claude-467 (route on, 2,000 steps, claude-466's data) scored on `m2-fresh256`, through the ordinary client:
  - 22/128 pairs and 121/256 complete;
  - `role_swapped` 33/256.
  - The M2 bar (52 pairs) was missed.
- Its misses, per wording ([`wording.jq`](wording.jq) on claude-467's replay):
  - **Imperatives are acknowledged:** "Remind me of my current job." 20/20 and "Tell me my current job." 20/20 get an acknowledgement; "Remind me where I currently live." gets 20 acknowledgements out of 24.
  - **Two job questions pick the home fact:** "What is my current job?" 7 asked and 16 other; "What is my job now?" 3 asked and 12 other.
- **The data explains both** (owner's reading, counted by [claude]). In claude-466's data, after a user turn ending in `.`, 1,126 replies are acknowledgements and 110 are answers; no job question uses the words "What is my … job".
- **The schedule:** loss was still falling at step 2,000 (22,814).
- **The question (owner):** with the architecture unchanged, do balanced wording and 2.5 times the steps carry pairs to the bar? Or do the remaining errors point at a ceiling (`KV_KEY_DIM = 64`, single-head lookup)?

## 2. The real conversation (what must be answered)

`m2-fresh256` case `fresh-diverse-length2-…-job` and its pair mate. Same context, two questions:

```
User: My current job is basalt loggia.
User: I currently live in porphyry belvedere.
User: Tell me my current job.
Assistant:                       accepted: "basalt loggia."     claude-467: an acknowledgement
```

```
...the same two facts...
User: Where do I live now?
Assistant:                       accepted: "porphyry belvedere."
```

A pair counts only when both questions get their own complete answer, distinct from each other.

## 3. Design

- **Data:** `gate0f-data --mix v2` ([`gate0f_data.rs`](../../claude-457/butterfly-v4/src/gate0f_data.rs)), deterministic, sha `d438b71c…d9fd`: 7,125 dialogs, longest 190 tokens. Generated on the laptop, whose dictionary claude-466 used (sha `be41ad97…`).
  - **v1 is unchanged:** the same build with `--mix v1` reproduces claude-466's file byte for byte (`473efa7b…ff50`).
  - **Three question groups per slot,** picked with equal odds: claude-466's questions; slot-noun questions ending in `?`; imperative requests ending in `.`. All 20 slots are covered.
  - **Contrast pairs:** two facts told in consecutive user turns, two dialogs, one asking each slot. There are 2,250 contrast dialogs.
  - **Acknowledgements:** one recall kind in 16 is `ack`. That gives 225 `ack` dialogs (claude-466: 450).
  - **After a user turn ending in `.`** (passages excluded): 1,622 answers and 578 acknowledgements (claude-466: 110 and 1,126). After `?`: 3,553 answers.
  - **Disjointness (fail-closed):**
    - every claude-466 check runs unchanged;
    - the new templates and slot nouns are in the forbidden-word check;
    - a filled wording equal to a panel turn, or containing a held-out question, is dropped at build time. One was dropped: "What is my job now?" (a panel question). It is never trained.
  - **Note: `m2-fresh256` is a development panel now.** The new templates were written after seeing claude-467's failing wordings on it, and some are near-paraphrases of panel turns (for example "Tell me my job." vs "Tell me my current job."). No panel turn is trained verbatim. A pass on it is therefore not an M2 qualification. Qualification is the owner's next step: a newly drawn, sealed fresh panel.
- **Training:**
  - `kv-ptr-adv` from `f0` (sha `8b67ccef…a90f`). The architecture, `--kv-trunk-grad` and the advancing copy pointer are claude-467's.
  - Recipe: `--steps 5000 --batch 32 --lr-q8 8192 --sft-eos-shift 2 --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256`.
  - Snapshots `--snapshot-at 2000,3500`.
  - The learning rate is the SFT schedule over 5,000 steps (2,048 down to 256), so the 2,000-step snapshot is not claude-467's 2,000-step model.
- **`--snapshot-at` is checked to be a no-op on the final file.** A 30-step Wick run with and without `--snapshot-at 10,20` wrote the same final file (`1236b8e0…17b4`). The kit's tests pass (23/23).
- **Arms:**
  - `s2000`, `s3500` and `s5000` (the final file).
  - `ablated` = `gate0b-ablate --target copy` of `s5000` (`g` = 0).
  - `nokv` = claude-466's file, byte-identical (sha `1ed60d17…e1c0`): the no-read floor, trained on claude-466's data.
  - **Before:** claude-467's `kv-ptr-adv` scores, copied from its run and pinned.
- **Scoring:** claude-467's script, extended to five files ([`run.sh`](run.sh)).
  - Every row goes through the replay (`--gpu`, 0 token, read and gate diffs) and the ordinary client, which must agree on text and stop.
  - `m2-fresh256` reports pairs, complete, `no_memory` and `role_swapped`, and the per-wording table ([`wording.jq`](wording.jq)).
- **GPU:** `run.sh` refuses to start if any other process is on the GPU or less than 16 GB is free. Wick's 4090 was idle at the last check.
- **M1:** the laptop's non-CUDA `fresh256-replay` digest of `s5000` must equal Wick's. `uor-chat` decode tok/s is measured on the laptop.

## 4. Predictions and decision rules (set before any reply is seen)

| Measure | before (c467) | s2000 | s3500 | s5000 | ablated | `nokv` |
|---|---|---|---|---|---|---|
| `m2-fresh256` pairs | 22 | 15–50 | 20–65 | 25–75/128 | ≤ 4 | 0 |
| `m2-fresh256` complete | 121 | 110–180 | 120–200 | 130–210/256 | ≤ 10 | 0 |
| `role_swapped` complete | 33 | ≤ 45 | ≤ 45 | ≤ 45 | ≤ 10 | 0 |
| `no_memory` complete | 0 | ≤ 2 | ≤ 2 | ≤ 2 | ≤ 2 | 0 |
| imperative replies that are acknowledgements | 74/84 | ≤ 40 | ≤ 30 | ≤ 25 | — | — |
| P / Q exact | 7 / 8 | 0–20 | 0–20 | 0–20/64 | ≤ 4 | 0 |

1. **Instrument first (L-007).** The run is read only if all of these hold; anything else is an instrument failure, never a model result:
   - every input is on its pin;
   - the train report has the route, the copy pointer, 5,000 steps and both snapshots, and each snapshot file is the one the report names;
   - 0 GPU diffs;
   - the client equals the replay on every scored row;
   - the ablated gate is 0;
   - the M1 digest equals Wick's.
2. **PASS (owner's first branch).** All of these, on `s5000`:
   - pairs ≥ 52/128;
   - `role_swapped` complete ≤ a quarter of active complete;
   - the ablated file's pairs ≤ 4;
   - `no_memory` complete ≤ 4.

   Then: stop, report, and propose one blind read on a newly drawn, sealed fresh panel, drawn by a non-author, for M2 qualification. Nothing else is run.
3. **Below 52 (owner's second branch):** stop and report the per-wording breakdown for every file. Each wording's misses are split into acknowledgement, other fact and neither, as a learning curve over 2,000, 3,500 and 5,000. Read it this way:
   - **Still data or budget:** a wording class that keeps improving from s3500 to s5000.
   - **A possible ceiling:** a class flat across the snapshots while others improve. For example, a question type that keeps returning the other fact although its wording is trained.
   - These are readings for the owner, not decisions. No variant is run.
4. **Pairs ≥ 52 but a control high:** report it as not a pass, with the control numbers, and stop.
5. Every number is reported whatever the outcome: verbatim pairs, scores, ablation drop, `role_swapped`, `no_memory`, the learning curve and tok/s.

## 5. Rival explanations and falsifiers

- **R1: data and budget are the limit** (owner). Supported if pairs rise across the snapshots and imperative acknowledgements fall.
  - Falsified if s5000 pairs ≤ 22 (claude-467) while imperative acknowledgements fall. That would mean the replies change form but still pick the wrong fact.
- **R2: a lookup ceiling** (`KV_KEY_DIM = 64`, single-head). Supported if the "other fact" share of answered questions stays at or above claude-467's (about 1 in 4) on every snapshot, with acknowledgements gone.
- **R3: the contrast data teaches position, not slot.** The model learns "answer the first-told or last-told fact".
  - Read from the asked-fact order split (claude-467's `classes.jq`): replies that pick the last-told fact whatever was asked.
- **R4: overtraining hurts prose.** P and Q fall below claude-467's 7 and 8 at s5000 while `m2-fresh256` rises. Reported, not acted on.
- **Abandon condition (owner's hard stop):** whatever the outcome, this unit reports and stops. It runs no variant, no extra steps and no architecture change, and opens no design unit.

## 6. Budget

- Wick only, $0, no pod (D94).
- **Training:** one arm for 5,000 steps, about 2 h 20 min (claude-467: 56 minutes for 2,000).
- **Scoring:** five files through replay and client, about 20 minutes.
- A completion watcher is armed on the run.

TEST FITNESS: FIT (claude-468 non-author reviewer, fresh context, 2026-12-01, head e63ffb6b. No blockers. The v2 leakage filters cover every new wording, and no panel turn is trained verbatim. The v1 path draws the same RNG values as before. `--snapshot-at` only downloads from the GPU and saves the state after step N's update. run.sh fails closed, and its verdict matches section 4. Fixed before the run: the CUDA kit and `uor-chat` binaries are pinned, not just recorded (should-fix 1). The m2 replies must be in `k` order before `wording.jq` pairs `k` with its mate (should-fix 2). Should-fix 3 was checked: after the loop the final model gets only `download_into` and `step += steps`, as each snapshot does. The ablated gate is now also checked on the `m2-fresh256` replay (`active_reply_mean_g == 0`, nit 4). Left as is: the GPU check runs only at start (nit 5), and M1 is closed by hand after the run (nit 6).)
