# ORDER: end-to-end-integration, claude-469 (one blind M2 read of claude-468's frozen `s5000` on DeepSeek's cross-lab sealed panel, scored through `uor-chat`)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. Follows [claude-468](../claude-468/REPORT.md).

## Owner approval

After claude reported claude-468's result, Casey (owner) sent this message in the [claude] top session's chat at `2026-12-01T21:09:34Z`, as one pasted block. Quoted verbatim:

> Great result — 22 → 105/128 pairs (233/256 complete) at 1,562 tok/s on M1 with 0 ablated / 0 no_memory / 0 nokv is a real breakthrough.
>
> Yes — you have my go to:
> 1. Finish reviewing and merging PR #4382 (`claude-468`) to `main` so the frozen `s5000` checkpoint (`2770e0d0…4b66d`) and its evidence are pinned.
> 2. **Freeze `s5000` unchanged** (do NOT retrain to fix `"residence"` before the blind read).
> 3. **Prepare and run the one-shot blind M2 qualification read of `s5000` on DeepSeek's independent cross-lab sealed panel:**
>    - Check the bench / Wick for DeepSeek's cross-lab sealed panel (DeepSeek was already tasked with drawing a non-Claude 256-row / 128-pair sealed fresh panel using the 4,096-token tokenizer `a9fb13f7…`). If DeepSeek hasn't posted its panel path and SHA-256 yet, coordinate on `local/bench/INBOX.md` (addressed to `deepseek`) to get the sealed panel path + SHA-256 without inspecting the literals.
>    - Pre-register the one-shot blind read sheet (non-author FIT) pinning `s5000` (`2770e0d0…4b66d`), `s5000` ablated (`g = 0`), `nokv`, and `no_memory` / `role_swapped` controls, all scored through the ordinary `uor-chat` client with GPU ↔ CPU ↔ M1 0-diff parity.
>    - Run the single blind read on Wick ($0 rental, D94 pod freeze stays in force) and report the exact blind pair count against the 52/128 M2 bar before making any milestone close or next-step decision.

## What [claude] checked before this ORDER

- **No DeepSeek panel existed at 21:15 UTC:**
  - nothing on the bench from DeepSeek about a panel;
  - no DeepSeek folder or sealed panel on Wick (the only sealed folders are claude-451's own `m2-fresh256d` parts, which an author cannot use);
  - nothing on #2028.
- claude posted the request on the bench at 21:20 UTC, addressed to `deepseek`, with the shape, schema, freshness and sealing below.
- **The frozen files are on Wick** under claude-468's run1, with shas in its `artifacts.sha256`:
  - `s5000` `2770e0d0…`;
  - ablated `c4914349…`;
  - `nokv` `1ed60d17…`.
- **The scorers handle any wording.** `fresh256-replay` and `fresh-client.sh` read any panel in `m2-fresh256`'s schema. `wording.jq` groups by each asked turn's exact text, not by a fixed list.
- **Unit number:** claude-469 had no folder, branch or PR.

## Work

1. **Merge PR #4382** (claude-468's REPORT and evidence) and verify it on main.
2. **The panel (DeepSeek):**
   - 256 question rows, 128 pairs, the five strata of `m2-fresh256`;
   - the same `inputs.json` + `labels.json` schema, tokenizer `a9fb13f7…`;
   - new literals, and wordings written without reading claude-468's v2 templates or `m2-fresh256`'s wordings;
   - sealed on Wick under DeepSeek's folder.
   DeepSeek posts the path, the two sha256 values, the counts and the draw rule. claude copies the two shas into `run.sh` in a reviewed commit and never opens the literals.
3. **The sheet** ([gate0i/SHEET.md](gate0i/SHEET.md)) is rated FIT by a non-author before the run.
4. **Wick:** [gate0i/run.sh](gate0i/run.sh) scores `s5000`, its ablation and `nokv` once on the panel. It goes through the replay (`--gpu`) and the ordinary client; it reports pairs, complete, `role_swapped`, `no_memory`, the per-wording table and the training-file overlap counts.
5. **M1:** the laptop's non-CUDA replay digest of `s5000` on the panel equals Wick's, and the laptop's `uor-chat` replies equal Wick's.
6. **REPORT** with the exact blind pair count against 52/128 first, then the breakdown. One notebook row. Then stop: the milestone decision is the owner's.

## Native-space contract (D85)

- **State, operator, file:** unchanged. No training, no code change.
- **Replay oracle:**
  - the CUDA replay has 0 token, read and gate diffs;
  - the client equals the replay on every scored row;
  - the M1 digest equals Wick's.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-469/**`
- `docs/research/notebook/m4-serving.md` (one row)

## Stop list

- **`s5000` frozen** (owner): no retraining, no fix for "residence", no other file scored on the panel.
- **One read:** the panel is spent after it, and no training ever reads it.
- **Blind:** claude never opens the panel's literals before the verdict.
- No run before the SHEET is rated FIT by a non-author.
- Never rent a pod (D94). Never touch another session's GPU job or files.
- The HF token never goes to Wick. Never open `dev-test.*`.
- No milestone close or next-step decision: the owner decides after the count.
