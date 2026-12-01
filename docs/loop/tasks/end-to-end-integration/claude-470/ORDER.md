# ORDER: end-to-end-integration, claude-470 (the `--mix v3` data fix, one 5,000-step retrain of `kv-ptr-adv` from `f0` on Wick, and one blind M2 read on a newly drawn sealed panel)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. Follows [claude-469](../claude-469/REPORT.md) (51/128 blind pairs, not a pass).

## Owner approval

After claude reported claude-469's result, Casey (owner) sent this message in the [claude] top session's chat at `2026-12-01T23:00:36Z`, as one pasted block. Quoted verbatim:

> 51/128 pairs (159/256 complete) on a blind panel with unseen question wordings (100% on unseen "occupation", "trade", "whereabouts") at 1,500.7 tok/s on M1 is huge — do **not** hold M2.
>
> Go ahead and plan the fix, retrain on Wick ($0, D94 pod freeze stays in force, **zero architecture changes**), and run one blind read on a newly drawn sealed panel:
> 1. **General data-mix fix (`gate0f-data --mix v3`, keeping v1/v2 intact):**
>    - **Kill the imperative → acknowledgement shortcut:** Drop `"ack"` dialogs from this recall fine-tune (or restrict them strictly to declarative statements, never imperatives) and expand imperative recall verbs broadly across all 20 slots (`"Name..."`, `"State..."`, `"Share..."`, `"Repeat..."`, `"Tell me..."`, `"Remind me..."`, `"Give me..."`, with and without `"please"`).
>    - **Balance slot-noun phrasing across all 20 slots:** Ensure every slot (not just `job`) has equal `"What is my <slot noun>?"` exposure and broader natural paraphrases drawn from `f0`'s vocabulary, without targeting the spent panel's specific words.
>    - Keep every fail-closed disjointness check against `m2-fresh256` and `P`/`Q`.
> 2. **Train `kv-ptr-adv` (exact `claude-467` architecture, from `f0`) for 5,000 steps on Wick ($0)** and verify dev sanity on `m2-fresh256` and `P`/`Q` first (checkpoint frozen before drawing the new blind panel).
> 3. **Draw one brand-new sealed blind panel** (blind fresh-context subagent, 256 rows / 128 opposite-role pairs, unseen multi-word values + independently authored varied question wordings, 0-overlap verified fail-closed against `v1`/`v2`/`v3` and prior panels, literals kept sealed on Wick).
> 4. **Pre-register and run the single blind read** of the frozen checkpoint, `g = 0` ablated, `nokv`, `no_memory`, and `role_swapped` through `uor-chat` on Wick + M1 0-diff parity check.
> 5. **Hard stop & report:** Report the blind pair count against the 52/128 M2 bar, complete count, control counts, wording breakdown, and M1 decode tok/s. If it clears ≥ 52/128 cleanly with controls passing, stop and propose the M2 milestone-close decision card for my sign-off.

## What [claude] checked before this ORDER

- **The shortcut is the trunk's, not the memory's.** In claude-469's committed wording table ([evidence/run2/wording.json](../claude-469/evidence/run2/wording.json)), the ablated (`g = 0`) and `nokv` arms answered every imperative wording with an acknowledgement (80/80 each). With the memory read on, `s5000` still acknowledged 32 of 80 imperatives. Only `recall()` in `gate0f_data.rs` emits acknowledgements (kind `ack`: a fact turn answered "Noted." and the like). In v2 that is 1 dialog kind in 16.
- **The slot nouns are uneven in v2.** `SLOTS` gives each slot a noun, plus extra requests for some slots only. `job` has more phrasings than `home`. `home` has none that names a place noun the panel used.
- **claude-468's dev numbers set the sanity bar** (its `verdict.json`, `s5000`):
  - `m2-fresh256`: 105/128 pairs, 233/256 complete;
  - ablated and `nokv`: 0;
  - `no_memory`: 0 complete; `role_swapped`: 22 complete;
  - P: 6/64 exact; Q: 5/64 exact.
- **Unit number:** claude-470 had no folder on `origin/main`, no branch and no PR.

## [claude]'s reading of the release

These are claude's readings, recorded so a reviewer can disagree with them:

- **"Drop ack":** v3's dialog-kind table has no `ack`. Its slot becomes `recall` or `contrast`. That is the first of the owner's two options, and the simpler. No acknowledgement turn appears in v3 at all.
- **Imperative verbs:** every one of the 20 slots gets the same request set. The verbs are Name, State, Share, Repeat, Tell me, Remind me and Give me, each with and without "please". Requests and questions are drawn so that each slot gets the same share. v2's per-slot extras are not carried into v3; every slot is treated the same.
- **"Equal `What is my <slot noun>?` exposure":** each slot has the same number of question frames, and the same number of nouns (its main noun plus 2 alternates). Every noun goes through every frame.
- **"Drawn from `f0`'s vocabulary":** a v3 template or noun word that no v1 or v2 table used may take no more tokens than the heaviest word those tables did use, with the training tokenizer (`a9fb13f7…`). That ceiling is 5 tokens, and the generator refuses a word over it.
  - This replaces the first reading, "at most 2 tokens". Under this 4,096-token vocabulary, that rule refused v1's own slot nouns ("favourite", "password").
  - The ceiling is weak: most plain English words pass it. In practice the vocabulary is held by choosing common words, which the review reads, not by this check.
- **"Without targeting the spent panel's specific words":** the generator carries a fail-closed list: the words of claude-469's twelve spent wordings that v2's templates did not already contain. A v3 template or noun containing one of them is refused. The owner's own verbs (Name, State, Share, Repeat, Tell, Remind, Give, please) are exempt, because the release names them. On Wick, a second check confirms that no word of claude-469's sealed values appears in the v3 file.
- **"Keep every fail-closed check":** v3 runs every check v2 runs: the m2-fresh256 turns, frames and value words, plus the P and Q values and questions. A dropped or failed check fails the run.
- **"Dev sanity first":** after training, the `s5000` checkpoint is frozen and scored on `m2-fresh256`, P and Q before any draw. It passes when:
  - `m2-fresh256` has at least 52/128 pairs;
  - ablated and `nokv` are 0 on all three sets;
  - `no_memory` is 0 complete.

  If it fails, no panel is drawn. The REPORT says so, and the unit stops.
- **Which checkpoint is frozen:** `s5000`, the 5,000-step end. The 2,000- and 3,500-step snapshots are scored on the dev sets for the record only. They are never read on the blind panel.

## Work

1. **v3 data** (`gate0f-data --mix v3`, laptop):
   - v1 and v2 output must stay byte-identical (`473efa7b…` and `d438b71c…` from the same inputs).
   - Tests cover:
     - no `ack` in the v3 kinds;
     - every slot has the same request and question count;
     - the token budget per word;
     - the spent-word refusal.
2. **The sheet** ([gate0j/SHEET.md](gate0j/SHEET.md)) pins the data sha, the recipe, the dev bar, the draw protocol and the blind read. A non-author must rate it FIT before training.
3. **Wick, training:** use claude-468's exact recipe and only the data file changes:
   - `gate0b-train --arm kv-ptr-adv --steps 5000 --batch 32 --lr-q8 8192 --sft-eos-shift 2 --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256 --kv-trunk-grad --snapshot-at 2000,3500`, from `f0` (`8b67ccef…`);
   - then `gate0b-ablate --target copy`;
   - `nokv` is claude-466's file, byte-identical.
4. **Wick, dev sanity:** score P, Q and `m2-fresh256` through the replay (`--gpu`) and the client, then check the bar above. Freeze `s5000`'s sha in a commit before the draw.
5. **The draw.** claude-469's brief and `check.sh` are carried over and extended. The disjointness checks now also cover the v3 file, the claude-469 panel's literals and its wordings. A fresh-context claude agent draws the panel in `~/work/claude/c470/draw/` and reports only shas and counts. claude pins the shas in `run.sh` and the SHEET without opening the literals.
6. **Wick, the blind read:** score the frozen `s5000`, its ablation and `nokv` once each on the panel. Report pairs, complete, `no_memory`, `role_swapped`, the per-wording table and the training-file overlap counts.
7. **M1:** the laptop replay digest must equal Wick's, and the laptop's `uor-chat` replies must equal Wick's. Record decode tok/s.
8. **REPORT** with the blind pair count against 52/128 first, then one notebook row. Then stop. If the panel is at least 52/128 with every control at 0 (ablated, `nokv`, `no_memory`), claude proposes the M2 milestone-close decision card for the owner's sign-off and closes nothing itself.

## Native-space contract (D85)

- **State and operators:** unchanged. The architecture is claude-467's `kv-ptr-adv` with no change (owner: "zero architecture changes"). Training and serving use the same integer operators as claude-468.
- **What changes:** the dialog file only.
- **Replay oracle:**
  - the CUDA replay has 0 token, read and gate diffs;
  - the client equals the replay on every scored row;
  - the M1 digest equals Wick's.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-470/**`
- `docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src/gate0f_data.rs`: `--mix v3` only. v1 and v2 stay byte-identical.
- `docs/research/notebook/m4-serving.md` (one row)

## Stop list

- **Zero architecture changes** (owner). Only the data file and the training run are new.
- **One read:** the panel is spent after it, and no training ever reads it.
- **No panel drawn if dev sanity fails:** report and stop instead.
- **Blind:** claude's top session never opens the new panel's literals or the drawer's transcript before the verdict.
  - The drawer is a same-lab agent; the REPORT says so, and the draw is open to a cross-lab audit (§5.5).
  - Sealed values and per-row replies are never committed; only counts, shas and the wording table are.
- No training before the SHEET is rated FIT by a non-author.
- Never rent a pod (D94). Never touch another session's GPU job or files.
- The HF token never goes to Wick. Never open `dev-test.*`.
- No milestone close: the owner signs the card.
