# claude-490 A1 protocol — frozen before the run [claude]

Written and committed before the A1 binary was built or run. The ORDER's thresholds are copied, not changed. Anything this page fixes that the ORDER left open is marked **(fixed here)**; it was fixed without seeing any A1 number.

## Inputs
- Checkpoint UORBFY04 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e` (Wick: `~/work/claude/c459/gate0c/run1/kv-ptr.uorbfy04`, the claude-459 `kv-ptr` file). Tokenizer `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. Both sha-checked by the binary.
- Panel: the S25 roster used by Codex S55–S59 (`roster.rs`, copied byte-for-byte from `ncq/001s59-keynorm-position-20261203` @ `26ca7d1185ca94cb1a6f599d7d85ab8062efdb3d`). Strict heldout = articles 1, 4, 5; every (side, reverse, swap) = 24 elections. Prompts are built exactly as S59 `sample()` (literal-roles-v2 assistant prefix, `[0,55,2728,28]` header, unique spans asserted). TRAIN articles 0, 2, 3 are run only to warm the running mean and as a labelled diagnostic. Lexical, extra and S21 TEST panels are not opened.

## Frames (Codex S26/S28 definition)
The frozen model steps the prompt with `step_greedy`. A frame is `KvStepCache.n[..64]` at:
- write: the last BPE of ` Name` inside the passage, for each of the two facts (u_w is built from this);
- read: the last BPE of ` Name` inside the question.
Both actors of an article share their final BPE, so identity has to come from context.

**Instrument gate:** for all 56 (article, side, reverse, swap) cases the binary compares its write and read frames with Codex's S26 archive `s26/evidence/native56.jsonl` (sha256 `e435196d057944ce5c390cdfa42116f4d11c2717ecb8769d61e9cd365489cce6`, branch `ncq/001s28-native-butterfly-transport-20261202`). Any mismatch aborts the run with no result.

## Map and score (fixed here)
- Φ: split 64 coordinates into 16 quaternions; per block, r = isqrt(Σx²) (integer); if r = 0 the block is the zero quaternion (counted and reported); else each component = round(x·2^15 / r), half away from zero. Every non-degenerate block is then a unit quaternion in Q15, so all keys and queries have (near-)equal norm 16·2^30 in squared Q15 units.
- key u_w = Φ(write frame). Keys are not centred.
- query = Φ(read frame − m), where m is the running mean of all read frames processed **before** this one (per-coordinate floor division of the integer sum). Stream order: TRAIN questions (articles 0, 2, 3), then strict heldout, each in (article, reverse, swap, side) order. The first TRAIN question has no mean and is not scored. No label enters m.
- score(k) = Σ over 16 blocks and 4 components of query·key, exact i64 (|score| ≤ 16·2^30). No softmax, no matmul, no trained parameter, no gold index.
- Election: gold if score(gold key) > score(exchanged key); tie counts as not gold.

## Gates (copied from ORDER; n = 24)
- **PASS:** ≥ 20/24 gold elections **and** ≥ 10/12 order pairs elect gold in both fact orders. An order pair is (article, swap, side) over reverse ∈ {false, true} (fixed here).
- **KILL:** ≤ 16/24, **or** the exchanged-answer control within 2 of the real count. The exchanged-answer control counts elections the exchanged answer (the other actor's value, Codex's `exchanged_id`) wins outright (fixed here).
- 17–19 with no KILL condition: **unresolved**, not a pass.

## Declared diagnostics (cannot change the verdict)
D1 same map, read frame = assistant-end state (S28's final-position analogue); D2 same map without the running-mean subtraction; D3 the model's own native `kv_score(q_out at assistant end, stored key)` on the two value entries (the S58 baseline); D4 TRAIN articles 0, 2, 3 under the gate map. All are printed; none is a gate.

## Compute
Wick CPU only, `taskset` to 4 cores, `nice 10`, release build with `-j 4`, no CUDA crate. Stage 2 (claude-488) tok/s is read from its log before and after. One run; the binary is not edited after it prints a count.
