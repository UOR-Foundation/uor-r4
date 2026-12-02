# ORDER: end-to-end-integration, claude-471 (Arm A: claude-470's v3 recall fine-tune repeated from `f0` with the token embeddings and trunk layers 0–3 frozen; dev scores only, no blind panel)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. Follows [claude-470](../claude-470/REPORT.md) (dev sanity failed: 44/128 pairs on `m2-fresh256`; every job wording with "current"/"currently" answered with the home fact).

## Owner approval

After claude reported claude-470's result, Casey (owner) sent this message in the [claude] top session's chat at `2026-12-02T03:33:37Z`, as one pasted block. Quoted verbatim:

> No to a `v4` data fix targeting `"current"` — that would be whack-a-mole (`"residence"` broke in v2, `"current"` broke in v3; patching one word at a time won't generalize to a blind panel).
>
> Also note: PR #4389 (`6da563433`) is already merged on `main`.
>
> What `v2` + `v3` just showed is **catastrophic forgetting**: fine-tuning all 6 layers + embeddings of `f0` for 23 epochs (5,000 steps) on ~7,000 pure synthetic dialogs overwrites `f0`'s 735M-token English pretraining, so any ordinary English word absent from the synthetic set (`"residence"` in v2, `"current"` in v3) gets arbitrarily pinned to one slot.
>
> Test the actual root cause instead on Wick ($0, D94 pod freeze stays in force, **keep `v3` data unchanged** so `"current"` / `"currently"` remain 100% unseen):
>
> 1. **Preserve `f0`'s pretrained English representations during the `v3` recall fine-tune:**
>    - Run a clean comparison from `f0` on the exact same `v3` data (no new templates):
>      - **Arm A (freeze lower trunk):** Freeze token embeddings + layers `0..3` of `f0`, training only the top trunk layers (`4..5`), `KvRead` (with `--kv-trunk-grad`), and the output head.
>      - **Arm B (optional if budget allows in ~2h on Wick, or pick Arm A first if cleaner):** Same full-trunk fine-tune but mixing **50% general D87 pretraining windows + 50% `v3` recall dialogs** (with a lower trunk LR) so `f0` does not forget English.
>    - *(Start with whichever of Arm A or Arm B is simplest and cleanest in `gate0b-train` without touching `crates/uor-r4-tokenizer` while Codex fixes `dialogue.rs` on `main`.)*
> 2. **Score on `m2-fresh256` (dev), `P`, and `Q` through `uor-chat`** (with `g = 0` ablated and `role_swapped` controls; do NOT draw a blind panel yet).
> 3. **Hard stop & report:**
>    - Report whether keeping `f0`'s pretrained English intact recovers the **unseen** `"current"`/`"currently"` job questions (`0/84` in `claude-470`) and pushes `m2-fresh256` past `52/128` pairs *without* adding `"current"` to `v3`, plus what happens to `P`/`Q`.
>    - **If it clears ≥ 52/128 pairs cleanly on `v3` (with unseen `"current"` working):** stop and propose the one-shot blind read on a newly drawn sealed panel.
>    - **If unseen `"current"` still fails:** stop and tell me what that rules out (e.g., whether `f0`'s own pretrained embeddings/layers don't separate `"current job"` from `"currently live"` without more pretraining or a multi-head/wider `KvRead`).

## What [claude] checked before this ORDER

- **Freezing needs no new mechanism.** The CUDA AdamW step already gives every parameter slice its own learning rate (`FlatV4AdamWBuffers::pack` in `cuda_backend.rs`). The kernel `bfy_v4_adamw_update` returns at once for a slice whose rate is ≤ 0: no update, no weight decay, no moment change. A frozen slice is a slice with rate 0. The forward pass, the file format and the client are untouched.
- **The slices map onto the owner's groups:**
  - token embeddings: `model.embeddings`;
  - output head: `readout_emb`, `coarse_centroids`, `final_norm`, `head_proj_coarse`, `head_proj_fine`;
  - trunk layer *i*: the slices pushed in the *i*-th turn of the layer loop;
  - the read: `KvRead`'s norm, `wq`, `wk`, `wv`, `o_gain` and the copy gate.
- **Build tree.** `main` at `6da56343` does not compile `uor-r4-tokenizer`: `dialogue.rs` calls `encode_with_user_range`, which no file defines (posted on #2028). The kit is byte-identical between claude-470's build commit `44ee6a7a` and `main`, except `gate0f_data.rs`. Its dependency crates (`uor-r4-core`, `uor-r4-integer`, `uor-r4-native-vector`) have changed on `main`. So the Wick binary is built from `44ee6a7a` plus this unit's kit patch only. The only difference from claude-470's run is then the freeze. The PR itself is based on `main` and touches no crate.
- **Unit number:** claude-471 had no folder on `origin/main`, no branch and no PR.

## [claude]'s reading of the release

These are claude's readings, recorded so a reviewer can disagree with them:

- **Arm A only.** The release allows either arm first. Arm A is a learning-rate mask on an existing per-slice table. Arm B needs a D87 window reader and a mixed batch in `gate0b-train`, which is new data plumbing. Arm B is not run in this unit.
- **"Freeze token embeddings + layers `0..3`":** the slices of `model.embeddings` and of trunk layers 0, 1, 2 and 3 get rate 0 for all 5,000 steps.
  - Everything else trains with claude-470's schedule: layers 4 and 5, the whole read (with `--kv-trunk-grad`, as claude-470) and the output head as listed above.
  - The read's gradient into the trunk is still computed, but it moves only layers 4 and 5.
- **"Exact same `v3` data":** `03987e05…9561`, the same file claude-470 trained on, byte-identical. Same seed, batch order, steps, LR schedule, weight decay, eps, `o_gain` start and snapshots (2,000, 3,500).
- **"Score … through `uor-chat`":** the GPU replay and the ordinary client, as claude-470, with the same five arms:
  - `s2000`, `s3500`, `s5000`;
  - `s5000` ablated (`g = 0`);
  - `nokv`, claude-466's file, byte-identical.

  `role_swapped` and `no_memory` are reported for each arm on `m2-fresh256`.
- **"Recovers the unseen `current` job questions":** the four `m2-fresh256` job wordings that contain "current" or "currently", 84 rows in all, counted as own fact / other fact / acknowledgement / neither. claude-470 had 0/84 own fact.
- **"Clears ≥ 52/128 cleanly":** all of these on `s5000`:
  - `m2-fresh256` pairs ≥ 52;
  - `no_memory` complete 0;
  - ablated and `nokv` 0 on P, Q and `m2-fresh256`;
  - the four "current" job wordings answered with their own fact on more than half their rows (> 42/84).

  On that result the REPORT proposes the blind read and stops. It draws nothing.
- **Frozen slices must be bit-identical to `f0`.** The run checks this from the files after training. A frozen slice that moved is an instrument failure, and no model result is read from that run.

## Work

1. **`gate0b-train --freeze-below L`** (kit, CUDA path):
   - each AdamW slice is tagged with its group (embeddings, head, layer *i*, read);
   - with the flag, the slices of the embeddings and layers `0..L-1` get rate 0;
   - `L` must be at least 1 and less than the layer count, or the command refuses;
   - the train report records the flag and the frozen slice and parameter counts.

   Without the flag, nothing changes: the rate vector is byte-identical to before.
2. **Tests:**
   - the grouping covers every slice exactly once, with the layer indices in order (CPU);
   - with the flag, one AdamW step on the GPU leaves every frozen slice byte-identical and moves unfrozen ones (CUDA, on Wick);
   - without the flag, the rates are unchanged.
3. **The sheet** ([gate0k/SHEET.md](gate0k/SHEET.md)) pins the build, data, recipe, arms, predictions and decision rules. A non-author rates it FIT before training.
4. **Wick:**
   - build from `44ee6a7a` plus the kit patch;
   - run the kit tests;
   - train `kv-ptr-adv` from `f0` with `--freeze-below 4` and claude-470's command;
   - `gate0b-ablate --target copy`;
   - score the five arms on P, Q and `m2-fresh256` (replay `--gpu` and client);
   - check the frozen slices against `f0`.
5. **REPORT** with negatives first, the "current" wordings, the pair count against 52, P and Q, and the controls. One notebook row. Then stop.

## Native-space contract (D85)

- **State and operators:** unchanged. The model, the file and the serving path are claude-467's `kv-ptr-adv`. Only which slices the optimizer moves changes.
- **Replay oracle:**
  - the CUDA replay has 0 token, read and gate diffs;
  - the client equals the replay on every scored row;
  - the frozen slices of `s5000` equal `f0`'s byte for byte.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-471/**`
- `docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src/{cuda_backend.rs,gate0b.rs}` and the kit's tests: the freeze flag only, default path unchanged
- `docs/research/notebook/m4-serving.md` (one row)

## Stop list

- No blind panel is drawn and no sealed file is read (owner: "do NOT draw a blind panel yet").
- The v3 data is not changed: "current" and "currently" stay unseen.
- No architecture change, no Arm B in this unit, no change to `crates/uor-r4-tokenizer`.
- No training before the SHEET is rated FIT by a non-author.
- Never rent a pod (D94). Never touch another session's GPU job or files. The HF token never goes to Wick. Never open `dev-test.*`.
- Hard stop after the dev report: the next step is the owner's.
