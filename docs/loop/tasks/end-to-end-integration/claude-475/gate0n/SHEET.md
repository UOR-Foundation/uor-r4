# Pre-registration sheet: Gate 0n: claude-474's four-head arm with 50/50 D87 English replay, 2,500 steps, five dev snapshots (`claude-475`)

Lab: claude. Date: 2026-12-02 (UTC). Order: [ORDER.md](../ORDER.md). Owner approval: quoted verbatim in the ORDER, about 2026-12-02T19:24:09Z.

## 1. Why this run now

- **claude-474's dev curve fell after `s2000`** ([REPORT](../../claude-474/REPORT.md)): pairs 75 → 63 → 56 at `s2000`, `s3500`, `s5000`; "current" job own fact 53 → 51 → 34; "now" job 34 → 41 → 38. Even `s2000` was below the bar (80).
- **The owner's reading:** the top layers (4–5) forget `fa`'s pretrained English when every row is a synthetic v3 dialog. The owner's fix: half of every batch is D87 English, and training stops early at the best dev snapshot.
- **The question:** with D87 English rows beside the v3 rows, does the best of five dev snapshots beat claude-474's `s2000` (75/128 pairs), and does the curve hold after its peak instead of falling?

## 2. The real conversation (what must be answered)

One `m2-fresh256` row of the shape claude-474 lost at `s5000`. Shape only: the values are `m2-fresh256`'s.

```
User: My job is <value A>.
User: I live in <value B>.
User: Remind me of my current job.
Assistant:                 accepted: "<value A>."      claude-474 s5000: "<value B>.", or the question's own words
```

A pair counts only when both of its questions get their own complete answer, distinct from each other.

## 3. Design

- **The one change from claude-474: English replay.** Each step's batch is 64 rows: 32 v3 dialogs, drawn in claude-474's epoch order, then 32 whole D87 `TRAIN` dialogues.
  - A D87 row runs from a BOS to the next BOS, cut at the batch's row length (175 tokens, the longest v3 dialog). Every token after the BOS is supervised, as in `fa`'s pretraining.
  - The dialogues come from the first 128M tokens of `train.tokens.u16` (the whole file's SHA-256 is checked: `ca3d57b6…9aa9670`), read from `antigravity`'s D87 proto2 corpus folder on Wick. That folder also holds `dev-test.*`, which nothing here names or reads. They are shuffled once with the run's seed and used once each: 80,000 over the run.
  - 32 v3 rows per step is claude-474's batch, so at equal step counts both runs have seen the same v3 dialogs in the same order.
- **Kept from claude-474:** `fa` (`c69d339d…7eae`), `--kv-heads 4`, `kv-ptr-adv`, `--kv-trunk-grad`, `--freeze-below 4`, seed 20261130, `--lr-q8 8192 --sft-eos-shift 2 --wd-shift 20 --eps 16 --o-gain-init 256`, the v3 file `03987e05…9561`. The kernel is unchanged (`kernels.ptx` `0b73e982…49d8`, the same bytes as claude-474's).
- **Changed with the length:** `--steps 2500 --snapshot-at 500,1000,1500,2000`. The learning-rate schedule spans the run, so it decays over 2,500 steps, not 5,000.
- **Known side effect:** the batch has one EOS weight, so EOS targets inside D87 rows are weighted 4× (`fa` pretrained them at 1×). Reported through the EOS counts; the kernel is not changed.
- **Code:** `--replay-corpus`, `--replay-sha256`, `--replay-rows` in `gate0b.rs`. Without the flag the trainer runs as before (smoke A, below).
- **Build** on Wick from this branch, with the integer crate from `6f670c82` because `main`'s does not compile (as in claude-474):
  - `butterfly-v4` `85ef7d3b…2bfe` (first built as `a1229d47…0e470c` with a 64M-token prefix; see below);
  - `uor-chat` `a19858fe…4f0b`;
  - PTX audit `float: 0`, `div_rem: 0`, `mma: 0`; CUDA tests 32/32.
- **Smoke** ([`smoke.sh`](smoke.sh), results in [`../evidence/smoke/`](../evidence/smoke/)):
  - A: without the flag, claude-474's smoke flags give claude-474's smoke checkpoint, both snapshots and batch order, byte for byte.
  - B: the arm for 30 steps: freeze check, GPU replay 0 diffs on all four heads, client equal to replay on 256/256 `m2-fresh256` rows, P replay 0 diffs.
  - Results (`smoke2`, Wick): A equal to claude-474 byte for byte; B freeze pass, 0 GPU diffs on four heads over 71,774 positions, client = replay on 256/256, P 0 diffs, 960 dialogues and 162,674 tokens used, 66 s for 30 steps (about 92 min for 2,500).
  - **B found the prefix too short:** D87 dialogues average about 1,400 tokens, so the first 64M tokens hold 44,915 dialogues, short of the 80,000 the run needs (the run would have stopped at its count check). The prefix was raised to 128M tokens and the trainer rebuilt (`85ef7d3b…2bfe`); nothing else changed, and the run checks the count again before step 1. A D87 row averages about 169 tokens, so most rows are the first 175 tokens of a longer dialogue.
- **Training and scoring ([`run-dev.sh`](run-dev.sh), Wick):**
  - One arm. `kv4r-s500`, `s1000`, `s1500`, `s2000`, `s2500` (the final file).
  - `gate0b-freeze-check` against `fa` on all five.
  - All five scored on P, Q and `m2-fresh256` through the replay (`--gpu`, every head compared) and the ordinary client, which must agree on text and stop. `role_swapped` and `no_memory` are reported for each.
  - **The best dev snapshot** is the one with the most `m2-fresh256` pairs, then the most complete, then the earliest. It is ablated (`gate0b-ablate --target copy`, every head's gate 0) and scored with claude-466's `nokv` (`1ed60d17…e1c0`).
  - The wording table and the per-head table for all five snapshots.
- **M1:** the best snapshot's `uor-chat` replies on the laptop equal Wick's on `m2-fresh256`, and the laptop's decode tok/s is reported.
- **No blind panel** is drawn and no sealed file is read.

## 4. Predictions and decision rules (set before any reply is seen)

| Measure | claude-474 `s2000` / `s5000` | best `kv4r` snapshot (predicted) | ablated | `nokv` |
|---|---|---|---|---|
| `m2-fresh256` pairs | 75 / 56 | 50–100/128 | 0 | 0 |
| `m2-fresh256` complete | 201 / 177 | 170–240/256 | 0 | 0 |
| "current" job, own fact | 53 / 34 | 30–84/84 | 0 | 0 |
| "now" job, own fact | 34 / 38 | 15–44/44 | 0 | 0 |
| `role_swapped` complete | 35 / 40 | 10–80 | 0 | 0 |
| `no_memory` complete | 0 / 0 | 0 | 0 | 0 |

1. **Instrument first (L-007).** A result is read only if all of these hold; anything else is an instrument failure, never a model result:
   - every input is on its pin, D87 included;
   - the train report has the route, four heads, 2,500 steps, batch 64, the four snapshots, `freeze_below` 4, and the replay with 32 rows a step and 80,000 dialogues used;
   - the freeze check passes on all five files;
   - 0 GPU diffs on every head;
   - the client equals the replay on every scored row;
   - the ablated gate is 0;
   - the laptop client equals Wick's on `m2-fresh256`.
2. **The owner's bar** (`verdict.json` `PASS`), read on the best dev snapshot:
   - pairs ≥ 80;
   - "current" job own fact ≥ 60/84;
   - "now" job own fact ≥ 32/44;
   - `role_swapped` × 4 ≤ complete;
   - `no_memory` 0;
   - ablated and `nokv` 0: P and Q fact hits, and `m2-fresh256` complete answers.

   `verdict.json` carries `M1: pending`; PASS is reported only once the laptop step has passed.
3. **The owner's two questions**, answered whatever the bar says:
   - `PEAK_ABOVE_474_S2000`: the best snapshot's pairs > 75.
   - `HOLDS_AFTER_PEAK`: `s2500`'s pairs are within 5 of the best (claude-474 lost 19 from `s2000` to `s5000`). If the best is `s2500` itself, there is no point after the peak and the answer is `null` (undetermined), not yes. The 5 is [claude]'s choice, set here before the run; the whole curve and `PEAK_STEP` are reported.
4. **After the dev report, stop.** Whatever the result, no blind panel is drawn here; the owner reviews the curve first.
5. **Dev selection is optimistic.** The best of five snapshots is chosen on the same 256 rows it is scored on, so its count is biased upward. Only a later blind read can say how much.

## 5. Rival explanations and falsifiers

- **R1: forgetting (owner).** The v3-only run lost pretrained English in layers 4–5. Supported if the curve holds (`HOLDS_AFTER_PEAK` true) and the peak is above 75. Against it: the replay run falls after its peak like claude-474 did.
- **R2: claude-474's `s2000` was the ceiling, not the start of forgetting.** Four heads on `fa` reach about 75 whatever the data mix. Supported if the peak is 65–75 (within 10 of claude-474's `s2000`, not above it).
- **R3: English competes with recall.** The D87 rows pull the shared layers and the read away from the told turns. Supported if the peak is below 65 (more than 10 under claude-474's `s2000`). claude-474 has no snapshot before `s2000`, so the comparison is peak against 75, not step by step.
- **R6: the schedule, not the data, holds the tail.** The learning rate decays to its floor within 2,500 steps here, against 5,000 in claude-474, so a flat tail could come from small late steps alone. This run cannot separate R1 from R6; a held tail is reported with that caveat.
- **R4: the cue flip is not forgetting.** "current" and "now" trade places across snapshots as they did across claude-470, 471 and 474. Supported if no snapshot has both "current" job ≥ 60 and "now" job ≥ 32.
- **R5: the EOS weight in English rows.** Replies stop earlier or later than claude-474's. Read through the EOS counts per arm; not a bar.
- **Abandon condition:** after the dev report, stop whatever the count. No second arm, no variant, no extra steps, no data change, no blind panel.

## 6. Budget

- Wick only, $0, no pod (D94). Reading a 128M-token prefix of D87 and training on 80,000 of its dialogues is not a full-corpus run.
- **Training:** 2,500 steps at batch 64. claude-474 took about 2 h 9 min for 5,000 steps at batch 32, so about the same here; the smoke gives the measured step time.
- **Scoring:** seven files on three sets, about 35 minutes.
- A completion watcher is armed. `run-dev.sh` refuses to start beside another GPU process or with less than 20 GB free.

## 7. What is committed

Committed: counts, shas, the curve, the wording and per-head tables, the freeze checks and the scripts. Never committed: per-row replies, D87 text, or any data or checkpoint file.

TEST FITNESS: FIT (two non-author fresh-context reviewers, 2026-12-02, head e067283b: the trainer change and smoke, and this sheet against `run-dev.sh`; no blockers. Should-fixes done before launch: the smoke's GPU-memory sampler is stopped on any exit, and smoke B checks that replay tokens reached the batch; every replay must have compared four heads' gates; each freeze check must say `pass`; the binary pins are fixed in the script, not read from the environment; `HOLDS_AFTER_PEAK` is `null` when the peak is the last snapshot, with `PEAK_STEP` reported; `verdict.json` marks M1 pending; R1–R3 have non-overlapping thresholds and the schedule confound is named as R6. Nits left: no check of the 175-token cut or the 128M prefix beyond the unit tests.)
