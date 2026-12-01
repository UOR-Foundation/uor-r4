# ORDER: end-to-end-integration, claude-465 (log the advancing copy's cursor, then re-score claude-464's `kv-ptr-adv` on Wick; no training)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24. Follows [claude-464](../claude-464/REPORT.md).

## Owner approval

At the end of claude-464, the [claude] top session asked: "Run the cursor-logging re-score of this same model next (no training)?"

Casey (owner) answered "Yes, log the cursor" in that chat at `2026-12-01T03:33:12Z`.

The D94 freeze otherwise stays: no rented pod, no full-corpus run, no training in this unit.

## Goal

The M2 headline: complete correct replies to told facts. claude-464's `kv-ptr-adv` finishes single multi-piece words (M 33/64) but 17 of its 56 W misses stop at the space between two words ("dedicate ochraceous" → "dedicate."). The replay logs the read's re-queried picks, not the cursor that supplied the copy votes, so claude-464 could not tell:

- **A: the cursor is lost at the space.** At the stop step it is empty, or it is not on the next word's first piece.
- **B: the cursor is on the next word, and the head wins.** The cursor holds the next word's first piece, the gate is open, and the model still chooses `.`.

This unit logs the cursor and re-reads the same replies to decide between A and B before any design.

## Work

1. **Cursor logging** in the claude-457 replay (`gate0.rs`, `Reply` and `reads_json`): record `KvStepCache.cursor` at every step, mapped to passage positions as the picks are, and write it in each per-step read row with its token and weight. The cursor stays **out of** the replay digest's canonical form, so the digest is unchanged.
2. **Local instrument checks:** the non-CUDA tests pass; on the copied `kv-ptr-adv`, the CPU replay digest on W equals claude-464's, and the cursor is non-empty on some steps (it fires).
3. **A short SHEET** (predictions for A and B, the measurement, an abandon condition) with a non-author FIT before the GPU replay.
4. **Re-score on Wick:** `gate0b-replay --gpu` on W, M, P and Q with claude-464's `kv-ptr-adv`, unchanged. Each digest must equal claude-464's; 0 GPU diffs.
5. **Analysis** of every W and M stop at the cursor level, then a REPORT and one notebook row.

## Native-space contract (D85)

- **State, operator, update, file:** unchanged (claude-463/464). This unit only reads `KvStepCache.cursor`, which the serving path already computes.
- **Replay oracle:** the digest of every re-scored set equals claude-464's, and the GPU replay shows 0 token, read and gate diffs.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src/gate0.rs` (logging only)
- `docs/loop/tasks/end-to-end-integration/claude-465/**`
- `docs/research/notebook/m4-serving.md` (one row)

## Stop list

- No training, no new checkpoint, no change to the model, the operator or the held-out sets.
- Never rent a pod. Never touch another session's GPU job or files; Wick's GPU is shared.
- No GPU replay before the SHEET is rated FIT by a non-author.
- The HF token never goes to Wick. Never open `dev-test.*`.
- Whatever the reading, stop after the report and propose at most one next step.
