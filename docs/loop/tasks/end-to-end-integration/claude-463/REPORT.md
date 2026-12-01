# REPORT: end-to-end-integration, claude-463 (design: a copy read that steps along the passage): **built and tested on CPU — a planted 8-token span is copied whole; training and serving give the same integer loss; no trained model, no held-out score**

Lab: claude. ORDER: [ORDER.md](ORDER.md). References #24. Follows [claude-462](../claude-462/REPORT.md).

## What did not work, first

- **No answer to the headline.**
  - This unit trained nothing and scored nothing.
  - It says nothing yet about whether a trained pointer finishes a held-out multi-token value; the M2 headline did not move.
  - All of this unit's evidence is synthetic and CPU-only.
- **No CUDA mirror.**
  - `CudaV4ButterflyEngine::new` now refuses a model with the flag; it never runs it as the plain pointer.
  - Wick cannot train with the advancing copy until the kernels mirror the cursor.
- **The cursor has no stop of its own.**
  - It follows the passage for as long as the fed token matches.
  - In a trained model, the copy stops only when the gate `g` falls and the head wins.
  - The existing gate gradient trains this, but nothing in this unit shows that the gate learns it. In prose, a pointer whose gate stays open would carry on past the value into the passage's own next words.
- **The re-query side of the span test is not a fair baseline.** Without the flag, the planted key wins every later query too, so the plain pointer repeats `40` eight times. That shows the plant, not how re-querying fails in a trained model; claude-462's replies are the real evidence for that.
- **Declared gradient stops.**
  - No gradient flows through the cursor weights.
  - In a cursor step the query's picks get no copy gradient, so the query learns to copy from the first token of a value only.
  - **[claude] Reading:** this may help, because it stops the query being pushed toward later pieces it no longer has to find. It is untested.
- **The training side of the oracle is indirect.**
  - The ORDER asked for raw-integer comparison of picks and cursors across reference, prepared and training forward.
  - Reference and prepared are compared word for word, `prev_votes` included. The trainer is compared through its total integer loss, which equals the loss rebuilt from the served votes, with and without the flag; the two differ from each other.
  - The trainer's cursors are not compared element by element: the trainer exposes no step caches, and this unit added no hook to read them.
- **The lab's own slips, fixed before the commit.**
  - A `perl` substitution whose delimiter appeared in the pattern wrote its text at the top of `butterfly_kvread.rs`.
  - A later heredoc command ran `mv` after a failed `head`, which emptied the file.
  - Both happened before any commit. The file was restored from git and every edit redone with the Edit tool; the committed diff was checked hunk by hunk.

## What changed

- **The advancing copy** in `crates/uor-r4-native-vector/src/butterfly_kvread.rs`, the one shared source:
  - `KvMemory.prev_votes` carries each step's copy votes as `(entry, weight)` pairs. `reset_keep` (BOS) clears it.
  - `kv_advance_cursor(mem, step, tok)` moves each carried vote `(e, w)` to `(e + 1, w)` when all of these hold:
    - `tokens[e] == tok`;
    - `e + 1 >= start`;
    - `entry_step[e + 1] == entry_step[e] + 1`;
    - `entry_step[e + 1] < step`.

    It then rescales the weights to Q15 one by floor division.
  - `kv_forward` computes the cursor and stores it in `KvStepCache.cursor`. It keeps the cursor, or else the picks with positive weight, as the next step's `prev_votes`. Both happen only when the flag is on.
  - `kv_copy_slots` votes with the cursor when it is not empty, and with the picks otherwise.
  - `kv_backward_step` gives the picks no copy gradient in a cursor step.
- **The model** (`butterfly_rotor_v4.rs`):
  - The flag is `KvCopyGate.advance`, set by `enable_advancing_copy()`. It needs the pointer and refuses a second call.
  - The file sets header bit 3, `UORBFY04_ADVANCE_FLAG = 8`. It adds no bytes, and a set bit 3 without bit 2 is refused.
  - With the flag off, the file and every path are as before; `prev_votes` stays empty.
- **The claude-457 tool** (`cuda_backend.rs`): the CUDA engine refuses the flag.

## Measurements

All are CPU unit tests, at the code commit `3c291b37e98e36f7f272b8dc783745c483439da2`.

- **Planted span**, gate fully open (`g = 32768`):
  - **Setup:** the prompt is `5 · 40 41 42 43 44 45 46 47 · 9 3`, then the cue `77`. Entry 0, which holds `40`, has its key planted on the cue's query. Greedy self-fed decoding runs 8 steps.
  - **With the flag:** `40 41 42 43 44 45 46 47`, the whole span. The cursor entries are `—, 1, 2, 3, 4, 5, 6, 7`: the first token comes from the query, every later token from the cursor.
  - **Without the flag:** `40 40 40 40 40 40 40 40` (see the first section).
  - The reference and prepared paths agree on every token and on the whole memory, `prev_votes` included.
- **Train = serve, by the loss.**
  - **Method:** on the claude-459 test sequence repeated twice (43 targets), the trainer's integer loss is recomputed from the prepared serving session. The recomputation uses the session's own hidden states and copy votes, through the same `loss_and_grad_64`.
  - **Without the flag:** both give 65,511,812.
  - **With the flag:** both give 61,442,017, exactly equal, with a cursor on 19 of 43 steps.
  - Without the flag there are 0 cursor steps.
- **Negative gate.** With the cursor's `cur.push((n, w))` removed, 5 of the 6 advancing-copy tests fail; restored, all 6 pass (table below).

## Checks run at the head

Code commit `3c291b37e`. The commits after it change only documents and one test doc comment.

| Check | Result |
|---|---|
| `cargo test -p uor-r4-native-vector --lib` | 118 passed. |
| Negative gate: `cur.push((n, w));` in `kv_advance_cursor` replaced by `let _ = (n, w);`, then `cargo test -p uor-r4-native-vector --lib -- advanc`, then the file restored | 5 of 6 failed sabotaged (the cursor tests that expect a cursor, the span test, the loss test); 6 of 6 passed restored. |
| `cargo test --manifest-path …/claude-457/butterfly-v4/Cargo.toml` (no CUDA) | 22 passed. |
| `cargo check --features cuda --all-targets` on the claude-457 tool, with a stub `nvcc` that writes a placeholder cubin | Exit 0. This is a type-check only; no kernel was built. |
| `cargo check -p uor-r4-integer --features chat-client,butterfly-v4-client --lib --bins` | Exit 0. |
| `cargo check -p uor-r4-discrete -p uor-r4-float-train --lib --tests` | Exit 0. |
| `rustfmt --check` | `butterfly_kvread.rs` is clean. `butterfly_rotor_v4.rs` has 86 hunks against `main`'s 87, none in this unit's lines. |
| `clippy -D warnings` | Its 9 errors all sit on lines older than this unit, in `butterfly_rotor.rs`, `butterfly_rotor_v3.rs`, `read_dump.rs`, and in the read's old backward loops and one old sparsemax test. |

## Skills used

- **`native-space-cycle`.** The ORDER names all five items:
  - **State:** `KvMemory` plus `prev_votes`, and `KvStepCache.cursor`, all integer.
  - **Operator:** one source, `kv_forward`, `kv_advance_cursor` and `kv_copy_slots`, which the reference step, the prepared step and the trainer all call. The CUDA engine refuses the flag.
  - **Replay oracle:** reference == prepared on tokens and on raw memory words; trainer loss == served-votes loss to the integer.
  - **Gradient and update:** unchanged AdamW over i16, with no new parameters.
  - **File:** one header bit.
- **The loop:** this ORDER and REPORT, the notebook row, the bench note, and a fresh-context review at the exact head.

## Still open

- **A CUDA mirror of the cursor.** The kernels must reproduce `prev_votes`, the cursor rule and the slot swap, with a 0-diff replay against the CPU path.
- **The trained test.**
  - **Proposed:** retrain `kv-ptr` from `f0` with the flag on, using claude-462's data and recipe unchanged, then score the unchanged held-out sets S, M, W, P and Q.
  - **What it would show:** whether the gate learns to close at the end of a value.
  - It is training, so it needs the owner's approval and a FIT-rated sheet first.

## Plain summary

The copy pointer used to look up each piece of a word again from scratch. It lost its place after the first piece, so "pyridinium" came out as "pyridin".

Now, once it has copied a piece, it just moves to the next position of the same passage. Training and serving do this through the same code, with the same integer results.

On a planted 8-token passage, the pointer now copies all 8 tokens. No trained model has been tested yet, and the GPU trainer cannot use it until its kernels are extended.
