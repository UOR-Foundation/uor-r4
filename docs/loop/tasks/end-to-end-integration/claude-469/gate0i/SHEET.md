# Pre-registration sheet: Gate 0i, one blind M2 read of claude-468's frozen `s5000` on a sealed panel drawn by a blind fresh-context claude agent, scored through `uor-chat` (`claude-469`)

Lab: claude. Date: 2026-12-01 (UTC). Order: [ORDER.md](../ORDER.md). Owner approval: quoted verbatim in the ORDER, 2026-12-01T21:09:34Z and (release 2, the draw) 21:53:49Z.

## 1. Why this run now

- claude-468 trained `kv-ptr-adv` (claude-467's architecture) for 5,000 steps on wording-balanced data. Its final file `s5000` (`2770e0d0…4b66d`) scored on `m2-fresh256`, through the ordinary client:
  - 105/128 pairs and 233/256 complete;
  - `role_swapped` 22, `no_memory` 0, ablated 0, `nokv` 0.
- **`m2-fresh256` is a development panel since claude-468.** The v2 templates were written after reading claude-467's failing wordings on it. A pass there is not an M2 qualification.
- **The owner's releases:** freeze `s5000` and read it once, blind. Release 2 has a blind fresh-context claude agent draw the panel, since DeepSeek was reassigned. The bar is the M2 bar, 52/128 pairs with the controls low.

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

- **Panel (owner release 2):** drawn by a blind fresh-context agent of claude, a **same-lab draw**, open to a later cross-lab audit (§5.5).
  - **The drawer's view.** It received only [../draw/DRAW-BRIEF.md](../draw/DRAW-BRIEF.md) and worked only in `~/work/claude/c469/draw/` on Wick. It never saw:
    - `s5000`, claude-468's work, `gate0f_data.rs` or the training files;
    - `m2-fresh256` or its generator's source.
  - **What it wrote:** 34 new multi-word values and 12 question wordings of its own, 6 for the job and 6 for the home, with questions and requests mixed in its own proportion.
  - **Shape:** 256 question rows, 128 pairs (job and home), the five strata of `m2-fresh256` (`docs/labs/m2-fresh-heldout-panel/README.md` §3), the same `inputs.json` + `labels.json` schema.
  - **Built** by the `m2-fresh256` generator, extended so a literal file may carry the drawer's own wordings. The told turns keep the generator's fixed forms ("My current job is …", "I currently live in …" and the update forms). Only the values and the questions are new.
  - **Tokenizer:** the generator encodes with `tokenizer.json` `d36d3e87…`. It has the same vocabulary, merges, added tokens and pre-tokenizer as the serving `a9fb13f7…` (checked section by section on Wick). The two differ only in the decoder block, so the ids are identical.
  - **Disjointness, fail-closed, before the generator runs** ([../draw/check.sh](../draw/check.sh), committed with the brief before the draw). It refuses:
    - any value word found, whole word and any case, in `gate0f_data.rs` (it holds the v1 and v2 values), the `m2-fresh256` generator (its 34 literals and 12 questions), the historical curricula, or claude-451's two drawn sets;
    - any value found as a whole phrase in the v1 or v2 training file;
    - any wording that names a word of a value;
    - any wording found, lower-cased and without its final mark, inside `gate0f_data.rs`, the training files or the `m2-fresh256` generator;
    - any check that cannot run: a missing reference file, or a jq or grep error.
  - **Amended during the draw, before anything was sealed.** The first check refused every value word found anywhere in the training files, which hold most everyday English. The first drawer reached the generator once and was refused on the token budget: conversation 152/128, because rare words cost many tokens. It stopped at its context budget with nothing sealed. The training files are now checked by whole value phrase. Every other check stands, and the owner's "0 overlap with `gate0f_data.rs` (v1/v2) and `m2-fresh256`" is still checked word by word against the source of those values.
  - **FIT fixes applied before the draw finished** (non-author FIT, below):
    - wordings that name a value are refused;
    - jq and grep errors refuse;
    - an uncommitted nearest-phrase hint is dropped;
    - the source commit and the generator's sha256 are printed with the pins.
  - **The drawers.** The second drawer, also blind and fresh-context, finishes the first one's `literals.json` under the amended check. Neither drawer's words are seen by the top session.
    - The generator then adds its own checks: exact, n-gram and edit-distance disjointness against the 74 historical and 34 `m2-fresh256` literals; balance; the token budget; seals; and a refusal of any `m2-fresh256` question.
  - **Pins:** on acceptance, `check.sh` makes `sealed/inputs.json`, `sealed/labels.json` and `literals.json` read-only and prints their sha256. The drawer reports only those and its run counts. The shas are copied into [`run.sh`](run.sh) and this sheet in a reviewed commit; until then `run.sh` refuses to start. The top session never opens the panel's files or the drawer's transcript before the verdict.
    - **Pinned, from the second drawer's report and checked by sha on Wick (2026-12-01 ~22:35 UTC):**
      - `inputs.json` `ea1f93970f49b529c5a8e43f26a864c527fdb1023f9563dcc9789cc3a3d0def9`;
      - `labels.json` `22fe6c8a8eecb4a9a65592413603027dc5d8cadfcabc38e48c3388996a93efa8`;
      - `literals.json` `bec923242fcd23f8e469244368d7f9d0fa9cea7b772a197855a2872aacc0e68b`;
      - source commit `32a393dcbe80677bf1b52d64876fed65407124e2`;
      - generator binary `9fd248fc1a7ebe17774f337740cc0eb4ddfcbd2fb6b87db63504218b3cf63036`.
    - 256 rows, accepted on the second drawer's 11th check. Four generator refusals are in `attempts.txt`: the first drawer's budget refusal and three by the second drawer (130–133/128).
- **Files, frozen, from claude-468's run1 on Wick:**
  - `s5000` = `kv-ptr-adv.uorbfy04` (`2770e0d0…4b66d`);
  - `ablated` = claude-468's `gate0b-ablate --target copy` of it (`g` = 0, `c4914349…febe2`);
  - `nokv` = claude-466's file (`1ed60d17…e1c0`), the no-read floor.
  - No training. No other file is scored on this panel, before or after.
- **Scoring:** claude-468's `fresh()` ([`run.sh`](run.sh)) and `uor-chat` (`21323895…`). The CUDA kit is claude-468's, rebuilt at `20efb5a3` (`3b9f59a3…`), because of the run1 failure below.
  - **run1 was an instrument failure, before any score (L-007).** claude-468's kit (`ed3c5144…`) pins `m2-fresh256`'s two shas inside `load_cases`, so `fresh256-replay` refused the sealed panel at its first step. Nothing was scored and nothing from the panel was printed; the failure was read by keyword only.
  - **The fix:** `fresh256-replay` takes `--pin-inputs`, `--pin-labels` and `--panel-name` together (64-hex pins, all three or none). With none, the pins are `m2-fresh256`'s, as before. The report names the panel and the pins it read, and `run.sh` refuses a report that does not name `claude-469-sealed` with the sealed panel's two shas.
  - **The default path is unchanged, checked on Wick:** the rebuilt kit on `m2-fresh256` with `s5000` and no pin flags gives claude-468's `replay_digest` (`82387a4c…`), `arms`, `gpu` diffs (0 of 52,276 positions), mean gate and pins, field for field. This is the development panel, already read.
  - Every row goes through the replay (`--gpu`, 0 token, read and gate diffs) and the ordinary client. The two must agree on text and stop.
  - The panel reports pairs, complete, `no_memory` and `role_swapped` (computed by `fresh256-replay` from the panel itself), plus the per-wording table ([`wording.jq`](../../claude-468/gate0h/wording.jq), which groups by each asked turn's exact text).
- **Overlap count (counts only, no literal printed; approximate):** how many distinct panel turns, and how many distinct panel questions, occur verbatim in claude-468's v2 training file (`d438b71c…`). This is reported, not gated. The told-turn forms are the generator's fixed ones, and the v2 file may hold them, so the turn count can be above 0 without a leak. A told value or a question repeated verbatim would show up in the counts, and `check.sh` already refused both.
- **Blindness:** `run.sh` prints only the verdict, the counts and the overlap counts. Every jq that reads panel text writes its errors to `panel-jq.err`, never to the terminal; a failure prints a fixed line. The per-row files are read after the verdict, for the REPORT.
- **GPU:** `run.sh` refuses to start if any other process is on the GPU or less than 16 GB is free.
- **M1:** the laptop's non-CUDA `fresh256-replay` digest of `s5000` on this panel must equal Wick's, and the laptop's `uor-chat` replies must equal Wick's client replies (`cmp`).

## 4. Predictions and decision rules (set before the panel exists)

| Measure on the sealed panel | `s5000` | ablated | `nokv` |
|---|---|---|---|
| pairs | 30–100/128 | ≤ 4 | 0 |
| complete | 90–220/256 | ≤ 10 | 0 |
| `role_swapped` complete | ≤ 45 | ≤ 10 | 0 |
| `no_memory` complete | ≤ 2 | ≤ 2 | 0 |

The `s5000` range is wide on purpose. On the development panel, one wording whose slot noun the training data never used for its slot ("current residence") scored 0/20. A fresh panel's own nouns and phrasings may do the same, or may not.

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
   - the ablated file's pairs ≤ 4;
   - `no_memory` complete ≤ 4.
3. **Below 52:** report the per-wording breakdown (asked, other fact, acknowledgement, neither) and stop.
4. **Pairs ≥ 52 but a control high:** report it as not a pass, with the control numbers, and stop.
5. **Whatever the outcome:** the exact blind pair count is reported against 52/128 before any milestone close or next-step decision (owner). The panel is spent after this one read; no file is scored on it again, and no training reads it.
6. Every number is reported: verbatim pairs, scores, ablation drop, `role_swapped`, `no_memory`, the overlap counts and tok/s.

## 5. Rival explanations and falsifiers

- **R1: `s5000` reads the asked slot for any phrasing of it.** Supported by a pass with most wordings at or near their pair mates' rate.
  - Falsified by a fail where misses are spread over many wordings.
- **R2: `s5000` learned v2's wordings, not the slots.** The development pass came from templates written against the development panel.
  - Supported if wordings close to v2's templates pass and others fall to the other fact or an acknowledgement.
  - Read from the per-wording table. The REPORT names which wordings resemble v2's templates, judged after the verdict and marked as claude's reading.
- **R3: slot nouns decide.** As with "current residence": a question whose noun is not a trained noun for its slot gets the job fact.
  - Supported if the other-fact misses cluster on wordings whose noun is not one of v2's slot nouns.
- **Abandon condition (owner):** whatever the outcome, this unit reports and stops. It runs no variant, retrains nothing and opens no design unit. The milestone decision is the owner's.

## 6. Budget

- Wick only, $0, no pod (D94).
- Scoring three files through replay and client: about 15 minutes. No training.
- A completion watcher is armed on the run.

TEST FITNESS: FIT (release 2: claude-469 non-author reviewer, fresh context, 2026-12-01, on `953a3020a..ee93674ee` (generator change, draw brief, check.sh, §3), verdict FIT after fixes, no blockers. Should-fixes 1–4 applied in `c0953603`/`32a393dc` before the panel was sealed: a wording naming a value is refused, jq or grep errors refuse, the uncommitted hint is dropped, and the source commit and the generator sha are printed and pinned. Earlier, on the first commit of this branch: No blockers. Fixed before the run: every jq that reads panel text sends stderr to `panel-jq.err` and a failure prints a fixed line, so a schema mismatch cannot print a literal (should-fix 1); the panel must be 128 pairs of one context and two different questions, checked from the exported turns (should-fix 2; passes on `m2-fresh256`); the verdict field is `M2_PASS_before_M1_check` with `instrument_complete: false` until the M1 digest is checked (nit). Left as is: `wording.jq` is recorded, not pinned (it feeds reported numbers, not the verdict); the overlap count is substring-based and called approximate.)
