# ORDER: end-to-end-integration, claude-473 (one blind M2 read of claude-471's frozen `s5000` on a newly drawn sealed panel, scored through `uor-chat`)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. Follows [claude-471](../claude-471/REPORT.md).

## Owner approval

After claude reported claude-471's result, Casey (owner) sent this message in the [claude] top session's chat at `2026-12-02T13:01:05Z`, as one pasted block. Quoted verbatim:

> Run the one-shot blind read on `claude-471` `s5000` (`e820d913…101f`) now — do NOT retrain to patch `"now"` first (chasing `"residence"` → `"current"` → `"now"` one cue word at a time is whack-a-mole).
>
> 1. Keep `claude-471` `s5000` (`e820d913…101f`) frozen unchanged.
> 2. Have a blind fresh-context subagent draw one new sealed 256-row / 128-pair panel (4,096-token tokenizer `a9fb13f7…`, unseen multi-word values + independently authored natural question wordings, fail-closed 0-overlap against `v1`/`v2`/`v3` and prior panels, literals sealed on Wick).
> 3. Pre-register and run the single blind read on Wick ($0, D94 pod freeze stays in force) for `s5000`, `g = 0` ablated, `nokv`, `no_memory`, and `role_swapped` through the ordinary `uor-chat` client (from the working commit if `main`'s `uor-r4-tokenizer` build is still broken), plus M1 0-diff parity and decode tok/s.
> 4. **Hard stop & report:**
>    - **If blind pairs ≥ 52/128** (with `role_swapped ≤ complete/4`, `no_memory = 0`, `ablated = 0`, `nokv = 0`): stop and propose the M2 decision card + Studio catalog listing for my sign-off.
>    - **If blind pairs < 52/128:** stop and do NOT propose a `v4` data fix — report the wording breakdown so we decide on the architectural upgrade (e.g., multi-head `KvRead` / wider key dim) instead.

[claude]'s reading: "ablated = 0" and "nokv = 0" mean 0 pairs and 0 complete rows for each file, as claude-470's unused verdict already wrote them. "Prior panels" are `m2-fresh256`, claude-469's sealed panel and claude-451's two drawn sets; claude-470 drew none.

## What [claude] checked before this ORDER

- **The frozen files are on Wick** under claude-471's run1, on the shas of its `artifacts.sha256`: `s5000` `e820d913…101f`, ablated `ffa9f617…`, `nokv` `1ed60d17…`.
- **The scorer reads another panel under its own pins.** claude-471's CUDA build (`284a1722…`) carries claude-469's `--pin-inputs`, `--pin-labels` and `--panel-name`.
- **claude-470's blind kit was never spent.** Its draw brief, `check.sh` and `run-blind.sh` stayed unused when its dev sanity failed. They already check v1, v2, v3 and claude-469's literals, and they hold the owner's control rule. This unit copies them, changing only paths, the unit name and the pins.
- **Unit number:** claude-473 had no folder, branch or PR (claude-472 is the Studio engine unit).

## Work

1. **Brief and check first.** [draw/DRAW-BRIEF.md](draw/DRAW-BRIEF.md) and [draw/check.sh](draw/check.sh) are committed before the draw. `check.sh` is fail-closed; it refuses:
   - value words found in `gate0f_data.rs` (v1/v2/v3 tables), the `m2-fresh256` generator, the historical curricula, claude-451's sets or claude-469's sealed literals;
   - values found as a whole phrase in the v1, v2 or v3 training file (v3 = the file `s5000` trained on, `03987e05…`);
   - wordings found inside any of those;
   - then whatever the generator refuses.
2. **The drawer** is a blind fresh-context claude agent. It sees only the brief, works only in `~/work/claude/c473/draw/` on Wick, and reports only SHA-256 values and counts. claude copies the two panel shas into `run-blind.sh` and the SHEET in a reviewed commit and never opens the literals before the verdict.
3. **The sheet** ([gate0l/SHEET.md](gate0l/SHEET.md)) is rated FIT by a non-author before the run.
4. **Wick:** [gate0l/run-blind.sh](gate0l/run-blind.sh) scores `s5000`, its ablation and `nokv` once on the panel, through the replay (`--gpu`) and the ordinary client (claude-468's `uor-chat` `21323895…`, built at a working commit). It reports pairs, complete, `role_swapped`, `no_memory`, the per-wording table and the overlap counts.
5. **M1:** the laptop's non-CUDA replay digest of `s5000` on the panel equals Wick's, the laptop's `uor-chat` replies equal Wick's, and the laptop's decode tok/s is reported.
6. **REPORT** with the exact blind pair count against 52/128 first, then the per-wording breakdown. One notebook row. Then stop, as the owner's step 4 says.

## Native-space contract (D85)

- **State, operator, file:** unchanged. No training, no code change.
- **Replay oracle:** the CUDA replay has 0 token, read and gate diffs; the client equals the replay on every scored row; the M1 digest equals Wick's.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-473/**`
- `docs/research/notebook/m4-serving.md` (one row)
