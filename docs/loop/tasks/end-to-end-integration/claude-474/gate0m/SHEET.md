# Pre-registration sheet: Gate 0m: the four-head `KvRead` (4 × 64 dims), `kv-ptr-adv` trained from `fa` with layers 0–3 frozen on the unchanged v3 data; dev scores only (`claude-474`)

Lab: claude. Date: 2026-12-02 (UTC). Order: [ORDER.md](../ORDER.md). Owner approval: quoted verbatim in the ORDER, 2026-12-02T13:24:17Z.

## 1. Why this run now

- **claude-471 (one head, `f0`, layers 0–3 frozen) cleared the old dev bar but not the cue:**
  - 60/128 pairs on `m2-fresh256` (bar 52);
  - "current" job wordings: 73/84 rows got their own fact;
  - the two "now" job wordings: 3/44 own fact (20/24 and 20/20 got the home fact);
  - `role_swapped` 52 against 187 complete.
- **claude-473's blind read of that file: 15/128 pairs.** `role_swapped` was 98, and 85/128 job questions fell back to the home fact. The owner reads this as the ceiling of one 64-dim head on `f0` (bands off).
- **The owner's two changes (ORDER):**
  - four 64-dim heads in place of one, each with its own top-k, sparsemax, cursor and copy gate;
  - start from `fa` (bands on), so the subject noun ("job", "home") is not lost from the carry over the tokens before `Assistant:`.
- **The question:** with the v3 data unchanged, so "now" stays as rare as before, do four heads on the banded base answer both job cues, "current" and "now", and carry `m2-fresh256` to 80/128 with `role_swapped` at most a quarter of complete?

## 2. The real conversation (what must be answered)

One of claude-471's 20 "What is my job now?" rows. Shape only: the values are `m2-fresh256`'s.

```
User: My job is <value A>.
User: I live in <value B>.
User: What is my job now?
Assistant:                 accepted: "<value A>."      claude-471 s5000: "<value B>."
```

A pair counts only when both of its questions get their own complete answer, distinct from each other.

## 3. Design

- **The two changes from claude-471: `--kv-heads 4` and the base `fa`.** Everything else is claude-471's run:
  - `kv-ptr-adv` with `--kv-trunk-grad` and the advancing copy pointer;
  - `--freeze-below 4`: the embeddings and layers 0–3 at rate 0 for every step;
  - `--steps 5000 --batch 32 --lr-q8 8192 --sft-eos-shift 2 --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256 --snapshot-at 2000,3500`;
  - claude-470's v3 file, byte-identical (`03987e05…9561`).
- **The four heads** (CPU reference [`butterfly_kvread.rs`](../../../../../../crates/uor-r4-native-vector/src/butterfly_kvread.rs), CUDA [`butterfly_kernels_v4.cu`](../../claude-457/butterfly-v4/kernels/butterfly_kernels_v4.cu)):
  - Head h reads the query `q_out[64h..64h+64]` and the key `c_out[64h..64h+64]`. These are coordinates `wq` and `wk` already produce, so there are no new projection parameters.
  - Each head runs its own causal score, top-8, exact integer sparsemax and advancing cursor.
  - The value is shared and full width.
  - Each head has its own copy gate, `g_h = clamp(2b_h + rs(w_h·n, 24), 0, 32768/4)`. The four gates sum to at most one (Q15).
  - The mix is `rs((32768 − Σg_h)·s + Σ g_h·copy_h, 15)`, and the read output is clamped head by head in order.
  - The three extra gates are 3 × 1,025 new parameters, stored after head 0's under a new `UORBFY04` flag. A one-head file is byte-for-byte as before (pinned test).
  - There is no float, no division and no new shared memory.
- **Checks already passed on this build** (evidence in [`../evidence/`](../evidence/)):
  - CPU: the 4-head finite-difference signs on every head's gate, `wq` and `wk`; a lossless save and load; the one-head bytes pinned.
  - Gate 2 finite parity on Wick ([`finite.log`](../evidence/finite.log)): 0 diffs on all 64 configurations, including two four-head cases (d256 and the `f0` shape at d1024), each with bands on and off and both tables, for loss, gradient, state, weights, both moments, eval and every head's reads.
  - PTX audit: `float: 0`, `div_rem: 0`, `mma: 0`.
  - A 30-step smoke run from `fa` on Wick, then discarded (files kept: [`evidence/smoke/`](../evidence/smoke/): `smoke-train.json`, `smoke-freeze.json`, `replay-summary.jsonl`, and `smoke.out` with the client-equals-replay lines):
    - the freeze check passed (165 frozen slices, 0 moved, 91 others moved);
    - the GPU replay matched all 4 heads with 0 diffs on 42,858 positions;
    - the client equalled the replay on 256/256 `m2-fresh256` rows, for both the trained and the ablated file;
    - the ablated gate was 0.
- **Build:** this branch at `db7a7ed0`, with the integer crate taken from `6f670c82` because `main`'s does not compile (#4139 removed `validate_prefix`). Binaries:
  - `butterfly-v4` `36996ed4…0cc4`;
  - `uor-chat` `bc1eb3f9…7614` (`--features chat-client,butterfly-v4-client`; it reads the four-head file);
  - `kernels.ptx` `0b73e982…49d8`.
- **Training ([`run-dev.sh`](run-dev.sh), Wick):** one arm. The train report must show `copy_pointer.heads` 4 and three extra gates. `gate0b-freeze-check` runs against `fa` on every saved file.
- **Dev arms:**
  - `kv4-s2000`, `kv4-s3500`, `kv4` (the final file);
  - `kv4-ablated` = `gate0b-ablate --target copy` of `kv4`, which zeroes every head's gate;
  - `nokv` = claude-466's file, byte-identical (`1ed60d17…e1c0`): the no-read floor.

  Each arm is scored on P, Q and `m2-fresh256` through the replay (`--gpu`, every head compared) and the ordinary client, which must agree on text and stop. `role_swapped` and `no_memory` are reported for each arm.
- **Wording counts (`verdict.json`):**
  - "current" job: the 84 job rows whose question holds "current";
  - "now" job: the 44 job rows whose question holds "now" and not "current" ("Which job do I have now?" 24, "What is my job now?" 20);
  - the home rows split the same way.

  Each is counted as own fact / other fact / acknowledgement / neither.
- **Per-head read (`heads.json`):** for each trained file and each wording, each head's summed Q15 sparsemax weight over all reply steps is split three ways: on the asked fact's turn, on the other fact's turn, and on the rest. Each head's first-step gate is reported beside it.
- **M1:** `uor-chat` is built on the laptop from the same tree. The file's replies on the panel's conversations must equal Wick's, and decode tok/s is reported.
- **No blind panel** is drawn and no sealed file is read.

## 4. Predictions and decision rules (set before any reply is seen)

| Measure | claude-471 s5000 | `kv4` s5000 (predicted) | ablated | `nokv` |
|---|---|---|---|---|
| `m2-fresh256` pairs | 60 | 40–110/128 | 0 | 0 |
| `m2-fresh256` complete | 187 | 160–240/256 | 0 | 0 |
| "current" job, own fact | 73/84 | 50–84/84 | 0 | 0 |
| "now" job, own fact | 3/44 | 0–44/44 | 0 | 0 |
| `role_swapped` complete | 52 | 10–80 | 0 | 0 |
| P / Q exact | 4 / 6 of 64 | 0–15 / 0–15 of 64 | 0 | 0 |
| `no_memory` complete | 0 | 0 | 0 | 0 |

The ranges are wide on purpose. No earlier claude run has four heads or trains from `fa`.

1. **Instrument first (L-007).** A result is read only if all of these hold; anything else is an instrument failure, never a model result:
   - every input is on its pin;
   - the train report has the route, the four-head copy pointer, 5,000 steps, both snapshots, `freeze_below` 4 and frozen slices above 0;
   - `gate0b-freeze-check` passes on `kv4-s2000`, `kv4-s3500` and `kv4` against `fa`;
   - 0 GPU diffs on every head;
   - the client equals the replay on every scored row;
   - the ablated gate is 0;
   - the laptop client equals Wick's on `m2-fresh256`.
2. **PASS** (`verdict.json` `PASS`, the owner's bar to unlock a new blind read), all on `kv4` (s5000):
   - `m2-fresh256` pairs ≥ 80;
   - "current" job own fact ≥ 60/84;
   - "now" job own fact ≥ 32/44;
   - `role_swapped` complete × 4 ≤ complete;
   - `no_memory` complete 0;
   - the ablated file 0 on P, Q and `m2-fresh256`;
   - `nokv` 0 on all three.

   `no_memory` is gated on s5000 only; the other arms' values are reported, not gated. The ablated and `nokv` m2 check uses `complete`, which bounds `pairs`. PASS is reported only once the M1 laptop step (the client equals Wick on `m2-fresh256`, with decode tok/s) is recorded; `run-dev.sh` does not run it.

   Then: stop and propose the blind read to the owner. Nothing is drawn in this unit.
3. **Any part of PASS missed:** stop and report, as the owner asked:
   - the per-head weights by wording, to show whether the four heads specialized or collapsed onto the same cue;
   - the full wording table;
   - which bar line failed.
4. Every number is reported whatever the outcome, including the snapshots and the freeze check per group.

## 5. Rival explanations and falsifiers

- **R1: one head was the ceiling** (owner). With four heads, at least one head weights the asked turn on "now" questions where claude-471's single head went to the other fact. Supported if "now" job rises to 32/44 or more and the per-head table shows the heads' `p_asked` and `p_other` differing on the "now" wordings.
- **R2: the cue never reaches the read.** On "What is my job now?", the query does not carry "job" strongly enough at the reply's first step, whatever the head count. Supported if "now" job is ≤ 8/44 and, on both "now" job wordings, every head's `p_other` exceeds its `p_asked` in `heads.json` (s5000).
- **R3: the heads collapse together.** Supported if, in `heads.json` (s5000), on every wording, each head's share of its own weight on the asked turn, on the other turn and on the rest (`p_x / (p_asked + p_other + p_rest)`) is within 5 percentage points of the four-head mean. That would mean four heads behaved as one, and the result says nothing about head count.
- **R4: `fa` costs more than it gives.** The banded carry with a frozen lower trunk fits v3 less well, so "current" job or the pairs fall below claude-471's 73/84 and 60. Reported, never hidden, with the s2000 and s3500 snapshots to show the course.
- **R5: the quarter bar on `role_swapped`.** claude-471's ratio was 52/187 (above a quarter). If pairs pass but `role_swapped` does not, the read is still answering from which turn is "first" more than from the subject. Reported as a fail of PASS.
- **Abandon condition (owner's hard stop):** after the dev report, stop whatever the count. No second arm, no variant, no extra steps, no data change, no blind panel.

## 6. Budget

- Wick only, $0, no pod (D94).
- **Training:** one arm for 5,000 steps, about 2 h 15 min (claude-471's run). The three extra heads add a small read cost against the six-layer trunk.
- **Scoring:** five files on three sets, about 25 minutes.
- **M1:** one laptop client run on `m2-fresh256`.
- A completion watcher is armed. `run-dev.sh` refuses to start beside another GPU process or with less than 16 GB free.

## 7. What is committed

Committed: counts, shas, the per-wording table, the per-head table, the freeze checks and the scripts. Never committed: per-row replies or any data or checkpoint file.

TEST FITNESS: FIT (one non-author fresh-context reviewer, 2026-12-02, head 1edfbf94: no blockers. It confirmed the 13 pins, the fail-closed paths and that the verdict jq computes the §4 PASS rule, and it replayed the wording selection on claude-471's evidence: "current" job n=84 asked 73, "now" job n=44 asked 3. Its three should-fixes are done: the smoke-run files are committed under `evidence/smoke/` (and the Gate 2 count corrected to 64), `heads.json` now fails closed unless it holds 4 heads on 12 wordings for 3 files, and R2 and R3 have numeric falsifiers. Its nits are done in §4.)
