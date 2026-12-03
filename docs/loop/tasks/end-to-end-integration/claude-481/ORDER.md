# ORDER: end-to-end-integration, claude-481 (`gate0f-data --mix v4`: zero content-word overlap between each asked fact and its question, about 48 attributes, a large contrast share, spent panels refused; `kv-ptr-adv` retrained from `f0` with claude-468's recipe and binary; dev curve and `probe480` margins only, no blind panel)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. Follows [claude-477](../claude-477/REPORT.md), [claude-479](../claude-479/REPORT.md) and [claude-480](../claude-480/REPORT.md).

## Owner approval

After claude reported claude-480's result, Casey (owner) sent this message in the [claude] top session's chat at `2026-12-03T21:46:41Z` (the session transcript's timestamp), as one pasted block. Quoted verbatim:

> Good catch running the counterfactual first—`claude-479` + `claude-480` give us a clear diagnosis: `q_last` already carries the job-vs-home direction (83.5%), but `c_job − c_home` is angularly misaligned with it because `v2`/`v2-noack` lets `KvRead` solve training by matching repeated literal nouns (`"job"` ↔ `"job"`, `"cat"` ↔ `"cat"`).
> Next unit (`claude-481`, $0 on Wick): the real fix — `--mix v4` (zero-content-word-overlap paraphrase recall), keeping the model and trainer unchanged so data objective is the single variable.
> 1. Data (`gate0f-data --mix v4`, keeping `v1`, `v2`, `v2-noack`, `v3` byte-identical):
>    * Zero acknowledgements: `ack_turns == 0` (fail-closed, same as `v2-noack`).
>    * Broader attribute set (~45–50 general attributes): Keep the existing 20 attributes and add ~25–30 ordinary everyday attributes (uniformly, no special-casing for `job`/`home`), keeping all new words within the existing per-word token budget.
>    * Core invariant (fail-closed in Rust): For every attribute, pair fact phrasings and question/request phrasings (both `?` questions and `.` imperatives, bare / `, please.` / `Please …`) so that every recall/contrast dialog has ZERO content-word overlap between the target fact turn and the question/request turn (excluding `FUNCTION_WORDS`). For example, a fact containing `"job"` may only be queried by phrasings without `"job"`, a fact containing `"work"` only by phrasings without `"work"`, and the exact same rule across all ~45–50 attributes. Add a unit test + generator gate that fails closed if any dialog violates zero content-word overlap.
>    * Strong contrast share: At least ~40–50% `contrast` pairs (two facts in context, both slots queried separately) so `c_a − c_b` is trained directly on multi-fact separation under zero word overlap.
>    * Fail-closed anti-leakage: Keep all existing `m2-fresh256` and `P`/`Q` checks, and refuse every spent question wording and sealed literal across all four prior blind panels (`claude-469`, `473`, `476`, `478`).
> 2. Training (exact `claude-468` / `claude-477` recipe and binary `ed3c5144…`):
>    * 1-head `kv-ptr-adv`, unfrozen (all 6 layers), `--kv-trunk-grad`, from `f0`, 5,000 steps, dev snapshots at `s2000`, `s3500`, `s5000` (with `P`, `Q`, `m2-fresh256`, `ablated`, `nokv`, `TRUNK_ACK_SHORTCUT_GONE`, and M1 parity/speed).
> 3. Dev alignment check before any blind panel:
>    * Run the read-only `probe480` raw-margin check on the best snapshot over the 4 already-spent panels (as a dev diagnostic only, no new blind panel) so we can verify whether `q · (c_job − c_home)` actually flipped positive on unseen synonyms (`"occupation"`, `"trade"`, `"line of work"`) before spending a fresh blind read.
>    * Report the dev curve and stop—no blind panel until we review it.

This releases training for claude-481 only. The pause on blind panels stays: no panel is drawn.

[claude]'s reading, each point a lab decision the owner can reverse:

1. **"Any dialog" covers every dialog in the v4 file, so v4 has no passages.** A passage question has to name its thing ("What is the lamp called?" after "…the lamp is called {V}"), so no passage can meet the rule. v4 is first-person recall only. Its default size is 5,000 recall slots, about 7,000 dialogs (v2-noack: 7,125, of which 2,400 were passages).
2. **v4 has no `third` kind.** Its fact and question share the person's name ("Mira works as …" / "What does Mira do …").
3. **A content word is every word outside `FUNCTION_WORDS`.** `STOPWORDS` is not excluded. Two words overlap when they are equal after one fixed suffix strip (`ing`, `ed`, `er`, `es` or `s`, then a final `e`), so "work"/"works"/"worker" and "live"/"lives"/"living" count as overlapping. This is stricter than equal words.
4. **The gate does not trust the generator's bookkeeping.** For every answer turn it finds the target fact turn(s) as the earlier user turns that hold the answer value. It then checks the question turn against each of them, with the value's own words removed.
5. **Kinds.** Every 10 slots hold 4 `contrast`, 4 `recall`, 1 `update` and 1 `two`. So about 57% of the dialogs are contrast dialogs, above the owner's floor of "at least ~40–50%". The generator refuses a file below 40%.
6. **Spent panels.**
   - The 48 spent wordings are committed in the four panels' `wording.json` files, and v4 holds them as a table.
   - On Wick the generator reads the four sealed panels on their pins and fails if their queries are not exactly those 48.
   - Every word and word pair of the sealed literals joins the forbidden set, as the `m2-fresh256` literals do.
   - Every sealed context turn and query is refused as a turn, and no generated turn may contain a spent wording.
   - As in v3's refusal, no v4 table may use a word of the spent wordings that v1, v2 and v3 never used, the owner's request verbs aside. So "occupation", "trade", "line", "reside", "address" and the rest stay unseen. Step 3's probe needs them unseen.
7. **Where the data is generated.** The sealed literals stay on Wick, so the v4 file is generated there with the laptop's dictionary, copied over and pinned (`be41ad97…`). v1, v2, v2-noack and v3 are reproduced byte for byte on the laptop, and v2-noack again on Wick.
8. **"Best snapshot"** for `probe480` is the snapshot with the most `m2-fresh256` pairs; on a tie, the later one.

## Work

1. **Code:** `--mix v4` in [`gate0f_data.rs`](../claude-457/butterfly-v4/src/gate0f_data.rs) as read above. It adds tests of the table invariants, of the dialog gate (with a negative gate) and of the spent-word refusal.
2. **Sheet:** [gate0q/SHEET.md](gate0q/SHEET.md), rated FIT by a non-author before the run.
3. **Data and run (Wick):** generate v4; then [gate0q/run-dev.sh](gate0q/run-dev.sh), which is claude-477's with the data pin, its check and the unit name changed.
4. **Probe:** claude-480's `probe480` on the best snapshot over the four spent panels, read-only.
5. **M1:** the laptop's CPU replay digest and `uor-chat` replies equal Wick's on `m2-fresh256`, plus the laptop decode tok/s.
6. **REPORT** with the dev curve against claude-468's and claude-477's, negatives first, and one notebook row. Then stop for the owner.

## Native-space contract (D85)

- **State, operator, file:** unchanged: claude-468's binary and the `UORBFY04` file.
- **Replay oracle:** 0 token, read and gate diffs on the GPU replay; the client equals the replay on every scored row; the laptop digest and replies equal Wick's.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src/gate0f_data.rs`
- `docs/loop/tasks/end-to-end-integration/claude-481/**`
- `docs/research/notebook/m4-serving.md` (one row)
