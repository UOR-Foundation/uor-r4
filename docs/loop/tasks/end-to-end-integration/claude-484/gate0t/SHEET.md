# Pre-registration sheet: Gate 0t, one blind M2 read of claude-483's `s100` on a newly drawn sealed panel, scored through `uor-chat` (`claude-484`)

Lab: claude. Date: 2026-12-04 (UTC). Order: [ORDER.md](../ORDER.md). Owner approval: quoted verbatim in the ORDER, 2026-12-04T08:53:31Z.

## 1. Why this run now

- **claude-483** trained claude-468's `s5000` on for 200 steps, with its trained read kept (`--resume-kv`), on claude-477's `v2-noack` data at a flat rate of 256. Its `s100` (`f2f33002…`), on `m2-fresh256` through the ordinary client:
  - 106/128 pairs and 234/256 complete;
  - `role_swapped` 22, 0 acknowledgement replies with the read active;
  - with the read ablated, 20/84 imperatives acknowledged (claude-468's file: 64/84; the owner's dev-only bar: ≤ 5);
  - on claude-479's four spent panels: job rows 392/512, home rows 438/512, synonym rows 128/148, spent pairs 255/512.
- **The blind precedents:** claude-469 read claude-468's `s5000` at 51/128, one under the bar. claude-478 read claude-477's `s5000` at 7/128.
- **The owner's release:** spend one blind read on `s100` to test it against the M2 bar.
- `m2-fresh256` is a development panel. `s100` was chosen on it and on the four spent panels as the best of five snapshots, so its development counts carry selection.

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
  - **The drawer's view.** It receives only [../draw/DRAW-BRIEF.md](../draw/DRAW-BRIEF.md) and works only in `~/work/claude/c484/draw/` on Wick. It never sees `s100`, claude-468's to claude-483's work, `gate0f_data.rs`, the training files, `m2-fresh256`, its generator's source or any earlier panel.
  - **What it writes:** 34 new multi-word values and 12 question wordings of its own, 6 for the job and 6 for the home.
  - **Shape:** 256 question rows, 128 pairs, the five strata of `m2-fresh256`, and the same `inputs.json` + `labels.json` schema. The `m2-fresh256` generator builds it with `--literals` (claude-469), using claude-469's generator binary (`9fd248fc…`).
  - **Disjointness, fail-closed, before the generator runs** ([../draw/check.sh](../draw/check.sh), claude-478's check with two additions, both pinned: claude-478's sealed literals `55b5c047…` and the v4 training file `0be42882…`). It refuses:
    - any value word found, as a whole word in any case, in `gate0f_data.rs` (from this unit's source, `484406762`, which holds v4's word tables), the `m2-fresh256` generator, the historical curricula, claude-451's two drawn sets, or the sealed literals of claude-469 (`bec92324…`), claude-473 (`8893bb75…`), claude-476 (`f76df984…`) or claude-478 (`55b5c047…`);
    - any value found as a whole phrase in the v1, v2, v2-noack, v3 or v4 training file;
    - any wording that names a word of a value;
    - any wording found, lower-cased and without its final mark, inside `gate0f_data.rs`, the training files, the generator or any of the four sealed literals files;
    - any check that cannot run: a missing reference file, a reference off its pin, or a jq or grep error.
    - The generator then adds exact, n-gram and edit-distance disjointness, balance, the token budget and the seals, and refuses any `m2-fresh256` question.
  - **Pins:** on acceptance, `check.sh` makes `sealed/inputs.json`, `sealed/labels.json` and `literals.json` read-only and prints their sha256. The drawer reports only those and its run counts. The shas go into `run-blind.sh` and this sheet in a reviewed commit. Until then `run-blind.sh` refuses to start (`PENDING_DRAW`, exit 11).
    - **Pinned, from the drawer's report and checked by sha on Wick (2026-12-04):**
      - `inputs.json` `8314f26b49478aebc575923748f2f6f83fe01fd61589e97f4fbcfaceeeb8cb30`;
      - `labels.json` `57d9d5311b47fe25a6cf829ac0819e5e6658a3f14cb43174338330cb2c951345`;
      - `literals.json` `1b409d2d24b0795e5b3c4a06f731fc104420699dfc18f5490a21de49dfc93819`;
      - reference files from this unit's source at `484406762`, `check.sh` `e0671b68…` (the same on Wick as committed), generator `9fd248fc…`. All three files are read-only on Wick.
    - 256 rows, accepted on the drawer's 16th run of `check.sh`. The drawer reports that 12 runs stopped before the generator (value words or wordings already in older material, four wordings naming a value word) and 4 at the generator's token budget; `attempts.txt` holds 4 lines. The top session read these by count only, to stay blind.
- **Files, frozen, from claude-483's run1 on Wick:**
  - `s100` = `kv-ptr-adv-s100.uorbfy04` (`f2f33002…`);
  - `ablated` = `kv-ptr-adv-s100-ablated.uorbfy04` (`f74192ed…`), claude-483's `gate0b-ablate --target copy` of it: gate 0, and 0 complete on P, Q and `m2-fresh256`;
  - `nokv` = claude-466's file (`1ed60d17…`), the no-read floor.
  - No training. No other file is scored on this panel, before or after.
- **Scoring kit:**
  - claude-469's CUDA rebuild of claude-468's kit, `butterfly-v4` `3b9f59a3…` (source `80864529`), whose `fresh256-replay` takes `--pin-inputs`, `--pin-labels` and `--panel-name`;
  - claude-468's `uor-chat` (`21323895…`).
  - **Kit identity first:** before any sealed row is read, `run-blind.sh` replays `s100` on `m2-fresh256` with this kit and refuses to go on (exit 13) unless it gives claude-483's digest (`8f280bc4…`, recorded in claude-483's `evidence/m1-laptop/m1.json`), 106 pairs, 234 complete, `gates_checked`, `positions > 0` and 0 GPU diffs. A precheck by hand on Wick (2026-12-04, before this sheet) gave exactly these.
- **Every row** goes through the replay (`--gpu`, 0 token, read and gate diffs; gates checked for the gated files) and the ordinary client, and the two must agree on text and stop. `run-blind.sh` refuses a report that does not name `claude-484-sealed` with the sealed panel's two shas.
- **Measures:** pairs, complete, `no_memory`, `role_swapped`, and the per-wording table ([`wording.jq`](../../claude-468/gate0h/wording.jq): asked, other, acknowledgement, neither).
- **Overlap count (counts only, approximate):** the distinct panel turns and questions that occur verbatim in the v2-noack, v2 or v4 training file. Reported, not gated; the gate is `check.sh` at draw time.
- **Blindness:** `run-blind.sh` prints only the verdict, the counts and the overlap counts. Per-row files are read after the verdict, for the REPORT.
- **GPU:** `run-blind.sh` refuses to start if any other process is on the GPU or less than 16,000 MiB is free.
- **M1 (laptop, after the Wick run; `verdict.json` says `m1_digest: "pending"` until this closes):**
  - a `butterfly-v4` build without `cuda` whose `fresh256-replay` takes the three pin flags, as in claude-478's M1 (its `evidence/m1-sealed.json` names the build); checked before use;
  - `uor-chat` with `--features chat-client,butterfly-v4-client`;
  - `fresh256-replay` on `s100` and the sealed copy, with the two pins and `--panel-name claude-484-sealed`: its `replay_digest` must equal Wick's;
  - `fresh-client.sh` with the laptop `uor-chat`: the client folder must be byte-identical to Wick's;
  - the laptop replay's decode tok/s is the reported speed.

## 4. Predictions and decision rules (set before the panel exists)

| Measure on the sealed panel | `s100` | ablated | `nokv` |
|---|---|---|---|
| pairs | 10–65/128 | 0 | 0 |
| complete | 100–230/256 | 0 | 0 |
| `role_swapped` complete | ≤ 70 | 0 | 0 |
| `no_memory` complete | 0 | 0 | 0 |
| acknowledgement replies | ≤ 4/256 | — | — |

The range is wide on purpose. The blind precedents kept between a tenth and a half of their development pairs:

| Precedent | Development pairs | Blind pairs |
|---|---|---|
| claude-468 `s5000` (claude-469) | 105 | 51 |
| claude-471 `s5000` (claude-473) | 60 | 15 |
| claude-474 `s2000` (claude-476) | 75 | 22 |
| claude-477 `s5000` (claude-478) | 72 | 7 |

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
2. **M2 PASS.** All of these, on `s100`:
   - pairs ≥ 52/128;
   - `role_swapped` complete ≤ a quarter of active complete;
   - `no_memory` complete = 0;
   - the ablated file: 0 pairs and 0 complete;
   - `nokv`: 0 pairs and 0 complete.
   - Then stop and write the M2 decision card for the owner. The unit claims nothing; the owner decides.
3. **Below 52:** report the per-wording breakdown (asked, other fact, acknowledgement, neither) and stop. This unit proposes no data change, variant or retraining.
4. **Pairs ≥ 52 but a control off:** report it as not a pass, with the control numbers, and stop.
5. **Whatever the outcome:** the exact blind pair count is reported against 52/128 first. The panel is spent after this one read: no file is scored on it again, and no training reads it.
6. **Every number is reported:** pairs, complete, `role_swapped`, `no_memory`, acknowledgements, the overlap counts and tok/s.

## 5. Rival explanations and falsifiers

- **R1: the trained read finds the slot blind, as claude-468's did** (claude-469 made 51 with the read `s100` was trained on from).
  - Supported: pairs ≥ 45/128.
  - Falsified: pairs below 25/128, which would put `s100` with claude-473, claude-476 and claude-478 rather than claude-469.
  - 25–44 pairs: neither supported nor falsified.
- **R2: the 200 `v2-noack` steps cost claude-468's blind generality.** claude-477, trained from `f0` on `v2-noack`, made 7 blind.
  - Supported: pairs below 51 and other-fact misses above 30 of 256 (claude-469's `s5000`: 8 imperative + 22 question, its `evidence/run2/wording.json` `by_form`).
  - Falsified: pairs ≥ 51.
  - Pairs below 51 with other-fact misses at 30 or fewer: neither.
- **R3: the read follows a cue word, not the slot.** Counted from `wording.json` `by_wording` for `s100`, after the verdict, as [claude]'s reading.
  - Not applicable: fewer than 15 other-fact misses in all.
  - Supported: at least one and at most two wordings with 15 or more other-fact misses each.
  - Falsified: five or more such wordings.
  - Three or four such wordings, or none while the total is 15 or more: "partly clustered", neither supported nor falsified.
- **R4: the acknowledgement shortcut returns on unseen wordings.** The ablated trunk still acknowledges 20/84 dev imperatives. The count is the sum of `.ack` over `s100`'s `by_form` in `wording.json`.
  - Supported: more than 10 acknowledgement replies of 256 with the read active.
  - Falsified: 4 or fewer.
  - 5–10: neither.
- **R5: home strong, job weak.** A slot's own-fact rate is `asked / n` summed over the `by_wording` rows of that slot's six wordings for `s100` (each wording's slot is read from the panel's labels after the verdict).
  - Supported: home own-fact rate ≥ 85% and job own-fact rate at least 20 points lower.
  - Falsified: home own-fact rate below 85%, or job within 20 points of home.
- **Abandon condition (owner):** whatever the outcome, this unit reports and stops. It runs no variant and retrains nothing until the owner has inspected the breakdown.

## 6. Budget

- Wick only, $0, no pod (D94).
- Draw: one subagent, minutes. Kit identity and blind scoring of three files: about 15 minutes. No training.
- A completion watcher is armed on the run.

TEST FITNESS: FIT (claude-484 non-author reviewer, fresh context, 2026-12-04, head ca1a3f0d. No blockers. The script was diffed against claude-478's and holds only the intended renames. Should-fixes applied before the draw: R1 names its 25–44 band; R2 writes claude-469's 30 other-fact misses in and names its middle case; R3 is "not applicable" under 15 misses, needs at least one clustered wording to be supported and five to be falsified; R5 defines the own-fact rate. Nits applied: the GPU memory floor reads 16,000 MiB; R4 names where its count comes from. Records for the two pins the reviewer did not trace: v2 `d438b71c…` is in claude-468's `evidence/run1/kv-ptr-adv-train.json` (`data_sha256`); claude-483 names its binary `56575a69…` in its REPORT.)
