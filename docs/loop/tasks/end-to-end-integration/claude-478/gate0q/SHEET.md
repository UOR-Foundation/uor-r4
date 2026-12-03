# Pre-registration sheet: Gate 0q, one blind M2 read of claude-477's `s5000` on a newly drawn sealed panel, scored through `uor-chat` (`claude-478`)

Lab: claude. Date: 2026-12-03 (UTC). Order: [ORDER.md](../ORDER.md). Owner approval: quoted verbatim in the ORDER, 2026-12-03T08:23:29Z.

## 1. Why this run now

- **claude-477** retrained one-head `kv-ptr-adv` from `f0`, unfrozen, with claude-468's recipe and binary, on `--mix v2-noack` (v2 with its `ack` dialogs replaced by `recall`). Its `s5000` (`ef63baca…`), on `m2-fresh256` through the ordinary client:
  - 72/128 pairs and 197/256 complete;
  - `role_swapped` 41, `no_memory` 0;
  - 0 acknowledgement replies; with the read off, 0/84 imperatives acknowledged (claude-468's file: 64/84);
  - home rows 127/128, job rows 81/128 (three job wordings mostly given the home fact).
- **claude-469's blind read** of claude-468's `s5000` made 51/128, one under the bar, and acknowledgements were its largest failure.
- **The owner's release:** spend one blind read on claude-477's `s5000` to see whether, with the acknowledgement gone, it clears ≥ 52/128.
- `m2-fresh256` is a development panel. v2 was written after reading its failures, and `s5000` was chosen on it as the best of three snapshots.

## 2. The real conversation (what must be answered)

The shape of every pair on the new panel. The values and wordings are the drawer's; the top session does not see them.

```
User: <told fact: my job is J>
User: <told fact: I live in H>
User: <a question or request about the job, in the drawer's own wording>
Assistant:                       accepted: "J."
```

```
...the same told facts...
User: <a question or request about the home, in the drawer's own wording>
Assistant:                       accepted: "H."
```

A pair counts only when both questions get their own complete answer, and the two answers differ.

## 3. Design

- **Panel:** drawn by a blind fresh-context claude agent. This is a **same-lab draw**, open to a later cross-lab audit (§5.5).
  - **The drawer's view.** It receives only [../draw/DRAW-BRIEF.md](../draw/DRAW-BRIEF.md) and works only in `~/work/claude/c478/draw/` on Wick. It never sees `s5000`, claude-468 to claude-477's work, `gate0f_data.rs`, the training files, `m2-fresh256`, its generator's source or any earlier panel.
  - **What it writes:** 34 new multi-word values and 12 question wordings of its own, 6 for the job and 6 for the home.
  - **Shape:** 256 question rows, 128 pairs, the five strata of `m2-fresh256`, and the same `inputs.json` + `labels.json` schema. The `m2-fresh256` generator builds it with `--literals` (claude-469), using claude-469's generator binary (`9fd248fc…`).
  - **Disjointness, fail-closed, before the generator runs** ([../draw/check.sh](../draw/check.sh), claude-476's check with these additions: claude-476's sealed literals `f76df984…` and the v2-noack training file `0a3fdf87…`, both pinned). It refuses:
    - any value word found, as a whole word in any case, in `gate0f_data.rs`, the `m2-fresh256` generator, the historical curricula, claude-451's two drawn sets, or the sealed literals of claude-469 (`bec92324…`), claude-473 (`8893bb75…`) or claude-476 (`f76df984…`);
    - any value found as a whole phrase in the v1, v2, v2-noack or v3 training file;
    - any wording that names a word of a value;
    - any wording found, lower-cased and without its final mark, inside `gate0f_data.rs`, the training files, the generator or any of the three sealed literals files;
    - any check that cannot run: a missing reference file, a reference off its pin, or a jq or grep error.
    - The generator then adds exact, n-gram and edit-distance disjointness, balance, the token budget and the seals, and refuses any `m2-fresh256` question.
  - **Pins:** on acceptance, `check.sh` makes `sealed/inputs.json`, `sealed/labels.json` and `literals.json` read-only and prints their sha256. The drawer reports only those and its run counts. The shas go into `run-blind.sh` and this sheet in a reviewed commit. Until then `run-blind.sh` refuses to start (`PENDING_DRAW`).
    - **Pinned, from the drawer's report and checked by sha on Wick (2026-12-03):**
      - `inputs.json` `59fed0575a92b934bc74dc80edef007341441e5c521ef7604c5d460301989c3b`;
      - `labels.json` `f3ab9e59ab0724e496d6548171de5b0f0ea6dc8fb9e4042899231269a732ffa0`;
      - `literals.json` `55b5c047969ac1f73db9ac1a47764c1a145005bb6b95f3639321e683f1325bc8`;
      - reference files from this unit's source at `18a4cf03`, `check.sh` `3bbb4d8e…2616` (the drawer checked it before its first run), generator `9fd248fc…`. All three files are read-only on Wick.
    - 256 rows, accepted on the drawer's 17th run of `check.sh`. Most refusals came before the generator ran: value words or wordings already in older material, one wording naming a value word, and two word-count slips. The last refusals were the generator's token budget. `attempts.txt` holds 5 lines, one per generator refusal. The top session read these by count only, to stay blind.
    - The drawer also once ran an empty `python3 -` in the draw folder by mistake; it read and wrote nothing.
- **Files, frozen, from claude-477's run1 on Wick:**
  - `s5000` = `kv-ptr-adv.uorbfy04` (`ef63baca…`);
  - `ablated` = `kv-ptr-adv-ablated.uorbfy04` (`7aa53aa2…`), claude-477's `gate0b-ablate --target copy` of it, gate 0, 0 on P, Q and `m2-fresh256`;
  - `nokv` = claude-466's file (`1ed60d17…`), the no-read floor.
  - No training. No other file is scored on this panel, before or after.
- **Scoring kit:**
  - claude-469's CUDA rebuild of claude-468's kit, `butterfly-v4` `3b9f59a3…` (source `80864529`), whose `fresh256-replay` takes `--pin-inputs`, `--pin-labels` and `--panel-name`;
  - claude-468's `uor-chat` (`21323895…`).
  - **Kit identity first:** before any sealed row is read, `run-blind.sh` replays `s5000` on `m2-fresh256` with this kit and refuses to go on (exit 13) unless it gives claude-477's digest (`64faae4f…`, recorded in claude-477's `evidence/run1/summary.json` and `evidence/m1-laptop/m1.json`), 72 pairs, 197 complete, gates checked and 0 GPU diffs.
  - This kit writes no head count (one read head), so `gates_checked` and `positions > 0` stand in for claude-476's four-head check.
- **Every row** goes through the replay (`--gpu`, 0 token, read and gate diffs; gates checked for the gated files) and the ordinary client, and the two must agree on text and stop. `run-blind.sh` refuses a report that does not name `claude-478-sealed` with the sealed panel's two shas.
- **Measures:** pairs, complete, `no_memory`, `role_swapped`, and the per-wording table ([`wording.jq`](../../claude-468/gate0h/wording.jq): asked, other, acknowledgement, neither).
- **Overlap count (counts only, approximate):** the distinct panel turns and questions that occur verbatim in the v2-noack training file. Reported, not gated; the gate is `check.sh` at draw time.
- **Blindness:** `run-blind.sh` prints only the verdict, the counts and the overlap counts. Per-row files are read after the verdict, for the REPORT.
- **GPU:** `run-blind.sh` refuses to start if any other process is on the GPU or less than 16 GB is free.
- **M1 (laptop, after the Wick run; `verdict.json` says `m1_digest: "pending"` until this closes):**
  - `butterfly-v4` without `cuda`, built from this branch with the integer crate from `6f670c82`. claude-477 used this build, and it gave claude-477's digest.
  - `uor-chat` from `6f670c82` (`--features chat-client,butterfly-v4-client`).
  - `fresh256-replay` on `s5000` and the sealed copy, with the two pins and `--panel-name claude-478-sealed`: its `replay_digest` must equal Wick's.
  - `fresh-client.sh` with the laptop `uor-chat`: `[k, reply, stop]` must be byte-identical (`cmp`) to Wick's.
  - The laptop replay's decode tok/s is the reported speed.

## 4. Predictions and decision rules (set before the panel exists)

| Measure on the sealed panel | `s5000` | ablated | `nokv` |
|---|---|---|---|
| pairs | 15–60/128 | 0 | 0 |
| complete | 110–220/256 | 0 | 0 |
| `role_swapped` complete | ≤ 70 | 0 | 0 |
| `no_memory` complete | 0 | 0 | 0 |
| acknowledgement replies | ≤ 4/256 | — | — |

The range is wide on purpose. The blind precedents kept between a quarter and a half of their development pairs:

| Precedent | Development pairs | Blind pairs |
|---|---|---|
| claude-468 `s5000` (claude-469) | 105 | 51 |
| claude-471 `s5000` (claude-473) | 60 | 15 |
| claude-474 `s2000` (claude-476) | 75 | 22 |

1. **Instrument first (L-007).** The run is read only if all of these hold; anything else is an instrument failure, never a model result:
   - every input is on its pin, the panel's two included;
   - the kit-identity check passed;
   - the panel is 256 rows in `k` order, and rows 2i and 2i+1 share every told turn and ask different questions (128 pairs);
   - the exported conversations are the panel's own turns;
   - 0 GPU diffs;
   - the client equals the replay on every scored row;
   - the ablated gate is 0;
   - the M1 digest and client replies equal Wick's.
   - No verdict is quoted to the owner before M1 has closed.
2. **M2 PASS.** All of these, on `s5000`:
   - pairs ≥ 52/128;
   - `role_swapped` complete ≤ a quarter of active complete;
   - `no_memory` complete = 0;
   - the ablated file: 0 pairs and 0 complete;
   - `nokv`: 0 pairs and 0 complete.
   - Then stop and propose the M2 decision card for the owner.
3. **Below 52:** report the per-wording breakdown (asked, other fact, acknowledgement, neither) and stop. This unit proposes no data change.
4. **Pairs ≥ 52 but a control off:** report it as not a pass, with the control numbers, and stop.
5. **Whatever the outcome:** the exact blind pair count is reported against 52/128 first. The panel is spent after this one read: no file is scored on it again, and no training reads it.
6. **Every number is reported:** pairs, complete, `role_swapped`, `no_memory`, acknowledgements, the overlap counts and tok/s.

## 5. Rival explanations and falsifiers

- **R1: the acknowledgement failure is gone blind too** (owner: "removing the 55-row 'Noted.' failure").
  - Supported: `s5000` gives ≤ 4 acknowledgement replies of 256.
  - Falsified: more than 10. The shortcut would then live outside the `ack` dialogs, though claude-477's ablated file says otherwise on `m2-fresh256`.
- **R2: the read follows a cue word, not the slot.** On `m2-fresh256`, three job wordings went mostly to the home fact.
  - Supported: blind other-fact misses cluster, at 15 or more rows each, on two or fewer wordings, read after the verdict as [claude]'s reading.
  - Falsified: misses spread over most wordings.
  - Between the two (misses at 15 or more rows on three or four wordings): reported as "partly clustered", neither supported nor falsified.
- **R3: home strong, job weak, as on development.**
  - Supported: home own-fact rate ≥ 85% and job own-fact rate at least 20 points lower.
  - Falsified: home own-fact rate below 85%, or job within 20 points of home.
- **R4: the 72 is mostly selection on the development panel.**
  - Supported: `s5000` keeps under 40% of its 72 development pairs (fewer than 29/128).
- **Abandon condition (owner):** whatever the outcome, this unit reports and stops. It runs no variant and retrains nothing.

## 6. Budget

- Wick only, $0, no pod (D94).
- Draw: one subagent, minutes. Kit identity and blind scoring of three files: about 15 minutes. No training.
- A completion watcher is armed on the run.

TEST FITNESS: FIT (claude-478 non-author reviewer, fresh context, 2026-12-03, head b5e72381. No blockers. Should-fixes applied before the draw: A, the kit-identity check's field names (`replay_digest`, `arms.active.pairs_both_complete_distinct`) confirmed against claude-477's own replay JSON on Wick, and the digest's record cited; B, the kit-identity check now also requires `gates_checked` and `positions > 0`. This kit writes no `heads` field, so `heads == 1` cannot be pinned; this is stated in §3. C, R3 has a falsifier. Nits applied: the m2-fresh256 files are written to `inputs.sha256`; R2's in-between case is classed. The ORDER's 4 → 64 → 72 rests on claude-477's committed `verdict.json` (`m2_pairs.s2000` 4), which reaches `main` with #4432.)
