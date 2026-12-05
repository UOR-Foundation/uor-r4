# claude-492 A2-0 report — the averaged-frame read served at the assistant end (negatives first) [claude]

The protocol `A2-0-PROTOCOL.md` (commit `28129603c`) and the standalone harness `a20/` (commit `91d967c79`) were pushed before the one run, 12:10:11–12:10:26 UTC on 5 December 2026. Wick CPU only: 4 pinned cores, nice 10, 15.1 s wall, 77 MB resident. Binary sha256 `61a6ce7e37ee99b90296b7bf3e6efe297bf56d32f7b4ca7b6a7c4796199c09ad`. The model is Stage 2 `stage3.uorbfy04` (`c35f974e…`). No production file was edited. Evidence in `a20/evidence/`: one row per prompt (`a20.jsonl`), the summary on its last line, stderr, timing, and the Stage 2 readings.

**Verdict: KILL.** (a) is 15/24 on strict (bar for KILL: ≤ 16) and 6/32 on lexical (KILL: ≤ 15). Per the ORDER, the pivot is written below (L-008).

## Negatives
1. **(a) fails as a served read: 15/24 strict, 6/32 lexical, 6/12 strict pairs in both orders, 1/16 lexical pairs.**
   - The rank-1 entry is **never** the exchanged fact's value (0/56).
   - The read is beaten by other passage entries. Each key is the mean of 6 consecutive frames, so neighbouring entries share 5 of their 6 frames and score almost the same as the value entry.
   - The binding is still there. In the two-entry election at this same query window (D-two), gold beats the exchanged value **24/24** on strict and **32/32** on lexical. Removing the candidate exclusion (D-all) makes (a) worse: 8/24 and 1/32.
2. **(c) is 0/56. No election reaches the gold coarse cell, so (d), the greedy answer, is also 0/56.** This holds even where (a) and (b) pass. The cascade:

   | Panel | (a) | (a) ✓, (b) ✗ | (a)(b) ✓, (c) ✗ | (a)(b)(c) ✓, (d) ✗ | all four |
   |---|---|---|---|---|---|
   | strict 24 | 15 | 0 | **15** | 0 | 0 |
   | lexical 32 | 6 | 0 | **6** | 0 | 0 |
   | TRAIN 23 (reported only) | 9 | 0 | 9 | 0 | 0 |

   The first stage that binds is the **coarse head**, not the support barrier. The gold entry is in the sparsemax support in 56/56 elections. But the support is wide: 6 to 8 picks in 53/56, and the top weight is only 6,075–12,825 of 32,768. The copy gate is 4,022–4,359 of 32,768, about 13 %. So the copy mass on the gold cell is a few percent of the mix, and the head's own prior wins. The chosen cells are 0–3 in every election, and the greedy token is one of five common ids (223, 287, 340, 439, 772).
3. **The model's own read gets 0 on every measure** on both panels: its picks never include the gold value entry (b 0/56), and its greedy is 287 or 772 in 50/56. This is the baseline the averaged read was meant to replace.
4. **The ORDER's A2-0 PASS bar was not met, so A2-1 does not start.** Its diagnostic names the coarse head plus the copy gate's weight as the binding stage, not the sparsemax support.
5. Limits:
   - Only step L was replaced. The advancing-copy cursor still came from the native read's earlier votes, and was non-empty in 4/24 strict and 1/32 lexical elections.
   - The scale passed to `kv_sparsemax` is `kv_score` of Q15 unit quaternions, and it was not tuned. A sharper scale would narrow the support but does not change (a).
   - The S25 identities were studied earlier (Codex S58/S59, claude-490/491), so neither panel is blind.

## Instrument gates (all passed before any count)
- The model and tokenizer shas matched, and the model carries a KV read with a copy gate.
- All 24 strict and 32 lexical prompts match Codex's S58 input seal (`prefix_sha256` and target, seal line `6bc60dcc…`).
- **Head parity 80/80:** the harness's production-path head, recomputed with the model's own picks, p and cursor, gives the same greedy token as `ButterflyV4Prepared::step_greedy` and as `ButterflyV4Model::step`, and the same coarse cell as `ButterflyV4Model::step`, on every prompt.
- **D-q reproduces claude-491 R3 exactly:** 47/47 margins on stage3, with the window ending at `?`.

## What changed between claude-491 R3 (24/24) and A2-0 (a) 15/24
- **The window moved from `?` to the assistant end.** In the two-entry election this costs nothing: D-two is still 24/24, and 32/32 on the rephrased questions.
- **The election moved from two value entries to every earlier entry.** This is what fails. The averaged key smears each value entry into its neighbours.

So the identity signal carries to other wording (D-two 32/32). The averaged *key*, though, cannot pick a single entry out of a sequence of overlapping spans.

## Pivot (L-008; not run here)
The averaged query works. The averaged key used as an entry address does not, and the coarse head swamps a weak copy vote even when the address is right. Two changes are open, each a configuration and not a new mechanism:
- **Key.** Address each entry with its own frame, or with a non-overlapping span, and keep the averaged query.
- **Copy mass.** Concentrate the copy mass: a sharper score scale, or the gate's weight. That is A2-1's territory and needs training.

Any next unit needs a fresh protocol and Casey's agreement for GPU work. This KILL closes this configuration, not the read.

## Stage 2 (claude-488) reading
Before the run, the log read 4,920 tok/s at gstep 5566 (12:10:06 UTC), with nvidia-smi at 100 % / 145 W / 4,710 MiB, and no probe running. The first log line after the run read **4,871 tok/s** at gstep 5666 (12:14:27 UTC), with nvidia-smi at 100 % / 187 W / 5,143 MiB: a 1.0 % drop in the logged figure. If that figure is a stage-cumulative mean, the last 100 steps ran at about 4,430 tok/s, roughly 10 % slower. This run used 4 cores at nice 10 for 15 s of the roughly 10-minute window, which cannot explain 10 %. At 12:14:37 UTC a second GPU process was on the card, `c7_gpu_e8_master` (pid 3097074, 428 MiB), which is not this unit; GPU memory and power rose with it. Evidence in `a20/evidence/after-tok.txt`. Wick work dir: 67 MB.

## Headline and sealed panels
Headline unchanged: M2 R1 blind stays at 21/128 (bar 52/128). The S21 TEST panel and the blind M2 panels were not opened. All counts are on one template family (3 articles, 6 names); the S25 identities were already seen in earlier research.
