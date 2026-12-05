# claude-491 protocol — frozen before the scorer is built or run [claude]

Everything not named here is as in claude-490 `A1-PROTOCOL.md` and `A1B-PROTOCOL.md` (PR #4490, branch `claude/project-thread-zelkqc`). That covers the panel, the prompt construction, the stream order, the running mean, Φ and the election rule. The A1 and A1b numbers on the old checkpoint were known when this was written. No number on any Stage 2 snapshot was known.

## Models
- **Gating snapshot:** Stage 2 `stage3.uorbfy04`, sha256 `c35f974e302c6fdd48e6b50aa72bb23814a589ae32fb1d11df55b835a18dba1a` (s150, gstep 4566). This is the latest snapshot that exists when this is written.
- **Trajectory, not gating:** `stage1` `13af7f6dbb326c739c49f75ee21e8a983e2a4cf0f74f3892ce21fce55c4f3f36` and `stage2` `cbde35a27887222d3c83202813ee2c1e4401afd3c26511853abb4bc2a9067607`.
- **Positive control (instrument gate):** the old checkpoint `672d5f37…`. The new binary must reproduce claude-490 A1 there exactly: 24/24, and every per-election margin equal to `claude-490/a1/evidence/a1.jsonl`. It must also reproduce A1b's 19/24, 4/24 and 7/12. If not, there is no result.
- Tokenizer `a9fb13f7…`. Every file is sha-pinned in the binary. The binary asserts that each model has a KV read, so `KvStepCache` exists at every step.

## Frame
`KvStepCache.n[..64]`, exactly A1's frame: the first 64 coordinates of the normalised trunk input to the read. Stage 2's dim is 512, so this is a 64-coordinate slice. The old checkpoint's dim was 1024, so A1 was a slice too.
- **D-full, diagnostic only:** the same reads with the frame = all of `n`, cut into dim/4 quaternions.

## Reads (strict heldout, n = 24)
- **R1, name ends given (A1 repeat).** Key = Φ(frame at the actor's last name BPE in the passage). Query = Φ(frame at the question's last name BPE − m_A1), with A1's running mean. Score as in A1.
- **R2, positions not given (A1b repeat).** As in A1b: J = 6 lags before the writer step, a window of W = 12 frames ending at `?`, max over (t, j), self-pairs excluded, the A1b window running mean.
- **R3, averaged state, positions not given (new).** Query = Φ(ā_q − m_R3), where ā_q is the integer floor mean of the W = 12 window frames ending at `?`. Key_i = Φ(ā_i), where ā_i is the integer floor mean of the J = 6 frames u_{w_i−5..w_i}, raw and before Φ. m_R3 is the running mean of earlier questions' ā_q, in the same stream order. Score = ⟨query, key_i⟩, exact i64. Election as in A1. There is no max and no argmax.

## Gates, on the stage3 snapshot
| Read | PASS | KILL | Otherwise |
|---|---|---|---|
| R1 | ≥ 20/24 gold **and** ≥ 10/12 order pairs gold in both orders | ≤ 16/24, **or** exchanged-answer count within 2 of gold | unresolved |
| R2 | as R1, **and** the winning (t, j) is the name end in ≥ 13/24 | ≤ 16/24, **or** name-end winners < 13 | unresolved |
| R3 | as R1, **and** C2 shuffled-name ≤ 16/24 | ≤ 16/24, **or** C2 shuffled-name ≥ 17/24 | unresolved |

**C2, shuffled name** (as A1b): the window, or the question frame for R1, comes from article σ(a), σ: 1→4, 4→5, 5→1, with the same side, rev and swap. The ring comes from article a. It is reported for every read and gates only R3. R3 has no alignment clause, so C2 is what checks that it reads the name and not the side or the template.

**Unit-level reading (fixed here):**
- R1 PASS and R2 and R3 not PASS → the fresh trunk stores the identity, and finding the name without positions is still the open problem, as in claude-490.
- R3 PASS → an averaged read without positions is enough on the fresh trunk. That becomes the candidate read for a later trained unit, which needs Casey's agreement and a free GPU.
- R1 KILL → the fresh trunk has not formed the identity at the name end by s150. This is handed back to Stage 2 as a negative for the trunk at this stage. It is not a mechanism negative.

## Also printed (not gates)
Per snapshot and per read: gold, exchanged, ties, order pairs, C2, TRAIN counts; the winning (t, j) per election for R2; zero-quaternion blocks; D-full; and the model's native `kv_score` election at the assistant end (A1's D3).

## Compute and conduct
Wick CPU only: `taskset` 4 cores, nice 10, `-j 4`, TMPDIR in the work dir, no CUDA. Stage 2 tok/s is read before and after. One run covers all four models. The binary is not edited after it prints counts. TEST, lexical and extra panels stay sealed. No key is printed.
