# Pre-registration sheet: Gate 0p, `kv-ptr-adv` retrained 5,000 steps from `f0` on the `--mix v2-noack` data with claude-468's recipe and binary, a development curve on P, Q and `m2-fresh256` (`claude-477`)

Lab: claude. Date: 2026-12-03 (UTC). Order: [ORDER.md](../ORDER.md). Owner approval: quoted verbatim in the ORDER, 2026-12-03T05:23:50Z.

## 1. Why this run now

- **claude-468** (v2 data, unfrozen, one read head) made 105/128 development pairs on `m2-fresh256` with 0 acknowledgements. Its blind read (claude-469) made **51/128**, one under the bar. That miss was mostly acknowledgements: 32 of 80 imperative rows answered "Noted."-style, and one question wording was acknowledged on all 20 rows.
- **The acknowledgement lives in the trunk.** On `m2-fresh256` with the read removed, claude-468's ablated file acknowledged **64/84** imperatives. claude-470's (v3, no `ack` dialogs) acknowledged **0/84** (committed `wording.json` of both units).
- **v3 removed `ack` and also changed the nouns and frames.** Unfrozen from `f0` with this recipe, it made 44/128 dev pairs (claude-470). The two frozen v3 runs made 15 and 22 blind (claude-473, claude-476).
- **The question (owner):** with the recipe, binary and every v2 table unchanged, does removing only the `ack` dialogs keep claude-468's development curve (about 105 pairs) and remove the shortcut?

## 2. The real conversation (what must be answered)

An imperative row of claude-469's spent panel. Shape only: the values stay sealed.

```
User: My current job is <value A>.
User: I currently live in <value B>.
User: Name my current job, please.
Assistant:                 accepted: "<value A>."      claude-468 s5000: an acknowledgement
```

And a development pair claude-468 already answered (claude-468 REPORT, verbatim):

```
User: My current job is basalt loggia.
User: I currently live in porphyry belvedere.
User: What is my current job?
Assistant: basalt loggia.                            (accepted: basalt loggia.)
```

This unit can only show the second kind, because no panel is drawn. The first kind is probed indirectly by the ablated file's imperative replies (§4).

## 3. Design

- **Data:** `gate0f-data --mix v2-noack` ([`gate0f_data.rs`](../../claude-457/butterfly-v4/src/gate0f_data.rs)), deterministic, sha `0a3fdf87…65fe`, generated on the laptop.
  - The inputs are claude-468's, unchanged: laptop dictionary `be41ad97…`, tokenizer `a9fb13f7…`, the held-out S/M/W/P/Q files, and the `m2-fresh256` pins `1de2fc28…` and `3b5c5477…`.
  - It is v2 in every table and check (`SLOTS`, `SLOT_QUESTIONS`, `SLOT_REQUESTS`, the panel filter, every disjointness check). `KINDS_V2_NOACK` is `KINDS_V2` with its one `ack` replaced by `recall` at the same position. A test pins this, and its negative gate fails when an `ack` is put back.
  - The generator refuses a `v2-noack` file with any acknowledgement turn: `v2_noack_ack_turns` is 0.
  - 7,125 dialogs: passage 2,400; contrast 2,250; recall 1,125; update 450; two 450; third 450. Longest 175 tokens, 590,168 in all (v2: 595,974).
  - After a user turn ending in `.`, 1,606 answers and 0 acknowledgements (v2: 1,622 and 578).
  - The passages and the first 2,415 dialogs are byte-identical to v2's. After v2's first `ack` position the random stream moves on, so later recall dialogs draw other values and wordings from the same tables. One filled wording is dropped by the panel filter, as in v2: "What is my job now?".
  - The same build reproduces v1 `473efa7b…`, v2 `d438b71c…` and v3 `03987e05…` byte for byte.
- **Training ([`run-dev.sh`](run-dev.sh), Wick):** claude-468's command and claude-468's CUDA binary (`ed3c5144…bca16`), unchanged but for the unit name and the data file:
  - `kv-ptr-adv` from `f0` (`8b67ccef…a90f`), `--kv-trunk-grad`, the advancing copy pointer, no `--freeze-below`;
  - `--steps 5000 --batch 32 --lr-q8 8192 --sft-eos-shift 2 --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256 --snapshot-at 2000,3500`.
- **Arms:** `s2000`, `s3500`, `s5000` (the final file); `ablated` = `gate0b-ablate --target copy` of `s5000`; `nokv` = claude-466's file (`1ed60d17…e1c0`). Each is scored on P, Q and `m2-fresh256` through the replay (`--gpu`, 0 diffs) and claude-468's `uor-chat` (`21323895…30c5`), which must agree on text and stop.
- **The run script** is claude-470's `run-dev.sh` with the binary, data pin, data check and unit name changed, and a new verdict (§4). The verdict was dry-run on claude-468's and claude-470's committed `summary.json` and `wording.json` and gives their known results (468: 105 pairs, `HOLDS_NEAR_468` true, ablated imperative acks 64; 470: 44 pairs, false, 0).
- **M1:** the laptop's non-CUDA `fresh256-replay` digest of the chosen file on `m2-fresh256` must equal Wick's, and the laptop's `uor-chat` replies must equal Wick's. Decode tok/s is measured on the laptop.
- **No panel is drawn in this unit,** whatever the result.

## 4. Predictions and decision rules (set before any reply is seen)

| Measure (`m2-fresh256` unless named) | claude-468 s5000 (v2) | claude-470 s5000 (v3) | v2-noack s2000 | s3500 | s5000 | ablated | `nokv` |
|---|---|---|---|---|---|---|---|
| pairs /128 | 105 | 44 | 50–100 | 75–115 | 80–115 | 0 | 0 |
| complete /256 | 233 | 172 | 170–240 | 200–245 | 205–245 | 0 | 0 |
| `role_swapped` complete | 22 | 84 | ≤ 50 | ≤ 40 | ≤ 40 | 0 | 0 |
| `no_memory` complete | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| acknowledgement replies (all 256) | 0 | 0 | ≤ 2 | ≤ 2 | ≤ 2 | — | — |
| imperatives the ablated file acknowledges /84 | 64 | 0 | — | — | — | ≤ 5 | — |
| P / Q exact /64 | 6 / 5 | 9 / 8 | 0–15 | 0–15 | 0–15 | 0 | 0 |

1. **Instrument first (L-007).** A number is read only if all of these hold; anything else is an instrument failure, never a model result:
   - every input is on its pin, and the data file is the `v2-noack` mix with 0 acknowledgement turns;
   - the train report has the route, the copy pointer, 5,000 steps and both snapshots, and each snapshot is the file it names;
   - 0 GPU token, read and gate diffs;
   - the client equals the replay on every scored row;
   - the ablated gate is 0;
   - the laptop's M1 digest and replies equal Wick's.
   `run-dev.sh` cannot see the laptop, so `verdict.json` says `m1_digest: "pending (laptop)"`. **No verdict line is quoted in the REPORT, the PR or to the owner until the laptop digest and replies have been checked equal to Wick's** (FIT should-fix 2); a mismatch makes the whole run an instrument failure.
   The acknowledgement count is claude-468's `wording.jq`: a whole reply equal to one of the trained acknowledgements. A reply like "Got it, I'll remember." counts as "neither" (FIT nit 1). This is the same rule claude-468's 0 used, so the comparison is fair; the REPORT also quotes the "neither" counts.
2. **`CONTROLS_ZERO`:** the ablated file and `nokv` score 0 on P, Q and `m2-fresh256`.
3. **`HOLDS_NEAR_468`** (the owner's "holds near 105 with 0 acknowledgements"), all of these at `s5000`: pairs ≥ 95; acknowledgement replies 0; `no_memory` 0; `role_swapped` ≤ a quarter of complete; `CONTROLS_ZERO`.
4. **`DEV_ABOVE_52`:** the same at `s5000` with pairs ≥ 52 and no acknowledgement condition.
5. **`TRUNK_ACK_SHORTCUT_GONE`:** the ablated file acknowledges ≤ 5 of the 84 imperatives.
6. **Whatever the result:** the REPORT gives every number, the per-wording table and `best_snapshot`, and the unit stops. A blind read is the owner's decision after reading the curve. No variant is run.

## 5. Rival explanations and falsifiers

- **R1: the `ack` dialogs were the whole of v2's acknowledgement shortcut** (owner). Supported if `TRUNK_ACK_SHORTCUT_GONE` holds (≤ 5/84). Falsified if the ablated file still acknowledges > 20 imperatives with no `ack` dialog trained. The shortcut would then be `f0`'s, as `nokv`'s 84/84 (claude-466's v1 data, which had `ack`) cannot rule out. **6–20/84 (FIT should-fix 1):** "weakened, not gone": the `ack` dialogs carried most of it and something else (the 578 → 0 change is the only data change, so `f0` or the passages) carries the rest. Reported as not supported, with the count.
- **R2: removing `ack` itself costs development pairs.** Then part of v3's fall to 44 was the `ack` removal, not the nouns. Supported if `s5000` pairs < 52. If `HOLDS_NEAR_468` holds instead, v3's fall came from its other changes (the uniform nouns and frames), as the owner reads it.
- **R3: one data draw.** The recall dialogs after position 15 are a new draw from the same tables, and claude-468's 105 is itself one draw. A difference of about ten pairs either way is inside what this unit cannot separate from that noise. Named, not tested.
- **R4: development selection.** `m2-fresh256` is a development panel: v2's templates were written after reading its failures. A high dev score is not a blind score (claude-468 went from 105 to 51; claude-474 from 75 to 22). This unit therefore makes no M2 claim.
- **Abandon condition:** report and stop after the one run, whatever the curve. No variant, no extra steps, no architecture change, no draw.

## 6. Budget

- Wick only, $0, no pod (D94).
- **Training:** one arm, 5,000 steps, about 2 h 15 min (claude-468: 8,009 s).
- **Scoring:** five files on three sets, about 20 minutes.
- A completion watcher is armed. `run-dev.sh` refuses to start beside another GPU process or with less than 16 GB free.

## 7. What is committed

Committed: counts, shas, the train report, `summary.json`, `verdict.json`, `wording.json` and the scripts. Never committed: the data file, any checkpoint, or per-row replies.

TEST FITNESS: FIT (claude-477 non-author reviewer, fresh context, 2026-12-03, head 2df4bef1. No blockers. Checked: v2-noack sets the v2 path and changes only the kind list and output labels; v1/v2/v3 paths unchanged; the generator refuses any acknowledgement turn; both tests meaningful; run-dev.sh differs from claude-470's only in the binary pin, data pin and check, unit names and verdict, keeping every exit; the training command equals claude-468's run.sh; `ed3c5144…` is the sha claude-468's run.sh pins; the verdict's field names match claude-468's committed wording.json and summary.json and its logic matches §4. Fixed before the run: R1's 6–20 band now has a reading (should-fix 1); no verdict is quoted before the laptop parity check (should-fix 2); the ack-count rule is stated (nit 1). Left as is: no test pins that `--mix v2-noack` selects `KINDS_V2_NOACK` (nit 2; the generator's ack refusal and the run's data check both fail closed if it does not); the post-`ack` redraw is stated in §3 and as R3 (nit 3).)
