# Pre-registration sheet: Gate 0l, one blind M2 read of claude-471's frozen `s5000` on a newly drawn sealed panel, scored through `uor-chat` (`claude-473`)

Lab: claude. Date: 2026-12-02 (UTC). Order: [ORDER.md](../ORDER.md). Owner approval: quoted verbatim in the ORDER, 2026-12-02T13:01:05Z.

## 1. Why this run now

- claude-471 (Arm A) trained `kv-ptr-adv` from `f0` for 5,000 steps on the v3 mix with token embeddings and trunk layers 0–3 frozen. Its final file `s5000` (`e820d913…101f`) scored on `m2-fresh256` through the ordinary client:
  - 60/128 pairs and 187/256 complete;
  - `role_swapped` 52, `no_memory` 0, ablated 0, `nokv` 0.
  - The "current" job wordings recovered (73/84 own fact), but the "now" job wordings fell to 3/44.
- `m2-fresh256` is a development panel: v2 and v3 were written after reading failures on it.
- **The owner's release:** freeze `s5000` and read it once, blind, on a panel a blind fresh-context agent draws; no retraining first. The bar is the M2 bar: 52/128 pairs with `role_swapped` ≤ complete/4 and `no_memory`, ablated and `nokv` all 0.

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

- **Panel:** drawn by a blind fresh-context agent of claude, a **same-lab draw**, open to a later cross-lab audit (§5.5).
  - **The drawer's view.** It receives only [../draw/DRAW-BRIEF.md](../draw/DRAW-BRIEF.md) and works only in `~/work/claude/c473/draw/` on Wick. It never sees `s5000`, claude-468 to claude-472's work, `gate0f_data.rs`, the training files, `m2-fresh256`, its generator's source or any earlier panel.
  - **What it writes:** 34 new multi-word values and 12 question wordings of its own, 6 for the job and 6 for the home.
  - **Shape:** 256 question rows, 128 pairs, the five strata of `m2-fresh256`, the same `inputs.json` + `labels.json` schema, built by the `m2-fresh256` generator with `--literals` (claude-469). Told turns keep the generator's fixed forms; only values and questions are new.
  - **Generator binary:** claude-469's `m2-fresh-heldout-panel-instrument` (`9fd248fc…`, built at `32a393dc`), the one that sealed claude-469's panel. `main` no longer builds it (`uor-r4-integer` fails to compile at `1d514204`), and `main`'s generator lost the `--encode` mode `check.sh` uses for token-length hints. `check.sh` pins it.
  - **Tokenizer:** the generator's `tokenizer.json` (`d36d3e87…`) encodes identically to the serving `a9fb13f7…` (claude-469 checked this section by section; they differ only in the decoder block).
  - **Disjointness, fail-closed, before the generator runs** ([../draw/check.sh](../draw/check.sh), claude-470's unused check with this unit's paths). It refuses:
    - any value word found, whole word and any case, in `gate0f_data.rs` (v1, v2 and v3 tables), the `m2-fresh256` generator (its 34 literals and 12 questions), the historical curricula, claude-451's two drawn sets or claude-469's sealed literals;
    - any value found as a whole phrase in the v1, v2 or v3 training file (v3 = `03987e05…`, the file `s5000` trained on);
    - any wording that names a word of a value;
    - any wording found, lower-cased and without its final mark, inside `gate0f_data.rs`, the training files, the `m2-fresh256` generator or claude-469's literals;
    - any check that cannot run: a missing reference file, or a jq or grep error.
    - The generator then adds exact, n-gram and edit-distance disjointness against the 74 historical and 34 `m2-fresh256` literals, balance, the token budget, seals, and a refusal of any `m2-fresh256` question.
  - **Pins:** on acceptance, `check.sh` makes `sealed/inputs.json`, `sealed/labels.json` and `literals.json` read-only and prints their sha256, the source commit and the generator's sha256. The drawer reports only those and its run counts. The shas go into [`run-blind.sh`](run-blind.sh) and this sheet in a reviewed commit; until then `run-blind.sh` refuses to start.
    - **Pinned, from the drawer's report and checked by sha on Wick (2026-12-02):**
      - `inputs.json` `93460951b3e4f031ec0f9dc773d22e9379b251587f57922a4381b44196475887`;
      - `labels.json` `9a946bde9b9b4ad77fe6c572d922219a66a69dace5587e283c50f59df0e10caa`;
      - `literals.json` `8893bb75625189f4ad5ad5128547af55767cc7a79dbe73fa7faf82c3db2ae4c9`;
      - source commit `1d514204a4e03ba0737070021e8fc34e719e8c5f` (reference files), check.sh at `b2271a5a`, generator `9fd248fc…`.
    - 256 rows, accepted on the drawer's 11th run of `check.sh`: 8 refused before the generator (word collisions, then two wordings found in older data), 2 refused by the generator on the token budget (140/128, 129/128); `attempts.txt` holds 3 lines, one more than the generator refusals the drawer named; it is read by count only, to stay blind.
- **Files, frozen, from claude-471's run1 on Wick:**
  - `s5000` = `kv-ptr-adv.uorbfy04` (`e820d913…101f`);
  - `ablated` = claude-471's `gate0b-ablate --target copy` of it (`g` = 0, `ffa9f617…`);
  - `nokv` = claude-466's file (`1ed60d17…`), the no-read floor.
  - No training. No other file is scored on this panel, before or after.
- **Scoring:** claude-471's CUDA `butterfly-v4` (`284a1722…`), whose `fresh256-replay` takes `--pin-inputs`, `--pin-labels` and `--panel-name` (claude-469), and claude-468's `uor-chat` (`21323895…`), built at a working commit (the owner's step 3: `main`'s tokenizer crate does not build). `run-blind.sh` is claude-470's unused `run-blind.sh` with this unit's paths and pins, plus a pin on `wording.jq` (`b5c90e2c…`).
  - Every row goes through the replay (`--gpu`, 0 token, read and gate diffs) and the ordinary client; the two must agree on text and stop.
  - The replay names the panel and the pins it read; `run-blind.sh` refuses a report that does not name `claude-473-sealed` with the sealed panel's two shas.
  - The panel reports pairs, complete, `no_memory` and `role_swapped` (computed by `fresh256-replay` from the panel itself), plus the per-wording table ([`wording.jq`](../../claude-468/gate0h/wording.jq)).
- **Overlap count (counts only, approximate):** distinct panel turns and distinct panel questions that occur verbatim in the v3 training file. Reported, not gated: the gate on overlap is `check.sh` at draw time, which refuses any value or wording found in v1, v2, v3 or the older panels, against pinned copies of those files. The told-turn forms are the generator's fixed ones and may occur in v3, so the turn count can be above 0 without a leak.
- **Blindness:** `run-blind.sh` prints only the verdict, the counts and the overlap counts. Every jq that reads panel text writes its errors to `panel-jq.err`; a failure prints a fixed line. The per-row files are read after the verdict, for the REPORT.
- **GPU:** `run-blind.sh` refuses to start if any other process is on the GPU or less than 16 GB is free.
- **M1 (laptop, after the Wick run; `run-blind.sh` cannot see the laptop, so its `verdict.json` says `m1_digest: "pending"` and `instrument_complete: false` until this closes):**
  - binaries built on the laptop at the commits Wick's were built from: `butterfly-v4` (no `cuda`) at claude-471's `7e8f0161`, `uor-chat` (`--features chat-client,butterfly-v4-client`) at claude-468's `8ec7cf27`;
  - `butterfly-v4 fresh256-replay --unit claude-473 --ckpt s5000 --inputs/--labels <sealed copy> --pin-inputs/--pin-labels <the two pins> --panel-name claude-473-sealed --tokenizer a9fb13f7… --out … --conv-dir …`: its `replay_digest` must equal Wick's `s5000` digest in `summary.json`;
  - `fresh-client.sh` with the laptop `uor-chat` on those conversations: `[k, reply, stop]` must be byte-identical (`cmp`) to Wick's `s5000-fresh-client-replies.json`;
  - the laptop replay's `decode_tok_per_s_x1000` is the reported M1 speed.

## 4. Predictions and decision rules (set before the panel exists)

| Measure on the sealed panel | `s5000` | ablated | `nokv` |
|---|---|---|---|
| pairs | 15–80/128 | 0 | 0 |
| complete | 80–200/256 | 0 | 0 |
| `role_swapped` complete | ≤ 60 | 0 | 0 |
| `no_memory` complete | 0 | 0 | 0 |

The range is wide on purpose. claude-468's file went from 105/128 on the development panel to 51/128 blind; claude-471's file starts at 60 on the development panel, and it picks job versus home from one cue word, which a fresh panel's wordings may or may not carry.

1. **Instrument first (L-007).** The run is read only if all of these hold; anything else is an instrument failure, never a model result:
   - every input is on its pin, the panel's two included;
   - the panel is 256 rows in `k` order, and rows 2i and 2i+1 share every told turn and ask different questions (128 pairs);
   - the exported conversations are the panel's own turns;
   - 0 GPU diffs;
   - the client equals the replay on every scored row;
   - the ablated gate is 0;
   - the M1 digest equals Wick's.
2. **M2 PASS.** All of these, on `s5000`:
   - pairs ≥ 52/128;
   - `role_swapped` complete ≤ a quarter of active complete;
   - `no_memory` complete = 0;
   - the ablated file: 0 pairs and 0 complete;
   - `nokv`: 0 pairs and 0 complete.
   - Then stop and propose the M2 decision card and the Studio catalog listing for the owner's sign-off.
3. **Below 52:** report the per-wording breakdown (asked, other fact, acknowledgement, neither) and stop. No `v4` data fix is proposed (owner).
4. **Pairs ≥ 52 but a control off:** report it as not a pass, with the control numbers, and stop.
5. **Whatever the outcome:** the exact blind pair count is reported against 52/128 first. The panel is spent after this one read; no file is scored on it again, and no training reads it.
6. Every number is reported: pairs, complete, ablation drop, `role_swapped`, `no_memory`, the overlap counts and tok/s.

## 5. Rival explanations and falsifiers

- **R1: `s5000` reads the asked slot for any phrasing of it.** Supported by a pass with most wordings near their pair mates' rate. Falsified by a fail with misses spread over many wordings.
- **R2: one cue word decides the slot.** On the development panel the job/home choice followed one word ("current" in claude-470, "now" in claude-471). Supported if the other-fact misses cluster on wordings that carry, or lack, such a cue word, read from the per-wording table after the verdict and marked as claude's reading.
- **R3: slot nouns decide** (claude-469: "address" got the job fact). Supported if the misses cluster on wordings whose noun is not one of v3's slot nouns.
- **Abandon condition (owner):** whatever the outcome, this unit reports and stops. It runs no variant, retrains nothing and proposes no data fix.

## 6. Budget

- Wick only, $0, no pod (D94).
- Draw: one subagent, minutes. Scoring three files through replay and client: about 15 minutes. No training.
- A completion watcher is armed on the run.

TEST FITNESS: FIT (claude-473 non-author reviewer, fresh context, 2026-12-02, on `1d514204`: no blockers. Should-fixes applied before the draw: the M1 commands and digest rule are named in §3 (1); `check.sh` pins v1 `473efa7b…`, v2 `d438b71c…`, v3 `03987e05…`, claude-469's literals `bec92324…` and the generator `9fd248fc…` (2); §3 says the draw-time check is the overlap gate and the run's counts are reported only (3). Nits: dead `PENDING_FREEZE` tests removed; `set -E` so a failure inside `fresh()` prints the fixed line. Not verified by the reviewer: Wick-side shas, checked by `run-blind.sh` itself.)
