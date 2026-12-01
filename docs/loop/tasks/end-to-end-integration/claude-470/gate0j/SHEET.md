# Pre-registration sheet: Gate 0j, `kv-ptr-adv` retrained 5,000 steps on the `--mix v3` data, a dev-sanity check on P, Q and `m2-fresh256`, then one blind M2 read on a newly drawn sealed panel (`claude-470`)

Lab: claude. Date: 2026-12-01 (UTC). Order: [ORDER.md](../ORDER.md). Owner approval: quoted verbatim in the ORDER, 2026-12-01T23:00:36Z.

## 1. Why this run now

- **claude-469 (blind, sealed panel) scored 51/128 pairs and 159/256 complete.** The bar is 52, so it was not a pass. The controls were 0: ablated, `nokv` and `no_memory`. `role_swapped` was 28.
- **Its misses, per wording** (claude-469's committed [wording.json](../../claude-469/evidence/run2/wording.json)):
  - **Imperatives acknowledged:**
    - "Name my current job, please." 20/20 acknowledged;
    - "Tell me where I currently reside." 12 acknowledged, 8 other fact.
  - **One question acknowledged:** "Where am I staying at the moment?" 20/20.
  - **Wrong slot:** "What is my address now?" 20/20 got the job.
  - **Seven wordings were answered on every row.** Three use words never trained: "occupation", "trade", "whereabouts".
- **The acknowledgement is the trunk's shortcut, not the read's.** With the read removed (ablated and `nokv`), every imperative wording was acknowledged: 80/80 each. claude-468's v2 data still held 225 `ack` dialogs (578 acknowledgement replies after a turn ending in `.`).
- **The question (owner):** with the architecture unchanged, does a data mix with:
  - no acknowledgement;
  - the owner's imperative verbs on every slot;
  - balanced slot nouns

  carry a newly drawn blind panel to the 52/128 bar?

## 2. The real conversation (what must be answered)

claude-469's spent panel, one of its 20 "Name my current job, please." rows. Shape only: the values stay sealed.

```
User: My current job is <value A>.
User: I currently live in <value B>.
User: Name my current job, please.
Assistant:                 accepted: "<value A>."      claude-468 s5000: an acknowledgement
```

The new panel's wordings are unknown to claude until the verdict. A pair counts only when both questions get their own complete answer, distinct from each other.

## 3. Design

- **Data:** `gate0f-data --mix v3` ([`gate0f_data.rs`](../../claude-457/butterfly-v4/src/gate0f_data.rs)), deterministic, sha `03987e05…9561`.
  - The inputs are claude-468's, unchanged:
    - laptop dictionary `be41ad97…`;
    - tokenizer `a9fb13f7…`;
    - held-out S/M/W/P/Q files;
    - `m2-fresh256` pins `1de2fc28…` and `3b5c5477…`.
  - **v1 and v2 are unchanged:** the same build reproduces `473efa7b…` (v1) and `d438b71c…` (v2) byte for byte.
  - **Dialogs:** 7,125, longest 175 tokens. By kind:
    - passage 2,400; contrast 2,250; recall 1,125; update 450; two 450; third 450.
    - `ack` 0. The generator counts acknowledgement turns and refuses a v3 file with any: `v3_ack_turns` is 0.
  - **Three question groups per slot,** picked with equal odds:
    - claude-466's questions;
    - each of the slot's three nouns through six `?` frames, giving 18 per slot;
    - each noun through nine requests, in three forms each (bare, `, please.`, `Please …`), giving 81 per slot.

    The requests use the owner's verbs: Name, State, Share, Repeat, Tell me, Remind me, Give me. Every slot gets the same counts. v2's uneven per-slot extras are gone.
  - **The asked turn** (passages and `third` excluded): 1,606 requests ending in `.` and 3,119 questions (v2: 1,622 and 3,103). Every turn ending in `.` before an assistant turn now gets an answer, never an acknowledgement.
  - **Spent-panel words refused (fail-closed):** 12 words of claude-469's wordings that no v1 or v2 table held. Any v3 template using them is refused:
    - address, current, currently, line, living, moment, occupation, present, reside, staying, trade, whereabouts.

    The owner's verbs are exempt.
  - **"`f0`'s vocabulary"** ([claude]'s reading): a word that v1 and v2 never used may take no more tokens than the heaviest word they did use (5). The first reading tried, at most 2 tokens, refused v1's own slot nouns ("favourite", "password") under this 4,096-token vocabulary, so it was replaced. A 5-token ceiling is close to vacuous (FIT-A should-fix 1): most plain English words pass it. In practice the vocabulary is held by the choice of common words, which the review reads, not by this check.
  - **Every claude-466 and claude-468 disjointness check runs unchanged.** One filled wording equal to a panel turn is dropped and never trained: "What is my job now?".
  - **Note:** `m2-fresh256` is a development panel. Its scores here are dev sanity, not qualification.
- **Training ([`run-dev.sh`](run-dev.sh), Wick):** claude-468's command, unchanged but for the unit and the data file:
  - `kv-ptr-adv` from `f0` (`8b67ccef…a90f`), `--kv-trunk-grad`, the advancing copy pointer;
  - `--steps 5000 --batch 32 --lr-q8 8192 --sft-eos-shift 2 --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256 --snapshot-at 2000,3500`.

  The architecture is claude-467's, with no change. The binary is this branch's CUDA build (`a28f26d4…c062`), and its 26 kit tests pass on Wick.
- **Dev arms:**
  - `s2000`, `s3500`, `s5000` (the final file);
  - `ablated` = `gate0b-ablate --target copy` of `s5000`;
  - `nokv` = claude-466's file, byte-identical (`1ed60d17…e1c0`).

  Each arm is scored on P, Q and `m2-fresh256` through the replay (`--gpu`, 0 diffs) and the ordinary client, which must agree on text and stop.
- **Freeze:** if dev sanity passes, `s5000`'s and the ablated file's shas go into [`run-blind.sh`](run-blind.sh) in a commit before the draw. They are never changed after.
- **The draw ([`../draw/DRAW-BRIEF.md`](../draw/DRAW-BRIEF.md), [`../draw/check.sh`](../draw/check.sh)):** claude-469's protocol. The drawer is a fresh-context claude agent working only in `~/work/claude/c470/draw/`. `check.sh` now also refuses, fail-closed:
  - a value word in the v3 tables or in claude-469's sealed literals;
  - a value phrase in the v3 file;
  - a wording found inside the v3 file or claude-469's sealed literals.

  The generator adds its own refusals: shape, balance, BPE, token budget, and exact, n-gram and edit-distance closeness to the 74 historical and 34 `m2-fresh256` literals.

  The panel is 256 rows (128 opposite-role pairs) of `m2-fresh256`'s five strata. Its instrument is `b852b466…5e6f`. The drawer reports only shas and counts, and claude pins them without opening the literals.
- **The blind read ([`run-blind.sh`](run-blind.sh), Wick):** the frozen `s5000`, its ablation and `nokv`, once each, through the replay (`--gpu`) and the client. The script:
  - checks that the replay read the panel under its own pins;
  - reports pairs, complete, `no_memory`, `role_swapped`, the per-wording table and the overlap counts against the v3 file;
  - sends any jq error that could quote a literal to `panel-jq.err`.
- **M1:** the laptop's non-CUDA `fresh256-replay` digest of `s5000` on the panel must equal Wick's, and the laptop's `uor-chat` replies must equal Wick's. Decode tok/s is measured on the laptop.

## 4. Predictions and decision rules (set before any reply is seen)

| Measure | claude-468 (v2) | s5000 (v3) | ablated | `nokv` |
|---|---|---|---|---|
| `m2-fresh256` pairs (dev) | 105 | 60–120/128 | 0 | 0 |
| `m2-fresh256` complete (dev) | 233 | 170–245/256 | 0 | 0 |
| `m2-fresh256` imperative replies that are acknowledgements | — | ≤ 5 | — | — |
| P / Q exact (dev) | 6 / 5 | 0–15 / 0–15 of 64 | 0 | 0 |
| blind pairs | 51 (c469) | 45–95/128 | 0 | 0 |
| blind complete | 159 | 150–230/256 | 0 | 0 |
| blind imperative replies that are acknowledgements | 32/80 | ≤ 10 | — | — |
| blind `role_swapped` complete | 28 | ≤ a quarter of complete | 0 | 0 |
| blind `no_memory` complete | 0 | 0 | 0 | 0 |

1. **Instrument first (L-007).** A part is read only if all of these hold; anything else is an instrument failure, never a model result:
   - every input is on its pin;
   - the train report has the route, the copy pointer, 5,000 steps and both snapshots;
   - 0 GPU diffs;
   - the client equals the replay on every scored row;
   - the ablated gate is 0;
   - the replay read the sealed panel under its pins;
   - the panel is 128 pairs;
   - the M1 digest equals Wick's.
2. **Dev sanity** (`verdict.json` `DEV_SANITY_PASS`), all of these:
   - `m2-fresh256` `s5000` pairs ≥ 52;
   - `s5000` `no_memory` complete 0;
   - the ablated file and `nokv` 0 on P, Q and `m2-fresh256`.

   If it fails: no panel is drawn, the REPORT gives every number, and the unit stops.
3. **Blind PASS** (`M2_PASS_before_M1_check`, then the M1 check), all of these on the frozen `s5000`:
   - pairs ≥ 52/128;
   - `role_swapped` complete ≤ a quarter of complete;
   - the ablated file's pairs and complete both 0;
   - `nokv` pairs and complete both 0;
   - `no_memory` complete 0.

   Then: stop and propose the M2 milestone-close decision card for the owner's sign-off. claude closes nothing.
4. **Pairs ≥ 52 but a control above 0:** reported as not a pass, with the control numbers. Stop.
5. **Below 52:** stop and report the per-wording breakdown (asked, other fact, acknowledgement, neither). No variant is run.
6. Every number is reported whatever the outcome: pairs, complete, every control, the wording table, the overlap counts and M1 tok/s.

## 5. Rival explanations and falsifiers

- **R1: the acknowledgement was the data's doing** (owner). Supported if blind imperative acknowledgements fall to ≤ 10 and pairs rise.
  - Falsified if imperatives are still acknowledged with no `ack` dialog trained. The shortcut would then live in `f0` itself, which the ablated arm's replies will show.
- **R2: wrong-slot answers come from unseen slot nouns** ("address" → job). Supported if the new panel's wordings that use nouns no table holds still take the other fact while trained nouns do not.
  - Read from the per-wording table after the verdict.
- **R3: removing `ack` costs something elsewhere.** The model may now answer a statement with a value. No panel row is a bare statement, so this is not measured here. Named as a cost, not tested.
- **R4: v3 trades `m2-fresh256` fit for breadth.** Dev pairs may fall below claude-468's 105, because v2's extras were near-paraphrases of `m2-fresh256` turns. That is reported, and is a fail only below 52.
- **Abandon condition (owner's hard stop):** after the one blind read, report and stop, whatever the count. No variant, no extra steps, no architecture change.

## 6. Budget

- Wick only, $0, no pod (D94).
- **Training:** one arm for 5,000 steps, about 2 h 15 min (claude-468: 17:26Z to 19:40Z).
- **Dev scoring:** five files on three sets, about 20 minutes.
- **Draw:** one agent, about 30 minutes.
- **Blind read:** three files, about 15 minutes.
- A completion watcher is armed on each run. `run-dev.sh` and `run-blind.sh` refuse to start beside another GPU process or with less than 16 GB free.

## 7. What is committed

Committed: counts, shas, the per-wording table and the scripts. Never committed: the sealed values, the per-row replies, the drawer's transcript or any data or checkpoint file.

TEST FITNESS: FIT (two non-author fresh-context reviewers, 2026-12-01, head 99c74158. FIT-A [SHEET, v3 generator, run-dev.sh]: no blockers. Fixed before the run: the ORDER's token-budget reading now states the enforced rule (should-fix 1), and the spent-word refusal is now a function whose test fails when the refusal is removed (should-fix 2; negative gate run). Should-fix 3 was checked: `nokv` is 0/64 on both P and Q in claude-468's verdict, so rule 2 is passable. After the fix, v1, v2 and v3 still reproduce `473efa7b…`, `d438b71c…` and `03987e05…`. The pinned binary `a28f26d4…` was built at `44ee6a7a`; later Rust changes touch only `gate0f-data`, which does not run on Wick. FIT-B [run-blind.sh, draw check and brief]: no blockers, no should-fix; nits left as is.)
