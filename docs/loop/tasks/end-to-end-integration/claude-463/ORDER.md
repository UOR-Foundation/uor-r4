# ORDER: end-to-end-integration, claude-463 (design: a copy read that steps along the passage)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24. Follows [claude-462](../claude-462/REPORT.md).

## Owner approval

At the end of claude-462 (Gate 0d, failed), the [claude] top session proposed "a design unit, CPU tests only, for a copy read that steps to the next passage position after each copied token instead of re-querying". It asked: "Run the proposed design unit for a copy read that steps along the passage?"

Casey (owner) answered "Yes, design unit" in that chat at about `2026-11-30T22:43Z` (the lab's next tool call read `22:43:14Z`).

This unit has no training and no GPU run. The D94 freeze stays in force: no rented pod, no full-corpus run.

## Goal

The goal is the M2 headline: complete correct replies to told facts.

claude-462 found how the pointer fails on multi-token values. It copies the first piece of the value ("pyridinium" → "pyridin"), then re-queries from the new state and loses its place in the passage.

**[claude] Reading:** a pointer that has just copied the token of entry `e` already knows where the value continues, at entry `e + 1`. Stepping there costs one index, not a new query.

## Work

### Mechanism

The **advancing copy** works as follows.

- **Carry the votes.** After each step the read keeps that step's votes as `(entry, weight)` pairs in `KvMemory.prev_votes`.
- **Step the cursor.** At the next step, with input token `tok`, every carried vote `(e, w)` becomes a cursor `(e + 1, w)` when all of these hold:
  - `tokens[e] == tok`, so the token just fed in is the token that entry voted for;
  - entry `e + 1` is visible (`e + 1 >= start`);
  - entry `e + 1` is the next step of the same passage (`entry_step[e + 1] == entry_step[e] + 1`);
  - entry `e + 1` is not the entry appended at this step.
- **Renormalize.** The cursor weights are rescaled exactly to Q15 one: `w' = floor(w · 32768 / Σw)`.
- **Use the cursors instead of the query.** When any cursor survives, the copy votes of this step come from the cursors, not from the query's picks. Otherwise they come from the picks, as in claude-459.
- **Unchanged parts.** The read's residual, the gate `g` and the head mix are unchanged.
- **Stopping.** The pointer stops copying when the gate `g` falls and the head wins. The existing gate gradient trains this. A wrong token from the head drops every cursor at the next step, and the read re-queries.
- **Gradient.** No gradient flows through the cursor weights; this is a declared stop, like the read's other stops. In a cursor step the picks get no copy gradient. The gate gets `dg` as before.

### Flag and file

- The flag is `KvCopyGate.advance`.
- The file sets bit 3 (`UORBFY04_ADVANCE_FLAG`). The flag needs the copy bit. A file without it reads exactly as before.
- The CUDA backend refuses a model with the flag until a mirror exists.

## Native-space contract (D85)

- **State schema.** The carried state is `KvMemory`, which training and serving share: keys, values, tokens, `entry_step`, `start`, `prev_key`, `steps`, plus the new `prev_votes: Vec<(usize, i32)>`. `KvStepCache` gains `cursor: Vec<(usize, i32)>`. All of it is integer.
- **Shared operator.** `kv_forward` and `kv_copy_slots` in `butterfly_kvread.rs` are the one source. The reference step, the prepared fast step and the training loss all call them; this unit adds no second path. CUDA has no mirror yet and refuses the flag.
- **Replay oracle.** A CPU test feeds the same tokens to:
  - the reference session;
  - the prepared session;
  - the training forward.

  It compares raw integers between them: `prev_votes`, cursors, picks and greedy token ids, and requires them to be equal.
- **Gradient and update.** Gradients stay in the existing i64 accumulators and AdamW over i16; this unit adds no new parameters.
- **Serialization.** The flag is one header bit. No numbers change.

## Checks

- Unit tests of the cursor rule on hand-built memories:
  - a token mismatch drops the cursor;
  - a break in the passage drops it;
  - an entry hidden by a BOS reset drops it;
  - the entry appended at this step is excluded;
  - the renormalization is exact.
- **Synthetic span test.** A model with the gate fully open (`g = 32768`) copies a contiguous span of the passage, token by token, after its first copied token. The same model without the flag is reported side by side.
- **Replay oracle.** Reference, prepared and training forward are bit-identical with the flag on.
- **Codec.**
  - The flag round-trips losslessly.
  - The advance bit without the copy bit is refused.
  - A file without the flag is byte-identical to before.
- The existing `uor-r4-native-vector` tests and the claude-457 tool's non-CUDA tests stay green.

## Scope

- `crates/uor-r4-native-vector/src/butterfly_kvread.rs`
- `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs`
- `docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src/cuda_backend.rs`: the refusal only.
- `docs/loop/tasks/end-to-end-integration/claude-463/**`
- `docs/research/notebook/m4-serving.md`: one row.

## Stop list

- No training and no GPU run. Never rent a pod; Wick is not used.
- No change to the read, gate or head arithmetic when the flag is off. Every existing file must load and run bit-identically.
- No softmax or squashing, and no matmul. Integer arithmetic only.
- Stop after the report and propose at most one next step. Any training or scoring run needs the owner's approval.
