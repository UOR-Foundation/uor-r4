# Pre-registration sheet: Gate 0o, one blind M2 read of claude-474's frozen `s2000` on a newly drawn sealed panel, scored through `uor-chat` (`claude-476`)

Lab: claude. Date: 2026-12-03 (UTC). Order: [ORDER.md](../ORDER.md). Owner approval: quoted verbatim in the ORDER, 2026-12-03T00:43:12Z.

## 1. Why this run now

- claude-474 trained four-head `kv-ptr-adv` from `fa` for 5,000 steps on the v3 mix. Its snapshot `s2000` (`41fedee0…fa94`) scored on `m2-fresh256` through the ordinary client:
  - 75/128 pairs and 201/256 complete;
  - `role_swapped` 35, `no_memory` 0;
  - both the "current" job wordings (53/84 own fact) and the "now" job wordings (34/44) answered.
- claude-474 then went on to `s5000`, which overfit, so `s2000` was never read blind. claude-475 (English replay) did not beat it: 0 pairs at every snapshot.
- `m2-fresh256` is a development panel: v2 and v3 were written after reading failures on it, and `s2000` was picked on it.
- **The owner's release:** controls on `s2000` first (step 1 of the ORDER, [controls.sh](controls.sh)); if the ablated copy and `nokv` are both 0, draw one fresh blind panel and score `s2000` once against the M2 bar: ≥ 52/128 pairs, `role_swapped` ≤ complete/4, `no_memory` 0.

## 2. The real conversation (what must be answered)

The shape of every pair on the new panel (values and wordings are the drawer's, unseen by the top session):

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

A pair counts only when both questions get their own complete answer, distinct from each other.

## 3. Design

- **Controls first (ORDER steps 1–3).** `controls.sh` scores `s2000`, `s2000-ablated` and `nokv` on P, Q and `m2-fresh256` with claude-474's own binaries. `s2000`'s three replay digests must be claude-474's recorded ones (P `5f492f44…2452`, Q `a8d9e768…3d33`, `m2-fresh256` `5e151019…9279`). If `s2000-ablated` or `nokv` gives any pair, complete answer or P/Q fact hit, no panel is drawn.
- **Panel:** drawn by a blind fresh-context agent of claude, a **same-lab draw**, open to a later cross-lab audit (§5.5).
  - **The drawer's view.** It receives only [../draw/DRAW-BRIEF.md](../draw/DRAW-BRIEF.md) and works only in `~/work/claude/c476/draw/` on Wick. It never sees `s2000`, claude-468 to claude-475's work, `gate0f_data.rs`, the training files, `m2-fresh256`, its generator's source or any earlier panel.
  - **What it writes:** 34 new multi-word values and 12 question wordings of its own, 6 for the job and 6 for the home.
  - **Shape:** 256 question rows, 128 pairs, the five strata of `m2-fresh256`, the same `inputs.json` + `labels.json` schema, built by the `m2-fresh256` generator with `--literals` (claude-469). Told turns keep the generator's fixed forms; only values and questions are new.
  - **Generator binary:** claude-469's `m2-fresh-heldout-panel-instrument` (`9fd248fc…`), the one claude-469 and claude-473 used. `check.sh` pins it.
  - **Disjointness, fail-closed, before the generator runs** ([../draw/check.sh](../draw/check.sh), claude-473's check with this unit's paths). It refuses:
    - any value word found, whole word and any case, in `gate0f_data.rs`, the `m2-fresh256` generator, the historical curricula, claude-451's two drawn sets, **claude-469's or claude-473's sealed literals** (`bec92324…`, `8893bb75…`);
    - any value found as a whole phrase in the v1, v2 or v3 training file (v3 = `03987e05…`, the file `s2000` trained on);
    - any wording that names a word of a value;
    - any wording found, lower-cased and without its final mark, inside `gate0f_data.rs`, the training files, the `m2-fresh256` generator or either earlier sealed literals file;
    - any check that cannot run: a missing reference file, or a jq or grep error.
    - The generator then adds exact, n-gram and edit-distance disjointness, balance, the token budget, seals, and a refusal of any `m2-fresh256` question.
  - **Pins:** on acceptance, `check.sh` makes `sealed/inputs.json`, `sealed/labels.json` and `literals.json` read-only and prints their sha256. The drawer reports only those and its run counts. The shas go into [`run-blind.sh`](run-blind.sh) and this sheet in a reviewed commit; until then `run-blind.sh` refuses to start (`PENDING_DRAW`).
    - **Pinned, from the drawer's report and checked by sha on Wick (2026-12-03):**
      - `inputs.json` `a2d8aa9051706f38c6fb91e77d8e406f33b1b0a9d59796ea631a0b8ad8b2fbb6`;
      - `labels.json` `0c8044b9e529f5adb6ccdc2783d0371df7d1da245221d167b239b9ab4e969528`;
      - `literals.json` `f76df98476f69d263a806d555d620001729390ef08fc7b5eca3ebb79bc50d0f8`;
      - reference files from this unit's source at `ec49015c6`, `check.sh` `bc398567…4a05` (the drawer checked it before its first run), generator `9fd248fc…`. All three files read-only on Wick.
    - 256 rows, accepted on the drawer's 21st run of `check.sh`: 15 refused before the generator (value words or wordings already in older material, and one wrong word count), 5 refused by the generator on the token budget. The drawer's limit was 20 runs; its 20th repeated its 19th on unchanged input to see a refusal line its own output filter had cut, so 20 distinct drafts were checked. `attempts.txt` holds 5 lines, equal to the generator refusals. Read by count only, to stay blind.
- **Ablated pin:** `s2000-ablated.uorbfy04` `8f0b94a8…7d80`, from the controls run (gate 0, 0 pairs, 0 complete, 0 P/Q hits).
- **Files, frozen, from claude-474's run1 on Wick:**
  - `s2000` = `kv4-s2000.uorbfy04` (`41fedee0…fa94`);
  - `ablated` = `controls.sh`'s `gate0b-ablate --target copy` of it (gate 0), its sha pinned in `run-blind.sh` from the controls run (until then it refuses: `PENDING_CONTROLS`);
  - `nokv` = claude-466's file (`1ed60d17…e1c0`), the no-read floor.
  - No training. No other file is scored on this panel, before or after.
- **Scoring:** claude-474's CUDA `butterfly-v4` (`36996ed4…0cc4`) and `uor-chat` (`bc1eb3f9…7614`), built at `db7a7ed0` with the integer crate from `6f670c82` (`main`'s does not compile). `fresh256-replay` takes `--pin-inputs`, `--pin-labels` and `--panel-name` (claude-469).
  - Every row goes through the replay (`--gpu`, four heads, 0 token, read and gate diffs) and the ordinary client; the two must agree on text and stop.
  - `run-blind.sh` refuses a report that does not name `claude-476-sealed` with the sealed panel's two shas, or whose GPU block does not show `gates_checked` and four heads (except `nokv`, which has no gate).
  - The panel reports pairs, complete, `no_memory` and `role_swapped`, plus the per-wording table ([`wording.jq`](../../claude-468/gate0h/wording.jq)).
- **Overlap count (counts only, approximate):** distinct panel turns and questions that occur verbatim in the v3 training file. Reported, not gated; the gate is `check.sh` at draw time.
- **Blindness:** `run-blind.sh` prints only the verdict, the counts and the overlap counts. Per-row files are read after the verdict, for the REPORT.
- **GPU:** `run-blind.sh` refuses to start if any other process is on the GPU or less than 16 GB is free.
- **M1 (laptop, after the Wick run; `verdict.json` says `m1_digest: "pending"` until this closes):**
  - binaries built on the laptop from claude-474's Wick source tree (`db7a7ed0` + integer `6f670c82`): `butterfly-v4` without `cuda` (`c035a78f…424a`), `uor-chat` with `--features chat-client,butterfly-v4-client` (`560d1453…b2fd`);
  - `butterfly-v4 fresh256-replay` on `s2000` and the sealed copy with the two pins and `--panel-name claude-476-sealed`: its `replay_digest` must equal Wick's;
  - `fresh-client.sh` with the laptop `uor-chat`: `[k, reply, stop]` byte-identical (`cmp`) to Wick's `s2000-fresh-client-replies.json`;
  - the laptop replay's decode tok/s is the reported M1 speed.

## 4. Predictions and decision rules (set before the panel exists)

| Measure on the sealed panel | `s2000` | ablated | `nokv` |
|---|---|---|---|
| pairs | 25–80/128 | 0 | 0 |
| complete | 100–210/256 | 0 | 0 |
| `role_swapped` complete | ≤ 60 | 0 | 0 |
| `no_memory` complete | 0 | 0 | 0 |

The range is wide on purpose. claude-468's file went from 105/128 on its development panel to 51/128 blind; claude-473's read of claude-471's `s5000` is the other blind precedent. `s2000` was chosen as the best of five snapshots on `m2-fresh256`, so some of its 75 is selection.

1. **Instrument first (L-007).** The run is read only if all of these hold; anything else is an instrument failure, never a model result:
   - every input is on its pin, the panel's two included;
   - the panel is 256 rows in `k` order, rows 2i and 2i+1 share every told turn and ask different questions (128 pairs);
   - the exported conversations are the panel's own turns;
   - 0 GPU diffs on all four heads;
   - the client equals the replay on every scored row;
   - the ablated gate is 0;
   - the M1 digest equals Wick's.
2. **M2 PASS.** All of these, on `s2000`:
   - pairs ≥ 52/128;
   - `role_swapped` complete ≤ a quarter of active complete;
   - `no_memory` complete = 0;
   - the ablated file: 0 pairs and 0 complete;
   - `nokv`: 0 pairs and 0 complete.
   - Then stop and propose the M2 decision card for the owner ("if it passes, M2 is done" is the owner's call on the result).
3. **Below 52:** report the per-wording breakdown (asked, other fact, acknowledgement, neither) and stop. The owner uses it to spec the next run (assistant-only, token-balanced replay); this unit proposes no data change.
4. **Pairs ≥ 52 but a control off:** report it as not a pass, with the control numbers, and stop.
5. **Whatever the outcome:** the exact blind pair count is reported against 52/128 first. The panel is spent after this one read; no file is scored on it again, and no training reads it.
6. Every number is reported: pairs, complete, ablation drop, `role_swapped`, `no_memory`, the overlap counts and tok/s.

## 5. Rival explanations and falsifiers

- **R1: `s2000` reads the asked slot for any phrasing of it.** Supported by a pass with at least 10 of the 12 wordings within 15 points of the mean own-fact rate of their slot. Falsified by a fail with misses spread over many wordings.
- **R2: one cue word decides the slot.** claude-470 and claude-471 followed one word ("current", "now"); `s2000` answered both on the development panel. Supported if the other-fact misses cluster on wordings that carry, or lack, such a cue word, read after the verdict and marked as claude's reading.
- **R3: slot nouns decide** (claude-469: "address" got the job fact). Supported if the misses cluster on wordings whose noun is not one of v3's slot nouns.
- **R4: `s2000`'s 75 is mostly selection on the development panel.** Supported if `s2000` keeps under 40% of its 75 development pairs blind (fewer than 30/128). For scale, claude-473 read claude-471's `s5000` at 15/128 blind against 60 on the development panel (25%).
- **Abandon condition (owner):** whatever the outcome, this unit reports and stops. It runs no variant and retrains nothing.

## 6. Budget

- Wick only, $0, no pod (D94).
- Controls: about 15 minutes. Draw: one subagent, minutes. Blind scoring of three files: about 15 minutes. No training.
- A completion watcher is armed on each run.

TEST FITNESS: FIT (claude-476 non-author reviewer, fresh context, 2026-12-03, on `a18dcdc2`: no blockers. Should-fixes applied before the draw: R1 and R4 given numeric falsifiers (§5). Nit applied: a grep error in the overlap count now aborts `run-blind.sh` (exit 12) instead of counting as "not in the file". The reviewer did not reach `controls.sh` or `draw/check.sh`; [claude] checked the sheet's claims on both at the same head: `controls.sh` pins `s2000`'s three claude-474 digests and computes `CONTROLS_ZERO` over the ablated and `nokv` counts; `check.sh` pins claude-473's literals `8893bb75…` and the generator `9fd248fc…`, includes them in the value and wording checks, and makes the three sealed files read-only. Same-lab draw: disclosed here and to be repeated in the REPORT.)
