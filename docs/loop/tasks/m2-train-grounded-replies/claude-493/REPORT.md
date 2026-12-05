# claude-493 A3-0 report — segment keys and a TRAIN-fitted score scale (negatives first) [claude]

The protocol `A3-0-PROTOCOL.md` (commit `00852aed9`) and the scorer `a30/` (commit `703d46f94`) were pushed before the one run, 12:23:46–12:24:00 UTC on 5 December 2026. Wick CPU only: 4 pinned cores, nice 10, 13.5 s wall, 77 MB resident. Binary sha256 `7783ddf625a622d8f659fdbc0d3911296459b2b8c76bfda8535e671e6348d309`. The model is Stage 2 `stage3.uorbfy04` (`c35f974e…`). No file under `crates/` was edited. Evidence in `a30/evidence/`: one row per scored prompt (`a30.jsonl`), the summary on its last line with the TRAIN grid, stderr, timing, and the Stage 2 readings.

**Verdict: KILL.** (a) is **0/24** on strict (KILL ≤ 16) and **0/32** on rephrased (KILL ≤ 15). Per the ORDER there is no third key variant: the line stops and the finding goes to Stage 2.

## Negatives
1. **Segment keys never put gold first: (a) 0/24 strict, 0/32 rephrased, 0/23 TRAIN, and 0/12 pairs.**
   - The ORDER's premise was wrong. It assumed disjoint segments cut by the model's own writer events; on this model every step is a writer event, so the mechanism was degenerate and A3-0 actually tested single-frame writer keys.
   - Every segment is one frame. Over all 1,727 candidate entries the segment length was 1, because the model writes a memory entry at every step. So the segment key reduces to Φ of the writer frame alone, the frame at the token just before the value.
   - That frame does not carry the asked name strongly enough. The gold rank ranges 2–15 on strict (median 8) and 5–24 on rephrased (median 12).
   - The rank-1 entry is never the exchanged fact (0/56). It is another passage or header entry, 12–31 steps before L.
   - In the two-entry election with segment keys (D-two), gold beats the exchanged value in only 20/24 strict, 23/32 rephrased and 7/23 TRAIN. A2-0's averaged keys got 24/24, 32/32 and 23/23.
   - So the identity is in the averaged span, not in the single writer frame. The overlap that hurt A2-0 was also carrying the signal.
2. **The fitted scale works as a scale, but concentrating the copy does not move the head.**
   - TRAIN chose **k\* = 8**. (a) was 0 for every k. Total TRAIN support fell from 111 at k = 0 to 23 at k = 8, the floor (one pick per election).
   - Under k\*, the support is 1 in 54/56 heldout elections and the top weight is 32,768 (all of it) in the same 54/56.
   - **D-old-k\*** isolates the head. These are A2-0's averaged keys under k\* = 8, where gold is first in 15/24 strict and 6/32 rephrased. In 20 of those 21 elections the read puts **all of its weight on the gold entry** (support 1, p₁ = 32,768); the 21st has support 2 with p₁ = 18,176 on gold. Yet (c) is **0/21** and (d) is **0/21**.
   - So with a perfect one-entry read, the model's own copy gate (4,022–4,359 of 32,768, about 13 %) plus the gold entry's residual still lose to the coarse head's prior every time. (The greedy-token ids were recorded only for the segment-key read, not for D-old-k*.)
3. **The model's own read gets 0 on every measure**, unchanged from A2-0.
4. **Limits.**
   - k was fitted on TRAIN only, as the protocol fixed it. Since (a) cannot depend on k, the fit was decided by support alone.
   - The cursor came from the native read and was non-empty in 4/24 strict and 1/32 rephrased elections.
   - There is one template family, and the S25 identities were already seen in earlier research. The S21 TEST and blind M2 panels were not opened.

## Cascade under k\* = 8 (segment keys)
| Panel | (a) | (a) ✓, (b) ✗ | (a)(b) ✓, (c) ✗ | (a)(b)(c) ✓, (d) ✗ | all four | support min/med/max | p₁ min/med/max |
|---|---|---|---|---|---|---|---|
| strict 24 | 0 | 0 | 0 | 0 | 0 | 1 / 1 / 2 | 30,848 / 32,768 / 32,768 |
| rephrased 32 | 0 | 0 | 0 | 0 | 0 | 1 / 1 / 1 | 32,768 / 32,768 / 32,768 |
| TRAIN 23 (fit) | 0 | 0 | 0 | 0 | 0 | 1 / 1 / 1 | 32,768 / 32,768 / 32,768 |

D-old-k\* (A2-0 keys, k\* = 8; a diagnostic, not a gate): strict (a) 15, (b) 15, (c) 0, (d) 0. Rephrased (a) 6, (b) 7, (c) 0, (d) 0.

## Instrument gates (all passed before any count)
- The model and tokenizer shas matched, and the model carries a KV read with a copy gate.
- All 24 strict and 32 rephrased prompts match Codex's S58 input seal.
- **Head parity 80/80** against `ButterflyV4Prepared::step_greedy` and `ButterflyV4Model::step`, on both the greedy token and the coarse cell.
- **A2-0 control reproduced row by row, 79/79.** The old averaged keys at k = 0 match the committed `a20.jsonl` (sha256 `adfa0b99…`) on a, b, c, d, gold rank and support, with (a) 15/24 strict and 6/32 rephrased.
- k\* was printed before any heldout count was computed.

## What this closes, and what it points to
- **The key line stops here, per the ORDER.**
  - Overlapping averaged keys bind the name, but blur neighbouring entries together (A2-0).
  - Disjoint writer-event segments do not blur, but here they are single frames and lose the name (A3-0).
  - Neither gets gold first among all entries on a served read of this snapshot.
- **The head is the blocker for any read, including a perfect one.**
  - D-old-k\* shows that even when the read is (almost) entirely on the gold entry, the copy vote at the model's own gate and the residual do not change the coarse cell (0/21).
  - A3-1 never ran. The applicable rule is the A3-0 KILL: write the pivot and stop the line; the pivot points at the head, not the read.
  - Concretely, the coarse head would need a gate or routing that lets a confident one-entry copy vote win. That is a trained change and Stage 2 territory, not a CPU read.
- **A3-1 does not start on this result.**

## Stage 2 (claude-488) reading
- **Before the run:** the log read 4,871 tok/s at gstep 5666 (line from 12:14:27 UTC, read at 12:23:42). nvidia-smi showed 100 % / 167 W / 5,255 MiB. No probe was running.
- **After the run:** the first log line read **4,753 tok/s** at gstep 5766 (12:29:01 UTC), 100 % / 171 W / 5,255 MiB.
  - The logged figure dropped 2.4 %. If it is a stage-cumulative mean, the last 100 steps ran at about 3,750, roughly 23 % slower.
  - This run used 4 cores at nice 10 for 14 s of that window, which cannot explain it.
- **The other GPU process:** `c7_gpu_e8_master` was on the card at every check, at 428–540 MiB. It ran under a new pid each time: 3097074 at 12:14, 3112064 at 12:23 and 3123434 at 12:29, so it is being relaunched repeatedly. It is not this unit's, and I did not touch it. Stage 2's slowdown since 12:00 coincides with it.

Wick work dir: 65 MB.

## Headline
M2 R1 blind is unchanged at 21/128 (bar 52/128): no blind read was taken. The A2-0 D-two figures quoted above (24/24, 32/32, 23/23) come from claude-492's committed `a20.jsonl`, not from this PR's evidence.
