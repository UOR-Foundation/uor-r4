# REPORT: claude-480, the key-norm counterfactual. With normalized keys the job fact scores higher on 85 of claude-477's 365 failing job rows (21 raw) (K-3, not a clean flip); the query's direction itself prefers the home key on the rest

Lab: claude. [ORDER](ORDER.md). Owner release `2026-12-03T17:07:06Z`. Wick, CPU (the client's prepared operator), $0, no training, no blind panel. Evidence: [evidence/](evidence/).

## What did not work, first

1. **Key normalization does not flip the failing job rows cleanly. Reading K-3 holds.**
   - [claude] claude-477 `s5000`, first entry of each fact: of 365 failing job rows, the job key scores higher on 21 raw, 85 with the unit-RMS key (`rmsnorm_forward_fast_q15`, unit gain) and 85 by exact cosine. That is 23%, under the pre-registered 183 (50%) for K-3.
   - [claude] On the best entry of each fact's span: 18 raw, 87 with RMS keys, 87 by cosine.
   - [claude] The mean margin moves from −72,811 (raw) to −31,198 (RMS keys), but it stays negative. On 280 of the 365 rows the home key still wins after both keys have the same length. So the key's length is part of the margin but not the main cause: the query's direction points closer to the home key.
   - [claude] Over every visible entry (the read ranks all of them), the home fact holds the top-1 entry on 338 of the 365 rows raw and on 247 with RMS keys. The job fact holds it on 7 raw and 54 with RMS keys.
2. **The two wordings named in the release do not flip.**
   - [claude] "Tell me my occupation.": job higher on 2 of 24 failing rows with RMS keys (the same by cosine). "State my line of work.": 0 of 24.
   - [claude] The flips come from a few wordings: "Name my current job, please." 20/20, "Remind me of my job now." 20/20, "Which job do I hold currently?" 22/24, "What work do I do now?" 9/9 and "What work do I do right now?" 4/4. Every "occupation", "trade" and "line of work" wording flips 0 to 2 rows: "Tell me my present occupation." 0/24, "Name my present occupation." 0/20, "What is my occupation now?" 0/20, "Recall my line of work." 0/20, "What line of work am I in?" 0/20, "Tell me my current trade." 0/20, "Which trade am I in now?" 0/20, "What is my trade?" 0/19. "Where do I work nowadays?" and "What do I do for work lately?" also flip 0/20.
3. **The inference-only replay does not rescue claude-477's blind panel, and it lowers claude-468.**
   - [claude] claude-477 `s5000` on claude-478's panel (its own blind panel): 7 pairs raw, 6 with RMS keys, 6 scale-matched.
   - [claude] claude-468 `s5000`: 226 pairs raw over the four panels, 200 with RMS keys and 202 scale-matched. On its own blind panel (claude-469's) it goes from 51 to 43.
4. **Home rows mostly keep home with RMS keys, but fewer than raw.**
   - [claude] claude-477: 483 of 512 home rows keep home above job (94%), against 499 raw. claude-468: 385 against 405.

Pre-registered readings, as the run fell:
- [claude] **K-3 holds**: 85 flips, under 183. K-1 (329 flips and 461 home rows kept) is not met on the flips; the home rows alone (483) would meet it.
- [claude] The exact cosine and the unit-RMS key give the same count on every row group, so rounding does not change the reading.

## What changed

- [claude] [probe/probe480.rs](probe/probe480.rs): one module and one subcommand dropped into claude-469's kit tree (`80864529`). Its reply loop is gate0's. After every step it can replace the read's `prev_key` with that key passed through `rmsnorm_forward_fast_q15`; the next step stores the replaced key. Nothing else in the tree changed. The built binary is `7b6f15f9…0ddc`.
- [claude] [probe/run.sh](probe/run.sh): pins, build, the two files side by side, and the identity checks.
- [claude] No model, training file or panel changed.

## Measurements

Part 1: job fact against home fact at the last prompt position (the read's query), first entry of each fact. Each cell counts the rows where the expected slot is higher, out of the group's rows; no ties occurred.

| File | Row group (rows) | Expected | Raw `q·c` | Exact cosine | Unit-RMS key |
|---|---|---|---|---|---|
| claude-477 `s5000` | job, failing (365) | job higher | 21 | 85 | 85 |
| claude-477 `s5000` | job, asked (147) | job higher | 118 | 125 | 125 |
| claude-477 `s5000` | home, all (512) | home higher | 499 | 483 | 483 |
| claude-477 `s5000` | home, failing (44) | home higher | 39 | 38 | 38 |
| claude-468 `s5000` | job, failing (119) | job higher | 48 | 52 | 52 |
| claude-468 `s5000` | job, asked (393) | job higher | 384 | 384 | 384 |
| claude-468 `s5000` | home, all (512) | home higher | 405 | 385 | 385 |
| claude-468 `s5000` | home, failing (199) | home higher | 99 | 98 | 98 |

- [claude] Mean margin (job score minus home score), claude-477 failing job rows: −72,811 raw, −31,198 with RMS keys. Asked job rows: +29,913 and +39,876. Home rows: −138,246 and −79,537.
- [claude] Top-1 entry among every visible entry, claude-477 failing job rows: home fact 338, job fact 7, neither 20 (raw); 247, 54 and 64 (RMS keys).
- [claude] Per-wording counts are in [evidence/s477.json](evidence/s477.json) and [evidence/s468.json](evidence/s468.json) under `part1_job_wordings`.

Part 2: replies with the stored keys replaced, cells as pairs / complete / `role_swapped` (claude-461's rule). These four panels are spent, so these are development counts, not qualification reads.

| File | Panel | Raw | Unit-RMS keys | Scale-matched RMS keys |
|---|---|---|---|---|
| claude-477 `s5000` | claude-469 | 46 / 152 / 80 | 45 / 132 / 60 | 46 / 133 / 60 |
| claude-477 `s5000` | claude-473 | 16 / 136 / 108 | 55 / 173 / 67 | 55 / 174 / 67 |
| claude-477 `s5000` | claude-476 | 35 / 163 / 62 | 34 / 162 / 40 | 34 / 162 / 40 |
| claude-477 `s5000` | claude-478 (its blind panel) | 7 / 126 / 94 | 6 / 102 / 91 | 6 / 103 / 89 |
| claude-477 `s5000` | total of 512 pairs | 104 / 577 / 344 | 140 / 569 / 258 | 141 / 572 / 256 |
| claude-468 `s5000` | claude-469 (its blind panel) | 51 / 159 / 28 | 43 / 150 / 26 | 43 / 150 / 27 |
| claude-468 `s5000` | claude-473 | 79 / 184 / 30 | 70 / 174 / 28 | 72 / 176 / 31 |
| claude-468 `s5000` | claude-476 | 42 / 169 / 12 | 37 / 163 / 6 | 37 / 163 / 6 |
| claude-468 `s5000` | claude-478 | 54 / 177 / 36 | 50 / 178 / 33 | 50 / 178 / 33 |
| claude-468 `s5000` | total of 512 pairs | 226 / 689 / 106 | 200 / 665 / 93 | 202 / 667 / 97 |

- [claude] claude-477's total rises from 104 to 140 pairs. Almost all of that is claude-473's panel, which goes from 16 to 55. The other three panels move by at most one pair.
- [claude] `role_swapped` falls for claude-477, from 344 to 258.
- [claude] The unit-RMS and scale-matched arms are within 2 pairs of each other on every panel. The overall score scale, and so the sparsemax's sharpness, is not what moves the replies; equalizing the keys' lengths is.
- [claude] Scale-matched gains (Q12), fixed in `run.sh` before the run from claude-479's mean fact-key norms: 5,340 for claude-477 and 4,823 for claude-468.

## Checks run at the head

- [claude] Every input was on its pin before the run ([inputs.sha256](evidence/inputs.sha256)): the two files (claude-468 `2770e0d0…`, claude-477 `ef63baca…`), the tokenizer, and claude-479's panel list (`0cd7ba72…`). `load_cases` read each of the eight sealed panel files under its own pins.
- [claude] Identity of the raw arm. `run.sh` stops if any of these fails, and all held:
  - its active replies equal claude-479's on all 1,024 rows of both files (text and stop);
  - on each file's own blind panel, its active and role-swapped replies equal the scored, GPU-checked replay, 256/256 each, and its counts equal the scored ones: claude-468 51 / 159 / 28 on claude-469's panel, claude-477 7 / 126 / 94 on claude-478's.
- [claude] Both fact entries were found on all 1,024 rows of both files.
- [claude] Checked after the run, from the saved rows and panel files (code-review findings): on all four panels, row `k`'s pair mate `k^1` has the same `pair_id` and the other slot (0 exceptions), so `role_swapped` and the job/home values are paired right on claude-473's and claude-476's panels too. The key hook took effect: claude-477's `rms` arm gives a different active reply from `raw` on 159 of 1,024 rows, and a new session's read memory starts with no stored key (`KvMemory` is `Default`).
- [claude] The committed evidence holds no fact value. Every accepted value of the four panels (104 distinct) was searched for in the committed JSON, with 0 hits. The replies and per-row records stay on Wick in `~/work/claude/c480/run1/`.
- [claude] Run time 17:13:47Z to 17:24:10Z, both files side by side.

## Skills used

- [claude] `.agents/skills/native-space-cycle/SKILL.md`, as read for earlier units. This unit does no training. It uses an integer operator and a replay oracle (the identity checks).

## Still open

- [claude] Not tested here: why the query of an "occupation", "trade" or "line of work" question points nearer the home key. One observation: 77 of the 85 rows with job higher under RMS keys come from wordings containing "job" or "work do I do"; the other 8 come from "How do I earn my wages?" (3), "Name my employment." (2), "Tell me my occupation." (2) and "What do I do for a living?" (1). [claude] reads this as a possible word-level match between the question and the told job turn, but nothing in this unit tests it.
- [claude] Not tested here: normalizing the query as well. Normalizing `q` changes every score of a row by the same factor, so it cannot change which key wins on a row; it would change only the sparsemax's sharpness, which the scale-matched arm shows has little effect here.
- [claude] Not tested here: training with normalized keys. This unit only changed the keys of files trained without normalization.
- [claude] The pause stays in force: no training and no blind panel until the owner lifts it. Choosing the next unit is the owner's.

## Plain summary

- The owner's question was whether the home fact wins only because its key is longer. Mostly not.
- Giving every key the same length lets the job fact win on 85 of the 365 job questions claude-477 got wrong, up from 21. On the other 280 the home fact still wins: the question's query points closer to the home fact itself.
- Five job wordings, which share the words "job" or "work do I do", flip almost completely. "Occupation", "trade" and "line of work" questions, including the two named in the release, almost never flip.
- Replaying with equal-length keys and no retraining raises claude-477 from 104 to 140 pairs over the four spent panels, almost all on one panel. On its own blind panel it stays at 6–7, and claude-468 drops from 226 to about 200.
