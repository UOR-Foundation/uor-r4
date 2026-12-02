# ORDER: end-to-end-integration, claude-475 (Gate 0n: claude-474's four-head read from `fa`, trained on a 50/50 mix of D87 English and the v3 recall dialogs, 2,500 steps with five dev snapshots)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. Follows [claude-474](../claude-474/REPORT.md).

## Owner approval

After claude reported claude-474's dev result, Casey (owner) sent this message in the [claude] top session's chat at about `2026-12-02T19:24:09Z` (the session transcript's timestamp), as one pasted block. Quoted verbatim:

> Neither—skip the 1-head-on-`fa` vs. 4-head-on-`f0` attribution run. Your own snapshot table already shows the real bottleneck: `s2000` hit 75/128 pairs (201/256 complete) with both unseen `"current"` (53/84) and `"now"` (34/44) working, and then 3,000 more steps of 100% synthetic `v3` dragged it down `75 → 63 → 56` (`"current"` `53 → 51 → 34`). Attributing an overcooked `s5000` checkpoint won't fix catastrophic forgetting, and `heads.json` already showed the 4 heads didn't specialize.
> Next run (`claude-475`, $0 on Wick): run Arm B (English replay + early stopping).
>
> 1. Keep the exact `claude-474` code, `fa` base, 4-head `KvRead`, `--freeze-below 4`, `--kv-trunk-grad`, and unchanged `v3` recall data (no new synthetic wording patches).
> 2. Mix 50% general D87 English pretraining windows + 50% `v3` recall dialogs per batch so unfrozen layers 4–5 retain pretrained English semantics.
> 3. Cap training at 2,500 steps with dev snapshots on `m2-fresh256` at s500, s1000, s1500, s2000, s2500 (plus `ablated` and `nokv` on the best dev snapshot) so we pick the actual pre-overfit peak.
> 4. Keep 0-diff GPU↔CPU↔M1 parity and report whether the peak beats `claude-474` `s2000` (75/128 pairs) without the post-`s2000` drop. Do not draw a blind panel until we review the dev curve.

## What [claude] checked before this ORDER

- **`gate0b-train` has no corpus option.** Every row of a batch is a v3 dialog (`gate0b.rs`, the step loop). The mix needs a new flag; nothing else in the trainer, the kernels or the file changes.
- **What `fa` was pretrained on.** claude-448's `train-int` read D87 `TRAIN` (`train.tokens.u16`, pin `ca3d57b6…9aa9670`, with `train.mask.u8`, pin `c90aaea4…f88292`). It is BOS-delimited (BOS = 0) dialogue text, and its pretraining stages supervise every non-BOS token. The pinned file is on Wick in `antigravity`'s D87 proto2 corpus folder (`/mnt/plexpool/uor-r4-corpus/runs/20261127-antigravity-gate0-d87-proto2/corpus/`). The copy under `~/work/claude/c443/data/src/` has another SHA-256 (`c6cba29e…1460`) and is not used; the first smoke run stopped on that pin. The folder also holds `dev-test.*`; nothing in this unit names or reads those files.
- **D94.** This reads a prefix of D87 and trains on at most 80,000 of its dialogues (a few million tokens), not the corpus. No pod is rented; the corpus is read only (D87 stays a protected asset).
- **Unit number:** claude-475 had no folder, branch or PR.

## The design (fixed here)

1. **`--replay-corpus <train.tokens.u16> --replay-sha256 <pin> --replay-rows R`.** Each step's batch is `batch − R` v3 dialogs, drawn exactly as today, then `R` English rows.
2. **An English row** is one whole D87 dialogue: from a BOS to the next BOS, cut to the batch's row length (`stride`, the longest v3 dialog). Its mask supervises every token after the BOS, as `fa`'s pretraining did. Rows never cross a BOS, so the read never sees two dialogues in one row.
3. **Which dialogues.** The trainer reads the file's first 128M tokens (checking the whole file's SHA-256), lists the dialogue starts in that prefix, shuffles them once with the run's seed, and takes them in order with no repeats. Their indices go into the batch-order digest.
4. **The arm.** `--batch 64 --replay-rows 32`: 32 v3 dialogs per step, as many as claude-474 saw per step, plus 32 English rows. [claude]'s reading of "50% … per batch": the recall data per step stays claude-474's, so `s2000` here and claude-474's `s2000` saw the same number of v3 dialogs.
5. **Everything else is claude-474's:** `fa`, `--kv-heads 4`, `kv-ptr-adv`, `--kv-trunk-grad`, `--freeze-below 4`, seed 20261130, `--lr-q8 8192 --sft-eos-shift 2 --wd-shift 20 --eps 16 --o-gain-init 256`, the v3 file `03987e05…`. `--steps 2500 --snapshot-at 500,1000,1500,2000`.
6. **Two known differences, recorded, not hidden.**
   - The learning-rate schedule spans `--steps`, so it decays over 2,500 steps, not 5,000.
   - The batch has one EOS weight (`--sft-eos-shift 2`), so EOS targets inside English rows are weighted 4× too; `fa`'s pretraining weighted them 1×. The kernel is not changed.
7. **Without the flag** the trainer is byte-identical in what it does: same batches, same digest, same report fields.

## Work

1. The flag in `gate0b.rs`, with CPU tests: the row builder cuts at BOS and at `stride`; the mask is every token after the BOS; the draw is deterministic and never repeats; a run without the flag has the same batch digest as before.
2. A short smoke run on Wick (30 steps, discarded): the freeze check, the GPU replay with 0 diffs on all four heads, client equals replay.
3. The SHEET, rated FIT by a non-author before training.
4. Wick: train; score `s500`…`s2500` on P, Q and `m2-fresh256` through the replay (`--gpu`) and `uor-chat`, with the wording table and the per-head table; ablate the best dev snapshot and score it with claude-466's `nokv`.
5. M1: the laptop client equals Wick's on `m2-fresh256` for the best snapshot, and the laptop's decode tok/s.
6. REPORT, one notebook row, then stop for the owner. No blind panel is drawn.
